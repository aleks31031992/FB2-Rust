use super::*;
use base64::Engine;
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
#[derive(Default)]
pub struct Extra {
    pub hide: bool,
    pub scripts: bool,
    pub roots: BTreeSet<PathBuf>,
    pub files: BTreeSet<PathBuf>,
    loaded: bool,
    pub image_info: HashMap<String, (u32, u32, String, usize)>,
    pub cache: HashMap<String, Option<TextureHandle>>,
    pub lite: bool,
    pub pins: BTreeSet<PathBuf>,
    link: bool,
    url: String,
    note_text: String,
    link_error: String,
    filter: String,
}
pub fn covers(xml: &str) -> Vec<(usize, String)> {
    let Ok(d) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut result = Vec::new();
    for group in d
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("description"))
        .flat_map(|n| n.children())
    {
        let tab = match group.tag_name().name() {
            "title-info" => 0,
            "src-title-info" => 1,
            _ => continue,
        };
        for image in group
            .children()
            .filter(|n| n.has_tag_name("coverpage"))
            .flat_map(|n| n.children())
            .filter(|n| n.has_tag_name("image"))
        {
            if let Some(id) = image.attribute(("http://www.w3.org/1999/xlink", "href")) {
                result.push((tab, id.to_string()));
            }
        }
    }
    result
}
fn config() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|p| PathBuf::from(p).join(".fb2-rust-scripts.txt"))
}
fn scan(p: &std::path::Path, files: &mut BTreeSet<PathBuf>) {
    if p.is_symlink() {
        return;
    }
    if p.is_dir() {
        if let Ok(list) = p.read_dir() {
            for item in list.flatten() {
                scan(&item.path(), files)
            }
        }
    } else if p.is_file() && p.extension().is_some_and(|s| s.eq_ignore_ascii_case("js")) {
        files.insert(p.to_owned());
    }
}
fn decode(
    xml: &str,
    id: &str,
    info: &mut HashMap<String, (u32, u32, String, usize)>,
) -> Option<ColorImage> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    let binary = doc.root_element().children().find(|n| {
        n.has_tag_name("binary") && n.attribute("id") == Some(id.trim_start_matches('#'))
    })?;
    let data = binary.text()?;
    if data.len() > 32 * 1024 * 1024 {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(
            data.bytes()
                .filter(|b| !b.is_ascii_whitespace())
                .collect::<Vec<_>>(),
        )
        .ok()?;
    let len = bytes.len();
    let mut reader = ::image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = ::image::Limits::default();
    limits.max_alloc = Some(96 * 1024 * 1024);
    limits.max_image_width = Some(10000);
    limits.max_image_height = Some(10000);
    reader.limits(limits);
    let mut img = reader.decode().ok()?;
    info.insert(
        id.to_owned(),
        (
            img.width(),
            img.height(),
            binary.attribute("content-type").unwrap_or("image").into(),
            len,
        ),
    );
    if img.width() > 900 || img.height() > 700 {
        img = img.thumbnail(900, 700);
    }
    let rgba = img.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    ))
}
impl Extra {
    pub fn script_folders(&self) -> impl Iterator<Item = &std::path::Path> {
        self.roots
            .iter()
            .map(PathBuf::as_path)
            .filter(|p| p.is_dir())
    }
    pub fn set_sources(&mut self, roots: BTreeSet<PathBuf>) -> Result<(), String> {
        let path = config().ok_or("Нет папки настроек")?;
        let data = roots
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        write_book(&path, &data, false).map_err(|e| e.to_string())?;
        self.roots = roots;
        self.files.clear();
        for p in &self.roots {
            scan(p, &mut self.files);
        }
        Ok(())
    }
    pub fn load_scripts(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Some(p) = config() {
            if let Ok(data) = std::fs::read_to_string(&p) {
                self.roots.extend(data.lines().map(PathBuf::from));
            }
            if let Ok(data) = std::fs::read_to_string(p.with_extension("pins")) {
                self.pins.extend(data.lines().map(PathBuf::from));
            }
        }
        for root in &self.roots {
            scan(root, &mut self.files)
        }
    }
    pub fn fresh(&mut self) -> Self {
        self.cache.clear();
        self.image_info.clear();
        self.link = false;
        std::mem::take(self)
    }
    pub fn picture(&mut self, ui: &mut Ui, xml: &str, id: &str) -> Response {
        if self.lite {
            return ui.label(format!("Рисунок {id} · F5 — показать"));
        }
        // Размер не зависит от того, успела ли загрузиться текстура.
        let width = ui.available_width();
        let size = vec2(width, (width * 0.44).clamp(128., 320.));
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        if !ui.is_rect_visible(rect) {
            return response;
        }
        if !self.cache.contains_key(id) {
            if self.cache.len() >= 24 {
                if let Some(old) = self.cache.keys().next().cloned() {
                    self.cache.remove(&old);
                }
            }
            let texture = decode(xml, id, &mut self.image_info)
                .map(|im| ui.ctx().load_texture(id, im, TextureOptions::LINEAR));
            self.cache.insert(id.into(), texture);
        }
        let painter = ui.painter_at(rect);
        let stroke = Stroke::new(1_f32, ui.visuals().widgets.noninteractive.bg_stroke.color);
        painter.rect_stroke(rect, 3., stroke, StrokeKind::Inside);
        if let Some(Some(tex)) = self.cache.get(id) {
            let pixels = tex.size_vec2();
            let scale = (rect.shrink(5.).size() / pixels).min_elem().clamp(0., 1.);
            let target = Rect::from_center_size(rect.center(), pixels * scale);
            painter.image(
                tex.id(),
                target,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            return response.on_hover_text(id);
        }
        let center = rect.center();
        let ink = ui.visuals().weak_text_color();
        let pen = Stroke::new(2_f32, ink);
        let icon = Rect::from_center_size(center - vec2(0., 22.), vec2(56., 38.));
        painter.rect_stroke(icon, 3., pen, StrokeKind::Inside);
        painter.circle_filled(icon.left_top() + vec2(13., 11.), 4., ink);
        painter.line_segment([icon.left_bottom(), icon.center()], pen);
        painter.line_segment([icon.center(), icon.right_bottom()], pen);
        let help = "Двойной щелчок — выбрать рисунок";
        painter.text(
            center + vec2(0., 20.),
            Align2::CENTER_CENTER,
            format!("Рисунок недоступен {id}\n{help}"),
            FontId::proportional(14.),
            ui.visuals().text_color(),
        );
        response
    }
    fn scripts_window(
        &mut self,
        ctx: &Context,
        message: &mut String,
        launch: &mut Option<PathBuf>,
    ) {
        if !self.scripts {
            return;
        }
        self.load_scripts();
        let mut refresh = false;
        let mut open = true;
        Window::new("Библиотека скриптов FBE")
            .default_width(540.)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    "Пробный запуск FBE. Выбирайте доверенные скрипты. Результат можно отклонить.",
                );
                ui.horizontal(|ui| {
                    if ui.button("+ Папки").clicked() {
                        if let Some(paths) = rfd::FileDialog::new().pick_folders() {
                            self.roots.extend(paths);
                            refresh = true;
                        }
                    }
                    if ui.button("+ Файлы JS").clicked() {
                        if let Some(paths) = rfd::FileDialog::new()
                            .add_filter("JavaScript", &["js"])
                            .pick_files()
                        {
                            self.roots.extend(paths);
                            refresh = true;
                        }
                    }
                    if ui.button("Обновить").clicked() {
                        refresh = true;
                    }
                });
                ScrollArea::vertical()
                    .id_salt("roots")
                    .max_height(120.)
                    .show(ui, |ui| {
                        self.roots.retain(|p| {
                            ui.horizontal(|ui| {
                                let rm = ui
                                    .small_button("×")
                                    .on_hover_text("Убрать источник из списка")
                                    .clicked();
                                ui.label(p.display().to_string());
                                refresh |= rm;
                                !rm
                            })
                            .inner
                        });
                    });
                if refresh {
                    if let Err(e) = self.set_sources(self.roots.clone()) {
                        *message = e;
                    }
                }
                ui.separator();
                ui.label(format!("Найдено скриптов: {}", self.files.len()));
                ui.text_edit_singleline(&mut self.filter);
                let needle = self.filter.to_lowercase();
                ScrollArea::vertical()
                    .id_salt("files")
                    .max_height(260.)
                    .show(ui, |ui| {
                        for p in &self.files {
                            if p.display().to_string().to_lowercase().contains(&needle) {
                                ui.horizontal(|ui| {
                                    let mut pinned = self.pins.contains(p);
                                    if ui
                                        .checkbox(&mut pinned, "")
                                        .on_hover_text("На панель быстрого запуска")
                                        .changed()
                                    {
                                        if pinned {
                                            self.pins.insert(p.clone());
                                        } else {
                                            self.pins.remove(p);
                                        }
                                        if let Some(path) = config() {
                                            if let Err(e) = std::fs::write(
                                                path.with_extension("pins"),
                                                self.pins
                                                    .iter()
                                                    .map(|p| p.display().to_string())
                                                    .collect::<Vec<_>>()
                                                    .join("\n"),
                                            ) {
                                                *message = e.to_string();
                                            }
                                        }
                                    }
                                    if ui.small_button("Запустить").clicked() {
                                        *launch = Some(p.clone());
                                    }
                                    ui.add(bar::script_icon(ui, p, false));
                                    ui.label(p.file_name().unwrap().to_string_lossy())
                                        .on_hover_text(p.display().to_string());
                                });
                            }
                        }
                    });
            });
        self.scripts = open;
    }
}
impl Editor {
    pub fn start_link(&mut self) {
        self.note = false;
        let s = self.sel.range.clone();
        let Some(r) = self.selected() else { return };
        let note = r.is_note(s.clone());
        self.extra.url = r.href(s).unwrap_or_default();
        self.note = note;
        self.extra.note_text.clear();
        self.extra.link_error.clear();
        sync(&mut self.xml, &mut self.blocks);
        self.targets = objects::targets(&self.xml);
        self.target = None;
        self.extra.link = true;
    }
    pub fn set_link(&mut self, url: &str) -> Result<(), String> {
        if self.span_bounds().is_some() {
            return Err("Для ссылки выделите текст в одном абзаце".into());
        }
        let mut sel = self.sel.clone();
        let note = self.note;
        let r = self.selected().ok_or("Выберите абзац")?;
        if sel.range.is_empty() && r.href(sel.range.clone()).is_none() {
            sel.range = nav::word(&r.text, sel.range.start);
        }
        let old = r.clone();
        r.link(sel.range.clone(), url)?;
        if note && !url.is_empty() {
            r.note();
        }
        if let Some(t) = &mut self.blocks[sel.index].table {
            t.changed = true;
        }
        self.remember(Change::Text(sel, old));
        self.dirty = true;
        Ok(())
    }
    pub fn extras(&mut self, ctx: &Context) {
        self.extra
            .scripts_window(ctx, &mut self.message, &mut self.script.launch);
        self.scripts_ui(ctx);
        if !self.extra.hide && (self.code || self.description) {
            SidePanel::right("props")
                .default_width(212.)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.heading("Свойства");
                    ui.separator();
                    if ui
                        .checkbox(&mut self.extra.lite, "Без загрузки рисунков")
                        .changed()
                    {
                        self.extra.cache.clear();
                    }
                    if self.name.is_empty() {
                        return;
                    }
                    ui.separator();
                    if self.code {
                        let s = &self.xml[..self.xml.floor_char_boundary(self.source.start)];
                        ui.label(format!(
                            "Строка {} • столбец {}",
                            s.matches('\n').count() + 1,
                            s.rsplit('\n').next().unwrap().chars().count() + 1
                        ));
                    } else {
                        ui.label("Описание книги");
                    }
                });
        }
        if self.extra.link && !self.code {
            let mut open = true;
            Modal::new(Id::new("link_dialog")).show(ctx, |ui| {
                ui.set_width(460.);
                ui.heading(if self.note {
                    "Сноска"
                } else {
                    "Ссылка"
                });
                ui.checkbox(&mut self.note, "Ссылка на примечание");
                if self.note {
                    ui.label("Новое примечание");
                    ui.add(
                        TextEdit::multiline(&mut self.extra.note_text)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    if ui
                        .add_enabled(
                            !self.extra.note_text.trim().is_empty(),
                            Button::new("Создать примечание и ссылку"),
                        )
                        .clicked()
                    {
                        let text = self.extra.note_text.clone();
                        match self.create_note(&text) {
                            Ok(()) => {
                                self.extra.link = false;
                                return;
                            }
                            Err(e) => self.extra.link_error = e,
                        }
                    }
                    ui.separator();
                    ui.label("Существующее примечание (#идентификатор)");
                } else {
                    ui.label("Адрес страницы или #идентификатор");
                }
                if !self.extra.link_error.is_empty() {
                    ui.colored_label(ui.visuals().error_fg_color, &self.extra.link_error);
                }
                ui.text_edit_singleline(&mut self.extra.url);
                ui.label("Выберите объект. Недостающий ID будет создан при применении.");
                ScrollArea::vertical().max_height(210.).show_rows(
                    ui,
                    20.,
                    self.targets.len(),
                    |ui, range| {
                        for j in range {
                            let t = &self.targets[j];
                            if ui
                                .selectable_label(self.target == Some(j), &t.label)
                                .clicked()
                            {
                                self.target = Some(j);
                                self.extra.url = format!("#{}", t.id);
                            }
                        }
                    },
                );
                if ui.button("Отмена").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    open = false;
                }
                ui.horizontal(|ui| {
                    let save = ui
                        .add_enabled(!self.extra.url.trim().is_empty(), Button::new("Применить"))
                        .clicked();
                    if save || ui.button("Убрать ссылку").clicked() {
                        let url = if save {
                            self.extra.url.trim().to_owned()
                        } else {
                            String::new()
                        };
                        if self.note && save && (!url.starts_with("#") || url.len() == 1) {
                            self.extra.link_error = "Выберите внутреннюю цель сноски".into();
                            return;
                        }
                        match self.linked(&url) {
                            Ok(()) => self.extra.link = false,
                            Err(e) => self.extra.link_error = e,
                        }
                    }
                });
            });
            self.extra.link &= open;
            if !self.extra.link {
                self.note = false;
            }
        }
    }
}

