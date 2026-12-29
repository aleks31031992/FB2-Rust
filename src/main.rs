#![windows_subsystem = "windows"]
use eframe::egui::*;
use fb2_rust::*;
mod attachments;
mod bar;
mod book;
mod commands;
mod extras;
mod folding;
mod markers;
mod meta;
mod nav;
mod objects;
mod page;
mod prefs;
mod saving;
mod scripts;
mod search;
mod sections;
mod selection;
mod table_review;
mod tree;
use bar::ButtonHint;
use book::Change;
use std::io::Write;

#[derive(Default)]
struct Editor {
    folds: folding::Folds,
    prefs: prefs::Prefs,
    options: Option<prefs::Prefs>,
    tab: usize,
    note: bool,
    encoding: String,
    arrows: Vec<(usize, Event)>,
    draft: Option<std::path::PathBuf>,
    timer: Option<std::time::Instant>,
    draft_hash: Option<u64>,
    recent: Vec<std::path::PathBuf>,
    reopen: Option<std::path::PathBuf>,
    path: Option<std::path::PathBuf>,
    stamp: u64,
    save_mode: u8,
    manual_save: Option<saving::State>,
    panels: [bool; 5],
    help: bool,
    settings: bool,
    picker: Option<page::Picker>,
    attachments: Option<attachments::Manager>,
    description_end: Option<(usize, usize)>,
    markers: Option<markers::Panel>,
    tables: Option<table_review::Review>,
    pub meta_tab: usize,
    pub script: scripts::Runner,
    pub tree_filter: String,
    tree: tree::Tree,
    id_edit: Option<String>,
    pub targets: Vec<objects::Target>,
    pub target: Option<usize>,
    covers: Vec<(usize, String)>,
    sel: book::Selection,
    span: selection::Span,
    source: std::ops::Range<usize>,
    go: bool,
    find: search::Search,
    prev_xml: Option<String>,
    extra: extras::Extra,
    anchor: Option<(usize, usize, usize)>,
    report: String,
    undo: Vec<Change>,
    redo: Vec<Change>,
    xml: String,
    blocks: Vec<Block>,
    layout_cache: book::LayoutCache,
    code: bool,
    dirty: bool,
    reparse: bool,
    message: String,
    name: String,
    version: usize,
    zoom: i32,
    hidden: bool,
    description: bool,
    info: Vec<(String, String)>,
}

impl Editor {
    fn confirm_save(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        let choice = rfd::MessageDialog::new()
            .set_title("FB2 Rust")
            .set_description(format!("Сохранить изменения в файле «{}»?", self.name))
            .set_buttons(rfd::MessageButtons::YesNoCancel)
            .show();
        match self.resolve_save(choice) {
            Ok(proceed) => proceed,
            Err(error) => {
                self.message = error.clone();
                rfd::MessageDialog::new()
                    .set_title("Не удалось сохранить книгу")
                    .set_level(rfd::MessageLevel::Error)
                    .set_description(error)
                    .show();
                false
            }
        }
    }

    fn resolve_save(&mut self, choice: rfd::MessageDialogResult) -> Result<bool, String> {
        match choice {
            rfd::MessageDialogResult::Yes => {
                self.save_mode = 0;
                self.try_save()?;
                // Отмена в диалоге выбора имени оставляет книгу изменённой.
                Ok(!self.dirty)
            }
            rfd::MessageDialogResult::No => Ok(true),
            _ => Ok(false),
        }
    }

