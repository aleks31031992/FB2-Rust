use super::*;
use base64::Engine;
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
#[derive(Default)]
pub struct Extra {
    pub hide: bool,
    pub scripts: bool,
    roots: BTreeSet<PathBuf>,
    pub files: BTreeSet<PathBuf>,
    loaded: bool,
    pub folder: PathBuf,
    pub image_info: HashMap<String, (u32, u32, String, usize)>,
    pub cache: HashMap<String, Option<TextureHandle>>,
    pub lite: bool,
    pub pins: BTreeSet<PathBuf>,
    link: bool,
    url: String,
    filter: String,
}
pub fn covers(xml: &str) -> Vec<String> {
    let Ok(d) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    d.root_element()
        .children()
        .filter(|n| n.has_tag_name("description"))
        .flat_map(|d| d.descendants().filter(|n| n.has_tag_name("image")))
        .filter_map(|n| {
            n.attribute(("http://www.w3.org/1999/xlink", "href"))
                .map(str::to_owned)
        })
        .collect()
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
    pub fn reload(&mut self) {
        self.loaded = false;
        self.files.clear();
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
        if self.folder.is_dir() {
            scan(&self.folder, &mut self.files);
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
        let r = ui.label(format!("Рисунок   {id}"));
        if self.lite {
            return r;
        }
        if ui.is_rect_visible(r.rect) && !self.cache.contains_key(id) {
            if self.cache.len() >= 12 {
                self.cache.clear();
            }
            let texture = decode(xml, id, &mut self.image_info)
                .map(|im| ui.ctx().load_texture(id, im, TextureOptions::LINEAR));
            self.cache.insert(id.into(), texture);
        }
        match self.cache.get(id) {
            Some(Some(tex)) => {
                ui.add(Image::new(tex).max_size(vec2(ui.available_width(), 320.)));
            }
            Some(None) => {
                ui.weak("Нет данных изображения или формат не поддерживается");
            }
            None => {}
        }
        r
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
                    self.files.clear();
                    if self.folder.is_dir() {
                        scan(&self.folder, &mut self.files);
                    }
                    for p in &self.roots {
                        scan(p, &mut self.files)
                    }
                    if let Some(path) = config() {
                        let data = self
                            .roots
                            .iter()
                            .map(|p| p.display().to_string())
                            .collect::<Vec<_>>()
                            .join("\n");
                        if let Err(e) = std::fs::write(path, data) {
                            *message = e.to_string();
                        }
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
        self.extra.url = r.href(s).unwrap_or_default();
        sync(&mut self.xml, &mut self.blocks);
        self.targets = objects::targets(&self.xml);
        self.target = None;
        self.extra.link = true;
    }
    pub fn set_link(&mut self, url: &str) -> Result<(), String> {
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
        if !self.extra.hide {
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
                    } else if self.description {
                        ui.label("Описание книги");
                    } else {
                        ScrollArea::vertical()
                            .id_salt("props-scroll")
                            .show(ui, |ui| self.properties(ui));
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
                ui.label("Адрес страницы или #идентификатор");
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
                        if self.note && save && !url.starts_with("#") {
                            self.message = "Выберите внутреннюю цель сноски".into();
                            return;
                        }
                        self.message = self.linked(&url).err().unwrap_or_default();
                        self.extra.link = false;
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