#[test]
fn missing_image_and_link() {
    let xml = include_str!("../Макет.fb2").replace(
        "<table>",
        r##"<image l:href="#photo.jpg"/><empty-line/><table>"##,
    );
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    assert!(ed.blocks.iter().any(|b| b.images == ["#photo.jpg"]));
    assert!(check::validate(&ed.xml).unwrap().contains("#photo.jpg"));
    ed.sel.range = 0..2;
    ed.set_link("https://example.org/?a=1&b=2").unwrap();
    sync(&mut ed.xml, &mut ed.blocks);
    assert!(ed.xml.contains("a=1&amp;b=2"));
    check::validate(&ed.xml).unwrap();
}

#[test]
fn import_sources() {
    let root = std::env::temp_dir().join(format!("fbe-test-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let mut paths = BTreeSet::new();
    for dir in ["one", "two"] {
        let d = root.join(dir);
        std::fs::create_dir(&d).unwrap();
        let file = d.join("script.js");
        std::fs::write(&file, b"").unwrap();
        scan(&d, &mut paths);
        scan(&file, &mut paths);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(d).unwrap();
    }
    std::fs::remove_dir(root).unwrap();
    assert_eq!(paths.len(), 2);
}

#[test]
fn picture_keeps_its_space_and_loads_embedded_data() {
    let mut data = std::io::Cursor::new(Vec::new());
    ::image::DynamicImage::new_rgb8(48, 24)
        .write_to(&mut data, ::image::ImageFormat::Png)
        .unwrap();
    let encoded = base64::engine::general_purpose::STANDARD.encode(data.into_inner());
    let xml = format!(
        r#"<FictionBook><binary id="test.png" content-type="image/png">{encoded}</binary></FictionBook>"#
    );
    let ctx = Context::default();
    let mut extra = Extra::default();
    let _ = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            let before = extra.picture(ui, &xml, "#missing").rect.size();
            let after = extra.picture(ui, &xml, "#test.png").rect.size();
            assert_eq!(before, after);
        });
    });
    assert!(matches!(extra.cache.get("#missing"), Some(None)));
    assert_eq!(extra.cache["#test.png"].as_ref().unwrap().size(), [48, 24]);
}

#[test]
fn only_explicit_folders_in_menu() {
    let mut extra = Extra::default();
    let dir = std::path::PathBuf::from("Scripts");
    let file = dir.join("Таблицы.js");
    extra.files.insert(file.clone());
    extra.roots.insert(file);
    assert_eq!(extra.script_folders().count(), 0);
    extra.roots.insert(dir.clone());
    assert_eq!(extra.script_folders().collect::<Vec<_>>(), [dir.as_path()]);
    extra.roots.clear();
    assert_eq!(extra.script_folders().count(), 0);
}