    fn open(&mut self) -> Result<(), String> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("FictionBook", &["fb2"])
            .pick_file()
        else {
            return Ok(());
        };
        self.open_path(path)
    }
    fn open_path(&mut self, path: std::path::PathBuf) -> Result<(), String> {
        if !self.confirm_save() {
            return Ok(());
        }
        // При повторном открытии читаем уже сохранённую версию.
        let (xml, encoding) = prefs::decode(&std::fs::read(&path).map_err(|e| e.to_string())?)?;
        let blocks = parse(&xml)?;
        {
            self.discard_draft();
            *self = Self {
                encoding,
                prefs: self.prefs.clone(),
                tree: self.tree.fresh(),
                find: self.find.fresh(),
                zoom: self.zoom,
                extra: self.extra.fresh(),
                hidden: self.hidden,
                covers: extras::covers(&xml),
                info: description(&xml),
                recent: {
                    let mut v = std::mem::take(&mut self.recent);
                    v.retain(|p| p != &path);
                    v.insert(0, path.clone());
                    v.truncate(12);
                    v
                },
                stamp: fingerprint(&xml),
                path: Some(path.clone()),
                panels: self.panels,
                xml,
                blocks,
                name: path.file_name().unwrap().to_string_lossy().into_owned(),
                version: self.version + 1,
                ..Default::default()
            };
        }
        if self.prefs.restore {
            if let Ok(saved) = std::fs::read_to_string(prefs::cursor(&path)) {
                if let Some((j, at)) = saved.split_once(' ') {
                    if let Some(i) = j.parse::<usize>().ok().filter(|&j| j < self.blocks.len()) {
                        self.sel.index = i;
                        let r = &self.blocks[i].rich.text;
                        let k = r.floor_char_boundary(at.parse().unwrap_or(0));
                        self.sel.range = k..k;
                        self.go = true;
                    }
                }
            }
        }
        Ok(())
    }
    fn switch(&mut self) -> Result<(), String> {
        if self.code {
            if self.reparse {
                self.blocks = parse(&self.xml)?;
                self.sel = Default::default();
                self.covers = extras::covers(&self.xml);
                self.info = description(&self.xml);
                self.extra.cache.clear();
                self.extra.image_info.clear();
                self.undo.clear();
                self.redo.clear();
                self.reparse = false;
                self.version += 1;
            }
        } else if self.dirty {
            sync(&mut self.xml, &mut self.blocks);
        }
        if !self.code {
            if let Some(formatted) = folding::format_tables(&self.xml) {
                self.blocks = parse(&formatted)?;
                self.xml = formatted;
                self.version += 1;
                self.find.reset();
            }
        }
        self.folds = Default::default();
        nav::map(
            &self.xml,
            &self.blocks,
            &mut self.sel,
            &mut self.source,
            !self.code,
        );
        self.go = true;
        self.anchor = None;
        self.prev_xml = None;
        self.code = !self.code;
        self.message.clear();
        Ok(())
    }
    fn try_save(&mut self) -> Result<(), String> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.save())).unwrap_or_else(
            |_| {
                Err(format!(
                    "Внутренняя ошибка сохранения. Журнал в {}",
                    recovery().display()
                ))
            },
        )
    }

    fn save(&mut self) -> Result<(), String> {
        let mode = std::mem::take(&mut self.save_mode);
        if let Some(done) = self.save_job(mode).run()? {
            self.saved(done);
        }
        Ok(())
    }
}
fn fingerprint(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}
fn write_book(path: &std::path::Path, xml: &str, copy: bool) -> std::io::Result<()> {
    write_bytes(path, xml.as_bytes(), copy)
}
fn write_bytes(path: &std::path::Path, bytes: &[u8], copy: bool) -> std::io::Result<()> {
    let tmp = if copy {
        path.to_owned()
    } else {
        path.with_file_name(format!(
            ".fb2-{}-{}.tmp",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ))
    };
    let mut f = std::fs::File::create_new(&tmp)?;
    let result = f.write_all(bytes).and_then(|_| f.sync_all());
    drop(f);
    let result = result.and_then(|_| {
        if copy {
            Ok(())
        } else {
            std::fs::rename(&tmp, path)
        }
    });
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}
fn description(xml: &str) -> Vec<(String, String)> {
    let Ok(doc) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut fields = Vec::new();
    if let Some(desc) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("description"))
    {
        for n in desc.descendants().filter(|n| n.is_element()) {
            let key = match n.tag_name().name() {
                "book-title" => "Название",
                "author" => "Автор",
                "genre" => "Жанр",
                "lang" => "Язык",
                "src-lang" => "Язык оригинала",
                "translator" => "Переводчик",
                "publisher" => "Издательство",
                "year" => "Год",
                "isbn" => "ISBN",
                "version" => "Версия",
                "annotation" => "Аннотация",
                _ => continue,
            };
            let value = n
                .descendants()
                .filter(|a| a.is_text())
                .filter_map(|a| a.text())
                .flat_map(str::split_whitespace)
                .collect::<Vec<_>>()
                .join(" ");
            fields.push((key.into(), value));
        }
    }
    fields
}

fn wheel(events: &[Event]) -> i32 {
    events
        .iter()
        .map(|e| match e {
            Event::MouseWheel {
                delta, modifiers, ..
            } if modifiers.ctrl && delta.y != 0. => {
                if delta.y > 0. {
                    10
                } else {
                    -10
                }
            }
            _ => 0,
        })
        .sum()
}

impl Editor {
    // egui otherwise also moves focus at frame end on the first frame after a jump.
    fn restore_arrows(&mut self, ctx: &Context) {
        if !self.arrows.is_empty() {
            ctx.input_mut(|i| {
                for (at, event) in self.arrows.drain(..) {
                    i.events.insert(at.min(i.events.len()), event);
                }
            });
        }
    }
}
impl eframe::App for Editor {
    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut RawInput) {
        if !self.settings {
            self.prefs.remap(raw);
        }
        if self.code || self.description || self.blocks.get(self.sel.index).is_none() {
            return;
        }
        let id = if let Some((y, x)) = self.sel.cell {
            Id::new(("cell", self.version, self.sel.index, y, x))
        } else {
            Id::new(("p", self.version, self.sel.index))
        };
        if !ctx.memory(|m| m.has_focus(id)) {
            return;
        }
        let mut n = 0;
        raw.events.retain(|event| {
            let arrow = matches!(
                event,
                Event::Key {
                    key: Key::ArrowUp | Key::ArrowDown,
                    pressed: true,
                    ..
                }
            );
            if arrow {
                self.arrows.push((n, event.clone()));
            }
            n += 1;
            !arrow
        });
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if self.manual_save.is_some() {
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            self.save_overlay(ctx);
            // Пока открыто модальное окно, клавиши не должны попасть в книгу.
            ctx.input_mut(|input| input.events.clear());
            self.arrows.clear();
        } else {
            self.restore_arrows(ctx);
            self.backup(ctx);
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            self.remember_cursor();
        }
        if self.manual_save.is_none() && self.dirty && ctx.input(|i| i.viewport().close_requested())
        {
            if self.confirm_save() {
                self.discard_draft();
                return;
            }
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        let loaded = !self.name.is_empty();
        let current = if self.code {
            2
        } else if self.description {
            0
        } else {
            1
        };
        let mut view = current;
        let current_id = if let Some((y, x)) = self.sel.cell {
            Id::new(("cell", self.version, self.sel.index, y, x))
        } else {
            Id::new(("p", self.version, self.sel.index))
        };
        if loaded && current == 1 && ctx.memory(|m| m.focused().is_none_or(|id| id == current_id)) {
            if ctx.input_mut(|i| {
                i.consume_key(Modifiers::CTRL, Key::Y)
                    || i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Z)
            }) {
                self.rollback(true);
            } else if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Z)) {
                self.rollback(false);
            }
        }
        let mut open = false;
        let mut save = false;
        let mut jump = None;
        let mut validate = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F8));
        ctx.input_mut(|i| {
            self.zoom += wheel(&i.events);
            if i.consume_key(Modifiers::CTRL, Key::Num0) {
                self.zoom = 0;
            }
            if i.consume_key(Modifiers::CTRL, Key::Plus)
                || i.consume_key(Modifiers::CTRL, Key::Equals)
            {
                self.zoom += 10;
            }
            if i.consume_key(Modifiers::CTRL, Key::Minus) {
                self.zoom -= 10;
            }
            if i.consume_key(Modifiers::CTRL, Key::F5) {
                self.hidden = !self.hidden;
            }
            open = i.consume_key(Modifiers::CTRL, Key::O);
            self.save_mode = 0;
            if i.consume_key(Modifiers::SHIFT, Key::F2)
                || i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::S)
            {
                save = true;
                self.save_mode = 1;
            } else {
                save = i.consume_key(Modifiers::NONE, Key::F2)
                    || i.consume_key(Modifiers::CTRL, Key::S);
            }
            if i.consume_key(Modifiers::NONE, Key::F5) {
                self.extra.lite ^= true;
                self.extra.cache.clear();
            }
            if i.consume_key(Modifiers::NONE, Key::F1) {
                self.help = true;
            }
            if i.consume_key(Modifiers::NONE, Key::F6) {
                view = if self.code { 1 } else { 2 };
            }
            for (j, key) in [Key::F1, Key::F2, Key::F3].into_iter().enumerate() {
                if i.consume_key(Modifiers::ALT, key) {
                    view = j;
                }
            }
        });
        self.top(ctx, current, &mut view, &mut open, &mut save, &mut validate);
        if loaded && validate {
            if !self.code {
                sync(&mut self.xml, &mut self.blocks);
            }
            self.report = match check::validate(&self.xml) {
                Ok(msg) if msg.is_empty() => {
                    "Проверка пройдена. Структура FB2 и внутренние ссылки в порядке.".into()
                }
                Ok(msg) => msg,
                Err(e) => e,
            };
            self.message.clear();
        }
        if let Some(path) = self.reopen.take() {
            if let Err(e) = self.open_path(path) {
                self.message = e;
            }
        } else if open {
            if let Err(e) = self.open() {
                self.message = e;
            }
        } else if loaded && save {
            self.manual_save = Some(saving::State::Ask(self.save_mode));
            ctx.request_repaint();
        } else if loaded && current != view {
            if self.code != (view == 2) {
                if let Err(e) = self.switch() {
                    self.message = e;
                    view = current;
                }
            }
            self.description = view == 0;
            if self.description {
                sync(&mut self.xml, &mut self.blocks);
            }
        }
        self.zoom = self.zoom.clamp(-50, 200);
        let title = format!(
            "{}{}  —  FB2 Rust",
            if self.dirty { "* " } else { "" },
            if self.name.is_empty() {
                "FictionBook"
            } else {
                &self.name
            }
        );
        ctx.send_viewport_cmd(ViewportCommand::Title(title));
        if !self.panels[4] || !self.message.is_empty() {
            TopBottomPanel::bottom("status").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.small_button("−").clicked() {
                        self.zoom -= 10;
                    }
                    if ui
                        .small_button(format!("{}%", 100 + self.zoom))
                        .hint_above("Сбросить масштаб • Ctrl+0")
                        .clicked()
                    {
                        self.zoom = 0;
                    }
                    if ui.small_button("+").clicked() {
                        self.zoom += 10;
                    }
                    ui.separator();
                    if self.message.is_empty() {
                        ui.label(format!(
                            "Абзацев: {}    |    {}    |    F6  Текст / XML",
                            self.blocks.len(),
                            if self.encoding.is_empty() {
                                "UTF-8"
                            } else {
                                &self.encoding
                            }
                        ));
                    } else {
                        ui.label(&self.message);
                    }
                });
            });
        }
        self.marker_ui(ctx);
        self.review_tables(ctx);
        let scale = (100 + self.zoom.clamp(-50, 200)) as f32 / 100. * self.prefs.size as f32 / 12.;
        if !self.report.is_empty() {
            TopBottomPanel::bottom("validation")
                .resizable(true)
                .default_height(125.)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong("Результат проверки FB2 • XSD");
                        if ui.button("Закрыть").clicked() {
                            self.report.clear();
                        }
                    });
                    ScrollArea::vertical().show(ui, |ui| {
                        let mut pos = None;
                        for line in self.report.lines() {
                            if ui
                                .add(Label::new(line).sense(Sense::click()).wrap())
                                .hint_above("Двойной щелчок — перейти в XML")
                                .double_clicked()
                            {
                                pos = nav::diagnostic(line, &self.xml);
                            }
                        }
                        if let Some(at) = pos {
                            self.source = at..at;
                            self.code = true;
                            self.description = false;
                            self.go = true;
                        }
                    });
                });
        }
        if !self.description && (loaded || self.find.visible) {
            self.search_bar(ctx);
        }
        self.extras(ctx);
        self.picture_picker(ctx);
        self.attachments_ui(ctx);
        self.id_dialog(ctx);
        if !self.hidden {
            jump = self.tree_panel(ctx);
        }
        if self.code {
            TopBottomPanel::top("code-folds").show(ctx, |ui| self.folds.toolbar(ui, &self.xml));
        }
        self.find.publish(ctx);
        self.navigate(ctx);
        let mut frame = Frame::central_panel(&ctx.style());
        if self.prefs.custom && !self.code && !self.description {
            frame.fill = Color32::from_rgb(self.prefs.bg[0], self.prefs.bg[1], self.prefs.bg[2]);
        }
        CentralPanel::default().frame(frame).show(ctx, |ui| {
            if self.prefs.custom && !self.code && !self.description {
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(
                    self.prefs.fg[0],
                    self.prefs.fg[1],
                    self.prefs.fg[2],
                ));
            }
            if self.name.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.);
                    ui.heading("Редактор FictionBook");
                    if ui.button("Открыть книгу FB2…").clicked() {
                        if let Err(e) = self.open() {
                            self.message = e;
                        }
                    }
                });
                return;
            }
            ScrollArea::new([self.code && !self.prefs.wrap, true])
                .animated(self.code || self.description)
                .id_salt((&self.name, self.code, self.description))
                .show(ui, |ui| {
                    if self.code {
                        self.code_ui(ui, scale);
                    } else if self.description {
                        self.metadata(ui);
                    } else {
                        self.page_fields(ui);
                        self.body(ui, scale, jump);
                    }
                });
        });
    }
}
fn main() -> eframe::Result {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--fbe-worker")
    {
        scripts::worker();
        return Ok(());
    }
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |err| {
        let dir = recovery();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(dir.join("errors.log"))
        {
            let _ = writeln!(f, "{:?} {}", std::time::SystemTime::now(), err);
        }
        old(err);
    }));
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([1260., 820.]),
        ..Default::default()
    };
    eframe::run_native(
        "FB2 Rust",
        options,
        Box::new(|cc| {
            let prefs = prefs::Prefs::read();
            book::configure(&cc.egui_ctx, &prefs);
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
            let mut e = Editor::default();
            e.extra.lite = prefs.lite;
            e.prefs = prefs;
            Ok(Box::new(e))
        }),
    )
}

#[test]
fn ctrl_wheel_only() {
    let event = |ctrl, y| Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., y),
        modifiers: Modifiers {
            ctrl,
            ..Default::default()
        },
    };
    assert_eq!(wheel(&[event(false, 1.)]), 0);
    assert_eq!(wheel(&[event(true, 1.)]), 10);
    assert_eq!(wheel(&[event(true, -1.)]), -10);
}

#[test]
fn demo() {
    let xml = include_str!("../Пример.fb2");
    assert_eq!(parse(xml).unwrap()[0].depth, 1);
    assert!(description(xml).contains(&("Название".into(), "У реки".into())));
}

fn recovery() -> std::path::PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("FB2-Rust")
        .join("Recovery")
}
impl Editor {
    fn restore_xml(&mut self, xml: String) {
        self.discard_draft();
        *self = Self {
            prefs: self.prefs.clone(),
            extra: self.extra.fresh(),
            recent: std::mem::take(&mut self.recent),
            panels: self.panels,
            zoom: self.zoom,
            xml,
            code: true,
            reparse: true,
            dirty: true,
            name: "Восстановленная книга.fb2".into(),
            version: self.version + 1,
            ..Default::default()
        };
    }
    fn discard_draft(&mut self) {
        self.remember_cursor();
        if let Some(path) = self.draft.take() {
            let _ = std::fs::remove_file(path);
        }
        self.draft_hash = None;
        self.timer = None;
    }
    fn backup(&mut self, ctx: &Context) {
        if !self.dirty {
            return;
        }
        let interval = std::time::Duration::from_secs(30);
        let now = std::time::Instant::now();
        let elapsed = self.timer.get_or_insert(now).elapsed();
        ctx.request_repaint_after(interval.saturating_sub(elapsed));
        if elapsed < interval {
            return;
        }
        self.timer = Some(now);
        let path = self
            .draft
            .get_or_insert_with(|| {
                recovery().join(format!(
                    "draft-{}-{}.fb2",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                ))
            })
            .clone();
        if !self.code {
            sync(&mut self.xml, &mut self.blocks);
        }
        let hash = fingerprint(&self.xml);
        if self.draft_hash == Some(hash) {
            return;
        }
        match std::fs::create_dir_all(recovery()).and_then(|_| write_book(&path, &self.xml, false))
        {
            Ok(()) => self.draft_hash = Some(hash),
            Err(e) => {
                self.message = format!("Не удалось записать черновик {}. {e}", path.display())
            }
        }
    }
}
#[test]
fn save_bad_schema_and_protect_external_edits() {
    let path = std::env::temp_dir().join(format!("fb2-test-{}.fb2", std::process::id()));
    let mut e = Editor::default();
    e.new_book();
    write_book(&path, &e.xml, true).unwrap();
    e.path = Some(path.clone());
    e.stamp = fingerprint(&e.xml);
    e.code = true;
    e.xml = e
        .xml
        .replace("<lang>ru</lang>", "")
        .replace("</section>", "<section><p>Тест</p></section></section>");
    e.save().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), e.xml);
    assert!(write_book(&path, "oops", true).is_err());
    e.xml = "<broken>".into();
    assert!(e.save().is_err());
    e.xml = "<test/>".into();
    std::fs::write(&path, "external").unwrap();
    assert!(e.save().is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "external");
    std::fs::remove_file(path).unwrap();
}
#[test]
fn split_and_markers() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace("<section>", "<section id=\"sec\">").replace(
        "<p></p>",
        "<p id=\"p1\"><strong>Мой текст</strong></p><empty-line/><p>• Один</p><p>• Два</p>",
    );
    e.blocks = parse(&e.xml).unwrap();
    e.sel.index = 1;
    e.sel.range = 6..6;
    e.structural("Разрезать").unwrap();
    assert_eq!(e.xml.matches("id=\"sec\"").count(), 1);
    assert_eq!(e.xml.matches("id=\"p1\"").count(), 1);
    assert!(e.xml.contains("</section>\n<section"));
    assert!(e.xml.contains("<strong> текст</strong>"));
    e.start_markers();
    let mut p = e.markers.take().unwrap();
    p.to = '–';
    p.act(&mut e, 3).unwrap();
    assert!(e.xml.contains("– Один"));
    assert!(e.xml.contains("– Два"));
    assert!(!e.xml.contains("empty-line"));
    e.rollback(false);
    assert!(e.xml.contains("• Один"));
}

#[cfg(test)]
mod acceptance {
    use super::*;
    #[test]
    fn crash_child() {
        let Some(dir) = std::env::var_os("FB2_DRAFT_TEST") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        let mut e = Editor::default();
        e.open_path(dir.join("book.fb2")).unwrap();
        e.sel.index = 1;
        e.selected().unwrap().insert_text("Сохранено", 0);
        e.dirty = true;
        e.save().unwrap();
        e.selected().unwrap().insert_text("Черновик — ", 0);
        e.dirty = true;
        let ctx = Context::default();
        e.backup(&ctx);
        for _ in 0..340 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            e.backup(&ctx);
            if e.draft_hash.is_some() {
                std::fs::write(dir.join("ready"), "ready").unwrap();
                std::thread::sleep(std::time::Duration::from_secs(30));
                return;
            }
        }
        panic!("Черновик не создан");
    }
    #[test]
    fn recovery_after_kill() {
        let dir = std::env::temp_dir().join(format!("fb2-recovery-check-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let mut e = Editor::default();
        e.new_book();
        let book = dir.join("book.fb2");
        write_book(&book, &e.xml, true).unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "acceptance::crash_child"])
            .env("FB2_DRAFT_TEST", &dir)
            .env("LOCALAPPDATA", &dir)
            .spawn()
            .unwrap();
        for _ in 0..400 {
            if dir.join("ready").exists() || child.try_wait().unwrap().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = child.kill();
        let status = child.wait().unwrap();
        assert!(!status.success());
        assert!(dir.join("ready").is_file());
        let saved = std::fs::read_to_string(&book).unwrap();
        assert!(saved.contains("Сохранено") && !saved.contains("Черновик"));
        let draft = dir
            .join("FB2-Rust/Recovery")
            .read_dir()
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut restarted = Editor::default();
        restarted.prefs.restore = false;
        restarted.restore_xml(std::fs::read_to_string(&draft).unwrap());
        assert!(restarted.path.is_none() && restarted.dirty);
        restarted.switch().unwrap();
        assert_eq!(restarted.blocks[1].rich.text, "Черновик — Сохранено");
        let out = dir.join("restored.fb2");
        write_book(&out, &restarted.xml, true).unwrap();
        let mut check = Editor::default();
        check.open_path(out).unwrap();
        assert_eq!(check.blocks[1].rich.text, restarted.blocks[1].rich.text);
        assert_eq!(saved, std::fs::read_to_string(book).unwrap());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn menus() {
        let mut e = Editor::default();
        e.new_book();
        e.sel.index = 1;
        e.command("Клонировать").unwrap();
        assert_eq!(e.blocks.len(), 4);
        e.rollback(false);
        e.sel.index = 1;
        e.command("Тело").unwrap();
        assert_eq!(e.xml.matches("<body>").count(), 2);
        e.rollback(false);
        let xml = e
            .xml
            .replace("<p></p>", "<cite><p>Текст</p><p>Автор</p></cite>");
        e.commit(xml).unwrap();
        e.sel.index = 2;
        e.command("Автор").unwrap();
        assert!(e.xml.contains("<text-author>Автор</text-author>"));
        assert!(e.command("Добавить автора").is_err());
        assert_eq!(e.xml.matches("<text-author").count(), 1);
        let xml = e.xml.replace("<section>", "<section><section>").replace(
            "</section>",
            "</section><section><p>Далее</p></section></section>",
        );
        e.commit(xml).unwrap();
        e.command("Убрать внешний").unwrap();
        e.command("Склеить").unwrap();
        assert_eq!(e.xml.matches("<section>").count(), 1);
        e.code = true;
        e.source = e.xml.find("<title>").map(|x| x..x).unwrap();
        e.command("Пара").unwrap();
        assert!(e.xml[e.source.start..].starts_with("</title>"));
    }
    #[test]
    fn encoding_roundtrip() {
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><p>Ёж</p>";
        let (s, b) = prefs::encode(xml, "windows-1251").unwrap();
        assert_eq!(prefs::decode(&b).unwrap().0, s);
        assert_eq!(prefs::encode(&s, "UTF-8").unwrap().0, xml);
        assert!(prefs::encode("😃", "windows-1251").is_err());
    }
    #[test]
    fn options_and_code() {
        let mut e = Editor::default();
        e.new_book();
        e.settings = true;
        e.prefs.lines = true;
        e.prefs.spaces = true;
        e.prefs.ends = true;
        e.prefs.pair = true;
        let ctx = Context::default();
        book::configure(&ctx, &e.prefs);
        for j in 0..3 {
            e.tab = j;
            e.prefs.syntax = j != 1;
            e.prefs.wrap = j != 2;
            let _ = ctx.run(RawInput::default(), |ctx| {
                e.preferences(ctx);
                CentralPanel::default().show(ctx, |ui| e.code_ui(ui, 1.));
            });
        }
    }
}

#[test]
fn save_prompt_outcomes() {
    use rfd::MessageDialogResult::{Cancel, No, Yes};
    let mut e = Editor::default();
    e.new_book();
    assert!(!e.resolve_save(Cancel).unwrap());
    assert!(e.resolve_save(No).unwrap());
    assert!(e.dirty);
    let path = std::env::temp_dir().join(format!("fb2-confirm-{}.fb2", std::process::id()));
    write_book(&path, &e.xml, true).unwrap();
    e.path = Some(path.clone());
    e.stamp = fingerprint(&e.xml);
    e.blocks[1].rich.insert_text("Тест", 0);
    assert!(e.resolve_save(Yes).unwrap());
    assert!(!e.dirty);
    assert!(std::fs::read_to_string(&path).unwrap().contains("Тест"));
    e.dirty = true;
    std::fs::write(&path, "external").unwrap();
    assert!(e.resolve_save(Yes).is_err());
    assert!(e.dirty);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "external");
    std::fs::remove_file(path).unwrap();
}
