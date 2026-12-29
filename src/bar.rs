use super::*;
use base64::Engine;
fn strip(icon: usize) -> (&'static [u8], usize, usize) {
    macro_rules! table {
        ($file:literal) => {
            (
                include_bytes!(concat!("../assets/table_toolbar_", $file, ".bmp")).as_slice(),
                1,
                0,
            )
        };
    }
    match icon {
        0..=30 => (include_bytes!("../assets/Toolbar-032.png"), 31, icon),
        100..=134 => (
            include_bytes!("../assets/Toolbar_small.bmp"),
            35,
            icon - 100,
        ),
        200..=232 => (include_bytes!("../assets/struct.bmp"), 33, icon - 200),
        300 => table!("insert_row_above"),
        301 => table!("insert_row_below"),
        302 => table!("delete_row"),
        303 => table!("insert_column_left"),
        304 => table!("insert_column_right"),
        305 => table!("delete_column"),
        306 => table!("delete_table"),
        307 => table!("make_header_cells"),
        308 => table!("make_normal_cells"),
        _ => (include_bytes!("../assets/Scripts.bmp"), 1, 0),
    }
}
pub fn sprite(ui: &Ui, icon: usize, size: f32) -> Image<'static> {
    let (data, count, index) = strip(icon);
    let id = Id::new(("fbe-strip", icon - index));
    let handle = ui
        .ctx()
        .data(|d| d.get_temp::<TextureHandle>(id))
        .unwrap_or_else(|| {
            let mut pixels = ::image::load_from_memory(data)
                .expect("FBE toolbar")
                .to_rgba8();
            if matches!(icon, 100..=232 | 400) {
                // FBE keeps alpha in BI_RGB's fourth byte, ignored by some BMP decoders.
                let start = u32::from_le_bytes(data[10..14].try_into().unwrap()) as usize;
                let (w, h) = (pixels.width() as usize, pixels.height() as usize);
                for (i, p) in pixels.pixels_mut().enumerate() {
                    p.0[3] = data[start + ((h - 1 - i / w) * w + i % w) * 4 + 3];
                }
            }
            if icon >= 300 && icon <= 308 {
                for p in pixels.pixels_mut() {
                    if p.0[..3] == [255, 0, 255] {
                        p.0[3] = 0;
                    }
                }
            }
            let image = ColorImage::from_rgba_unmultiplied(
                [pixels.width() as usize, pixels.height() as usize],
                pixels.as_raw(),
            );
            let h = ui.ctx().load_texture(
                format!("fbe-{}", icon - index),
                image,
                TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(id, h.clone()));
            h
        });
    let count = count as f32;
    Image::new((handle.id(), Vec2::splat(size))).uv(Rect::from_min_max(
        pos2(index as f32 / count, 0.),
        pos2((index + 1) as f32 / count, 1.),
    ))
}
pub trait ButtonHint {
    fn hint_above(self, label: impl AsRef<str>) -> Self;
}

impl ButtonHint for Response {
    fn hint_above(self, label: impl AsRef<str>) -> Self {
        let Some(pos) = self.hover_pos() else {
            return self;
        };
        let ctx = &self.ctx;
        let style = ctx.style();
        let wait =
            style.interaction.tooltip_delay - ctx.input(|i| i.pointer.time_since_last_movement());
        if wait > 0. {
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(wait));
            return self;
        }
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, self.id.with("hint")));
        let screen = ctx.screen_rect();
        let text = painter.layout(
            label.as_ref().to_owned(),
            TextStyle::Body.resolve(&style),
            style.visuals.text_color(),
            style
                .spacing
                .tooltip_width
                .min((screen.width() - 16.).max(1.)),
        );
        let size = text.size() + vec2(16., 8.);
        let x = (pos.x - size.x / 2.)
            .clamp(screen.left(), (screen.right() - size.x).max(screen.left()));
        let above = pos.y - size.y - 10.;
        // У верхнего края окна оставляем зазор под всем указателем мыши.
        let y = if above >= screen.top() {
            above
        } else {
            pos.y + 32.
        };
        let rect = Rect::from_min_size(pos2(x, y), size);
        painter.rect(
            rect,
            4.,
            style.visuals.window_fill(),
            style.visuals.window_stroke(),
            StrokeKind::Inside,
        );
        painter.galley(rect.min + vec2(8., 4.), text, style.visuals.text_color());
        self
    }
}

pub fn tool(ui: &mut Ui, icon: usize, label: &str, on: bool, enabled: bool) -> bool {
    let size = if icon >= 100 { 18. } else { 22. };
    let img = sprite(ui, icon, size);
    let r = ui
        .add_enabled(enabled, ImageButton::new(img).selected(on).frame(false))
        .hint_above(label);
    if r.hovered() {
        ui.painter().rect_stroke(
            r.rect.expand(1.),
            2.,
            Stroke::new(1_f32, ui.visuals().hyperlink_color),
            StrokeKind::Outside,
        );
    }
    r.clicked()
}
impl Editor {
    fn clipboard(&mut self, cmd: usize) -> Result<(), String> {
        if let Some(text) = self.span_text() {
            let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
            if cmd == 14 {
                return self.replace_span(&cb.get_text().map_err(|e| e.to_string())?);
            }
            cb.set_text(text).map_err(|e| e.to_string())?;
            return if cmd == 12 {
                self.replace_span("")
            } else {
                Ok(())
            };
        }
        let sel = self.sel.clone();
        let range = if self.code {
            self.source.clone()
        } else {
            sel.range.clone()
        };
        let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        let text = if self.code {
            &self.xml
        } else {
            &self.selected().ok_or("Выберите абзац")?.text
        };
        let part = text.get(range.clone()).ok_or("Выделите фрагмент")?;
        if cmd != 14 {
            if part.is_empty() {
                return Err("Выделите текст".into());
            }
            cb.set_text(part.to_owned()).map_err(|e| e.to_string())?;
            if cmd == 13 {
                return Ok(());
            }
        }
        let value = if cmd == 14 {
            cb.get_text().map_err(|_| "В буфере нет текста")?
        } else {
            String::new()
        };
        if value.contains(['\n', '\r']) && self.can_paste_lines() {
            return self.replace_span(&value);
        }
        let next = range.start + value.len();
        if self.code {
            self.xml.replace_range(range, &value);
            self.reparse = true;
            self.source = next..next;
            self.prev_xml = None;
        } else {
            let r = self.selected().unwrap();
            let old = r.clone();
            let a = r.text[..range.start].chars().count();
            let b = a + r.text[range].chars().count();
            if b > a {
                r.delete_char_range(a..b);
            }
            if !value.is_empty() {
                r.insert_text(&value, a);
            }
            self.remember(Change::Text(sel.clone(), old));
            if let Some(t) = &mut self.blocks[sel.index].table {
                t.changed = true
            }
            self.sel.range = next..next;
        }
        self.find.reset();
        self.report.clear();
        self.dirty = true;
        self.go = true;
        Ok(())
    }
    pub fn new_book(&mut self) {
        if !self.confirm_save() {
            return;
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0" xmlns:l="http://www.w3.org/1999/xlink">
  <description>
    <title-info><genre>other</genre><author><first-name/><last-name/></author><book-title>Новая книга</book-title><lang>ru</lang></title-info>
    <document-info><author><nickname>Редактор</nickname></author><program-used>FB2 Rust</program-used><date/><id>fb2-rust-{stamp}</id><version>1.0</version></document-info>
  </description>
  <body><section><title><p>Глава 1</p></title><p></p></section></body>
</FictionBook>"#
        );
        self.discard_draft();
        *self = Self {
            recent: std::mem::take(&mut self.recent),
            panels: self.panels,
            prefs: self.prefs.clone(),
            tree: self.tree.fresh(),
            find: self.find.fresh(),
            extra: self.extra.fresh(),
            hidden: self.hidden,
            zoom: self.zoom,
            blocks: parse(&xml).unwrap(),
            info: description(&xml),
            xml,
            name: "Новая книга.fb2".into(),
            dirty: true,
            version: self.version + 1,
            ..Default::default()
        };
    }
    pub fn add_image(&mut self, insert: usize, missing: Option<&str>) -> Result<(), String> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Рисунки", &["png", "jpg", "jpeg", "gif"])
            .pick_file()
        else {
            return Ok(());
        };
        if self.prefs.ask
            && rfd::MessageDialog::new()
                .set_title("Вставка рисунка")
                .set_description(path.display().to_string())
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                != rfd::MessageDialogResult::Yes
        {
            return Ok(());
        }
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        let data = self.prefs.encode_image(data)?;
        let ext = match ::image::guess_format(&data) {
            Ok(::image::ImageFormat::Png) => "png",
            Ok(::image::ImageFormat::Jpeg) => "jpeg",
            Ok(::image::ImageFormat::Gif) => "gif",
            _ => return Err("Поддерживаются PNG, JPEG, GIF".into()),
        };
        sync(&mut self.xml, &mut self.blocks);
        let d = roxmltree::Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let root = d.root_element();
        let mut seq = 1;
        while d
            .descendants()
            .any(|n| n.attribute("id") == Some(format!("img-{seq}.{ext}").as_str()))
        {
            seq += 1;
        }
        let id = if let Some(link) = missing {
            let name = link.trim_start_matches('#');
            if name.is_empty() || d.descendants().any(|n| n.attribute("id") == Some(name)) {
                return Err("Пустой или занятый ID рисунка. Проверьте вложения книги.".into());
            }
            name.replace('&', "&amp;")
                .replace('"', "&quot;")
                .replace('<', "&lt;")
        } else {
            format!("img-{seq}.{ext}")
        };
        let mut xml = self.xml.clone();
        let end = xml.rfind("</").ok_or("Нет корневого элемента")?;
        let ns = "http://www.gribuser.ru/xml/fictionbook/2.0";
        let p = root
            .lookup_prefix(ns)
            .map_or(String::new(), |s| format!("{s}:"));
        xml.insert_str(
            end,
            &format!(
                "\n<{p}binary id=\"{id}\" content-type=\"image/{ext}\">{}</{p}binary>\n",
                base64::engine::general_purpose::STANDARD.encode(data)
            ),
        );
        let mut index = self.sel.index;
        if insert != 7 {
            let range = &self.blocks.get(index).ok_or("Выберите абзац")?.range;
            let block = d
                .descendants()
                .find(|n| n.is_element() && n.range() == *range)
                .ok_or("Выберите абзац")?;
            let a = block
                .ancestors()
                .find(|n| {
                    n.parent_element()
                        .is_some_and(|p| p.has_tag_name("section"))
                })
                .ok_or("Выберите абзац секции")?;
            let tag =
                format!("<{p}image xmlns:xl=\"http://www.w3.org/1999/xlink\" xl:href=\"#{id}\"/>");
            match insert {
                34 => {
                    if !matches!(
                        block.tag_name().name(),
                        "p" | "v" | "subtitle" | "text-author"
                    ) {
                        return Err("Установите курсор в тексте".into());
                    }
                    let mut r = self.blocks[index].rich.clone();
                    r.inline_image(self.sel.range.start, tag)?;
                    xml.replace_range(range.clone(), &r.xml());
                }
                35 => {
                    let sec = a.parent_element().ok_or("Нет секции")?;
                    let first = sec
                        .children()
                        .find(|c| {
                            c.is_element() && !matches!(c.tag_name().name(), "title" | "epigraph")
                        })
                        .ok_or("Нет текста")?;
                    if first.has_tag_name("image") {
                        return Err("В начале секции уже есть рисунок".into());
                    }
                    index = self
                        .blocks
                        .partition_point(|b| b.range.end <= first.range().start);
                    xml.insert_str(first.range().start, &tag);
                }
                _ => {
                    index = self
                        .blocks
                        .partition_point(|b| b.range.end <= a.range().end);
                    xml.insert_str(a.range().end, &tag);
                }
            }
        }
        self.commit(xml)?;
        self.sel.index = index;
        self.extra.cache.clear();
        self.message = format!("Добавлен #{id}");
        Ok(())
    }
    pub fn top(
        &mut self,
        ctx: &Context,
        current: usize,
        view: &mut usize,
        open: &mut bool,
        save: &mut bool,
        validate: &mut bool,
    ) {
        let loaded = !self.name.is_empty();
        let body = loaded && current == 1;
        if !self.prefs.folder.as_os_str().is_empty() {
            self.extra
                .roots
                .insert(std::mem::take(&mut self.prefs.folder));
        }
        self.extra.load_scripts();
        let mut command = None;
        Window::new("Справка • FB2 Rust 0.9.0")
            .open(&mut self.help)
            .show(ctx, |ui| {
                ui.label("F2 — сохранить • Shift+F2 — сохранить как • F8 — проверка");
                ui.label("Shift+Enter — разделить секцию или сделать выделенный абзац заголовком");
                ui.label("Дерево: Shift — диапазон, Ctrl — отдельные секции, ← и → — изменить вложенность");
                ui.label("Ctrl+F / Ctrl+H — поиск и замена • F6 — текст / XML");
                ui.label("Значки FictionBook Editor Next • GPL-3.0-or-later");
            });
        self.preferences(ctx);
        let mut action = None;
        let mut style = None;
        let modes = ["Описание документа", "Дизайн", "Код"];
        if loaded {
            ctx.input_mut(|i| {
                if self.code && i.consume_key(Modifiers::ALT, Key::Semicolon) {
                    action = Some("Пара")
                }
                if i.consume_key(Modifiers::CTRL, Key::Semicolon) {
                    action = Some("Ошибка")
                }
            });
        }
        if body {
            ctx.input_mut(|i| {
                for (m, k, label) in [
                    (Modifiers::CTRL, Key::Backspace, "Переход"),
                    (Modifiers::CTRL, Key::Enter, "Клонировать"),
                    (Modifiers::ALT, Key::Delete, "Склеить"),
                    (
                        Modifiers::CTRL | Modifiers::ALT,
                        Key::Space,
                        "Убрать внешний",
                    ),
                    (Modifiers::ALT | Modifiers::SHIFT, Key::B, "Тело"),
                    (Modifiers::CTRL, Key::D, "Добавить автора"),
                    (Modifiers::ALT, Key::A, "Автор"),
                    (Modifiers::CTRL, Key::T, "Добавить заголовок"),
                    (Modifiers::CTRL, Key::N, "Эпиграф"),
                    (Modifiers::CTRL, Key::J, "Аннотация"),
                    (Modifiers::CTRL, Key::P, "Стихи"),
                    (Modifiers::ALT, Key::C, "Цитата"),
                    (Modifiers::ALT, Key::T, "Таблица"),
                    (Modifiers::ALT, Key::S, "Подзаголовок"),
                    (Modifiers::ALT, Key::N, "Текст"),
                ] {
                    if i.consume_key(m, k) {
                        action = Some(label)
                    }
                }
                if i.consume_key(Modifiers::ALT, Key::M) {
                    command = Some(34)
                }
                for (k, n) in [
                    (Key::W, 24),
                    (Key::G, 35),
                    (Key::M, 8),
                    (Key::L, 23),
                    (Key::U, 25),
                ] {
                    if i.consume_key(Modifiers::CTRL, k) {
                        command = Some(n)
                    }
                }
            });
        }
        TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(4., 3.);
            menu::bar(ui, |ui| {
                ui.menu_button("Файл", |ui| {
                    for (n, title) in [
                        (0, "Создать"),
                        (1, "Открыть…     Ctrl+O"),
                        (2, "Сохранить     F2"),
                        (32, "Сохранить как…     Shift+F2"),
                        (33, "Сохранить копию…"),
                        (3, "Проверить FB2     F8"),
                    ] {
                        if ui
                            .add_enabled(
                                n < 2 || loaded,
                                Button::image_and_text(
                                    sprite(ui, if n == 32 || n == 33 { 2 } else { n }, 16.),
                                    title,
                                ),
                            )
                            .clicked()
                        {
                            command = Some(n);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    ui.menu_button("Импорт", |ui| {
                        if ui.button("Скрипты…").clicked() {
                            self.extra.scripts = true;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Экспорт", |ui| {
                        if ui.add_enabled(loaded, Button::new("Копия FB2…")).clicked() {
                            command = Some(33);
                            ui.close_menu();
                        }
                    });
                    ui.separator();
                    ui.menu_button("Предыдущие документы", |ui| {
                        if self.recent.is_empty() {
                            ui.label("Нет документов");
                        }
                        for path in &self.recent {
                            if ui.button(path.display().to_string()).clicked() {
                                self.reopen = Some(path.clone());
                                ui.close_menu();
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Открыть черновик…").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_directory(recovery())
                            .add_filter("Черновики", &["fb2"])
                            .pick_file()
                        {
                            match std::fs::read_to_string(path) {
                                Ok(xml) if self.confirm_save() => {
                                    self.restore_xml(xml);
                                }
                                Err(e) => self.message = e.to_string(),
                                _ => {}
                            }
                        }
                        ui.close_menu();
                    }
                    if ui.button("Выход").clicked() {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                });
                ui.menu_button("Правка", |ui| {
                    for (n, title) in [
                        (15, "Отменить   Ctrl+Z"),
                        (16, "Повторить   Ctrl+Y"),
                        (12, "Вырезать   Ctrl+X"),
                        (13, "Копировать   Ctrl+C"),
                        (14, "Вставить   Shift+Ins"),
                        (10, "Найти   Ctrl+F"),
                        (11, "Найти далее   F3"),
                        (111, "Заменить   Ctrl+H"),
                    ] {
                        if n == 12 || n == 10 {
                            ui.separator();
                        }
                        if ui
                            .add_enabled(
                                loaded
                                    && current != 0
                                    && match n {
                                        15 => self.code || body && !self.undo.is_empty(),
                                        16 => self.code || body && !self.redo.is_empty(),
                                        _ => true,
                                    },
                                Button::image_and_text(sprite(ui, n, 16.), title),
                            )
                            .clicked()
                        {
                            command = Some(n);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    for (label, key, cmd, enabled) in [
                        (
                            "Перейти к сноске или к ссылке",
                            "Ctrl+Backspace",
                            "Переход",
                            body,
                        ),
                        ("Перейти к парному тегу", "Alt+;", "Пара", self.code),
                        ("Перейти к ошибочному тегу", "Ctrl+;", "Ошибка", loaded),
                    ] {
                        if ui
                            .add_enabled(enabled, Button::new(label).shortcut_text(key))
                            .clicked()
                        {
                            action = Some(cmd);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    for (label, key) in [
                        ("Клонировать", "Ctrl+Enter"),
                        ("Разрезать", "Shift+Enter"),
                        ("Склеить", "Alt+Delete"),
                        ("Убрать внешний", "Ctrl+Alt+Spacebar"),
                    ] {
                        if ui
                            .add_enabled(body, Button::new(label).shortcut_text(key))
                            .clicked()
                        {
                            action = Some(label);
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button("Вид", |ui| {
                    for (j, label) in [
                        "Панель инструментов",
                        "Панель скриптов",
                        "Панель ссылок",
                        "Панель таблиц",
                        "Строка состояния",
                        "Структура книги    Ctrl+F5",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let hidden = if j == 5 {
                            &mut self.hidden
                        } else {
                            &mut self.panels[j]
                        };
                        let mut on = !*hidden;
                        if ui.checkbox(&mut on, *label).changed() {
                            *hidden = !on;
                        }
                    }
                    ui.separator();
                    for (i, title) in modes.iter().enumerate() {
                        if ui
                            .add_enabled(
                                loaded,
                                Button::image_and_text(sprite(ui, i + 4, 16.), *title)
                                    .shortcut_text(format!("Alt+F{}", i + 1))
                                    .selected(current == i),
                            )
                            .clicked()
                        {
                            command = Some(i + 4);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui
                        .checkbox(&mut self.extra.lite, "Ускоренный режим    F5")
                        .changed()
                    {
                        self.extra.cache.clear();
                    }
                    if ui.selectable_label(!self.extra.hide, "Свойства").clicked() {
                        self.extra.hide = !self.extra.hide;
                    }
                    if ui
                        .selectable_label(ui.visuals().dark_mode, "Тёмная тема")
                        .clicked()
                    {
                        ctx.set_theme(if ui.visuals().dark_mode {
                            Theme::Light
                        } else {
                            Theme::Dark
                        });
                    }
                    ui.separator();
                    for (n, label) in [
                        (10, "Увеличить   Ctrl++"),
                        (-10, "Уменьшить   Ctrl+−"),
                        (0, "100%   Ctrl+0"),
                    ] {
                        if ui.button(label).clicked() {
                            self.zoom = if n == 0 { 0 } else { self.zoom + n };
                        }
                    }
                });
                ui.menu_button("Добавить", |ui| {
                    for (icon, title, key, cmd) in [
                        (127, "Тело", "Alt+Shift+B", "Тело"),
                        (128, "Заголовок", "Ctrl+T", "Добавить заголовок"),
                        (129, "Эпиграф", "Ctrl+N", "Эпиграф"),
                        (130, "Аннотация", "Ctrl+J", "Аннотация"),
                        (29, "Автор", "Ctrl+D", "Добавить автора"),
                        (8, "Рисунок", "Ctrl+M", "pic"),
                        (8, "Рисунок в текст", "Alt+M", "inline"),
                        (131, "Стихи", "Ctrl+P", "Стихи"),
                        (132, "Цитата", "Alt+C", "Цитата"),
                        (133, "Таблица", "Alt+T", "Таблица"),
                        (8, "Рисунок секции", "Ctrl+G", "section"),
                        (7, "Прикрепить", "", "attach"),
                        (27, "Абзац", "", "Абзац"),
                        (27, "Пустая строка", "", "Пустая строка"),
                    ] {
                        if icon == 29 || icon == 7 {
                            ui.separator();
                        }
                        if ui
                            .add_enabled(
                                body && !cmd.is_empty(),
                                Button::image_and_text(sprite(ui, icon, 16.), title)
                                    .shortcut_text(key),
                            )
                            .clicked()
                        {
                            match cmd {
                                "pic" => command = Some(8),
                                "inline" => command = Some(34),
                                "section" => command = Some(35),
                                "attach" => command = Some(7),
                                _ => action = Some(cmd),
                            }
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button("Стиль", |ui| {
                    for (n, label, key) in [
                        (27, "Обычный", "Alt+N"),
                        (29, "Автор", "Alt+A"),
                        (28, "Подзаголовок", "Alt+S"),
                        (23, "Ссылка…", "Ctrl+L"),
                        (24, "Сноска…", "Ctrl+W"),
                        (25, "Удалить ссылку", "Ctrl+U"),
                    ] {
                        if n == 23 {
                            ui.separator();
                        }
                        if ui
                            .add_enabled(
                                body,
                                Button::image_and_text(sprite(ui, n, 16.), label)
                                    .shortcut_text(key),
                            )
                            .clicked()
                        {
                            match n {
                                27 => action = Some("Текст"),
                                29 => action = Some("Автор"),
                                28 => action = Some("Подзаголовок"),
                                _ => command = Some(n),
                            }
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    for (tag, label) in [
                        ("strong", "Полужирный"),
                        ("emphasis", "Курсив"),
                        ("sup", "Верхний индекс"),
                        ("sub", "Нижний индекс"),
                        ("strikethrough", "Зачёркнутый"),
                        ("code", "Код"),
                        ("clear", "Снять форматирование"),
                    ] {
                        if ui.add_enabled(body, Button::new(label)).clicked() {
                            style = Some(tag);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    for title in [
                        "Текст",
                        "Заголовок секции",
                        "Подзаголовок",
                        "Цитата",
                        "Преобразовать в абзацы",
                    ] {
                        if ui.add_enabled(body, Button::new(title)).clicked() {
                            action = Some(title);
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button("Сервис", |ui| {
                    if ui
                        .add_enabled(loaded && !self.code, Button::new("Вложения и ссылки…"))
                        .clicked()
                    {
                        sync(&mut self.xml, &mut self.blocks);
                        match attachments::Manager::scan(&self.xml) {
                            Ok(m) => self.attachments = Some(m),
                            Err(err) => self.message = err,
                        }
                        ui.close_menu();
                    }
                    if ui.button("Папки скриптов…").clicked() {
                        self.settings = true;
                        self.tab = 1;
                        ui.close_menu();
                    }
                    if ui.button("Библиотека и закрепление…").clicked() {
                        self.extra.scripts = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Настройки…").clicked() {
                        self.settings = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(loaded, Button::new("Проверить FB2   F8"))
                        .clicked()
                    {
                        *validate = true;
                        ui.close_menu();
                    }
                    if ui.button("Поиск в файлах   Ctrl+Shift+F").clicked() {
                        self.find.show(2);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Скрипты", |ui| self.folder_list(ui, body));
                ui.menu_button("Справка", |ui| {
                    for label in ["Помощь    F1", "О программе…"] {
                        if ui.button(label).clicked() {
                            self.help = true;
                            ui.close_menu();
                        }
                        ui.separator();
                    }
                });
            });
            ui.separator();
            if !self.panels[0] {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.;
                    for (n, label) in [
                        (0, "Создать"),
                        (1, "Открыть  Ctrl+O"),
                        (2, "Сохранить  F2"),
                        (3, "Проверить  F8"),
                        (4, "Описание  Alt+F1"),
                        (5, "Текст  Alt+F2"),
                        (6, "Исходный код  Alt+F3"),
                        (7, "Добавить вложение"),
                        (8, "Вставить рисунок"),
                        (10, "Найти  Ctrl+F"),
                        (11, "Далее  F3"),
                        (111, "Заменить  Ctrl+H"),
                        (12, "Вырезать  Ctrl+X"),
                        (13, "Копировать  Ctrl+C"),
                        (14, "Вставить  Ctrl+V"),
                        (15, "Отменить  Ctrl+Z"),
                        (16, "Повторить  Ctrl+Y"),
                        (23, "Ссылка  Ctrl+K"),
                        (25, "Убрать ссылку"),
                        (400, "Скрипты"),
                    ] {
                        if matches!(n, 3 | 4 | 7 | 10 | 12 | 15 | 23 | 400) {
                            ui.separator();
                        }
                        let enabled = match n {
                            0 | 1 | 400 => true,
                            7 | 8 | 23 | 25 => body,
                            15 => self.code || body && !self.undo.is_empty(),
                            16 => self.code || body && !self.redo.is_empty(),
                            10..=14 | 111 => loaded && current != 0,
                            _ => loaded,
                        };
                        if n == 400 {
                            ui.menu_image_button(sprite(ui, 400, 18.), |ui| {
                                self.folder_list(ui, body)
                            })
                            .response
                            .hint_above("Скрипты");
                            continue;
                        }
                        if tool(ui, n, label, n == current + 4 && loaded, enabled) {
                            command = Some(n);
                        }
                    }
                    ui.separator();
                    if ui
                        .add_enabled(loaded, Button::new("Сохранить копию…"))
                        .clicked()
                    {
                        command = Some(33);
                    }
                    if ui.selectable_label(!self.hidden, "Дерево").clicked() {
                        self.hidden = !self.hidden;
                    }
                    if ui.selectable_label(!self.extra.hide, "Свойства").clicked() {
                        self.extra.hide = !self.extra.hide;
                    }
                });
            }
            if !self.panels[1] {
                ui.horizontal_wrapped(|ui| {
                    ui.menu_image_text_button(sprite(ui, 400, 16.), "Скрипты ▾", |ui| {
                        self.folder_list(ui, body)
                    });
                    for p in self.extra.pins.intersection(&self.extra.files) {
                        if ui
                            .add_enabled(
                                body,
                                Button::new(clean(&p.file_stem().unwrap().to_string_lossy())),
                            )
                            .hint_above(p.display().to_string())
                            .clicked()
                        {
                            self.script.queued_selection = Some(self.sel.clone());
                            self.script.launch = Some(p.clone());
                        }
                    }
                });
            }
            if body {
                self.tools(ui);
            }
        });
        if let Some(tag) = style {
            self.apply(tag);
        }
        if let Some(label) = action {
            self.message = self.command(label).err().unwrap_or_default();
            self.go = self.message.is_empty();
            if self.code {
                *view = 2;
            }
        }
        if let Some(n) = command {
            match n {
                0 => self.new_book(),
                1 => *open = true,
                2 => *save = true,
                32 | 33 => {
                    self.save_mode = (n - 31) as u8;
                    *save = true;
                }
                3 => *validate = true,
                4..=6 => *view = n - 4,
                7 | 8 | 34 | 35 => {
                    if let Err(e) = self.add_image(n, None) {
                        self.message = e;
                    }
                }
                10 => self.find.show(0),
                11 => self.find.next(),
                111 => self.find.show(1),
                12..=14 => self.message = self.clipboard(n).err().unwrap_or_default(),
                15 | 16 if self.code => self.code_history(ctx, n == 16),
                15 => self.rollback(false),
                16 => self.rollback(true),
                23 | 24 => {
                    self.start_link();
                    self.note |= n == 24;
                }
                25 => self.message = self.set_link("").err().unwrap_or_default(),

                _ => {}
            }
        }
    }
}

impl Editor {
    fn rename_id(&mut self, new: &str) -> Result<(), String> {
        if !new.is_empty()
            && !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$")
                .unwrap()
                .is_match(new)
        {
            return Err("Начните ID с буквы или подчёркивания. Пробелы недопустимы.".into());
        }
        sync(&mut self.xml, &mut self.blocks);
        let sel = self.sel.clone();
        let d = roxmltree::Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let block = self.blocks.get(sel.index).ok_or("Нет блока")?;
        let mut node = d
            .descendants()
            .find(|n| n.is_element() && n.range() == block.range)
            .ok_or("Блок изменился")?;
        if let Some((y, x)) = sel.cell {
            node = node
                .children()
                .filter(|n| n.has_tag_name("tr"))
                .nth(y)
                .and_then(|row| row.children().filter(|n| n.is_element()).nth(x))
                .ok_or("Нет ячейки")?;
        }
        let old = node.attribute("id").unwrap_or("");
        if old == new {
            return Ok(());
        }
        if !new.is_empty() && d.descendants().any(|n| n.attribute("id") == Some(new)) {
            return Err("Этот ID уже занят".into());
        }
        let mut edits = vec![];
        if let Some(a) = node.attribute_node("id") {
            edits.push((
                a.range(),
                if new.is_empty() {
                    String::new()
                } else {
                    format!("id=\"{new}\"")
                },
            ));
        } else {
            let at = node.range().start
                + self.xml[node.range()]
                    .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
                    .unwrap();
            edits.push((at..at, format!(" id=\"{new}\"")));
        }
        if !old.is_empty() {
            let dest = format!("#{old}");
            for a in d
                .descendants()
                .flat_map(|n| n.attributes())
                .filter(|a| a.name() == "href" && a.value() == dest)
            {
                if new.is_empty() {
                    return Err("Есть ссылки на этот ID. Задайте другое имя.".into());
                }
                edits.push((a.range_value(), format!("#{new}")));
            }
        }
        edits.sort_by_key(|(r, _)| r.start);
        let mut xml = self.xml.clone();
        for (r, value) in edits.into_iter().rev() {
            xml.replace_range(r, &value);
        }
        self.commit(xml)?;
        self.sel = sel;
        Ok(())
    }
    pub fn id_dialog(&mut self, ctx: &Context) {
        let Some(mut name) = self.id_edit.take() else {
            return;
        };
        let (mut save, mut cancel) = (false, false);
        Modal::new(Id::new("rename_id")).show(ctx, |ui| {
            ui.heading("Идентификатор элемента");
            ui.label("При переименовании внутренние ссылки обновятся.");
            let field = ui.text_edit_singleline(&mut name);
            field.request_focus();
            ui.horizontal(|ui| {
                save = ui.button("Применить").clicked() || ui.input(|i| i.key_pressed(Key::Enter));
                cancel = ui.button("Отмена").clicked() || ui.input(|i| i.key_pressed(Key::Escape));
            });
        });
        if save {
            self.message = self.rename_id(name.trim()).err().unwrap_or_default();
        } else if !cancel {
            self.id_edit = Some(name);
        }
    }
}
#[test]
fn id_and_links() {
    let mut ed = Editor::default();
    let xml = include_str!("../Макет-0.5.fb2").replace("#river", "#boat");
    ed.commit(xml).unwrap();
    ed.sel.index = ed
        .blocks
        .iter()
        .position(|b| b.rich.id_value().as_deref() == Some("boat"))
        .unwrap();
    assert!(ed.rename_id("river").is_err());
    assert!(ed.rename_id("").is_err());
    ed.rename_id("boat2").unwrap();
    assert!(ed.xml.contains("href=\"#boat2\""));
    check::validate(&ed.xml).unwrap();
}

fn clean(s: &str) -> &str {
    s.trim_start_matches(|c: char| c.is_ascii_digit())
        .trim_start_matches("_")
}

fn script_folder(
    ui: &mut Ui,
    dir: &std::path::Path,
    files: &std::collections::BTreeSet<std::path::PathBuf>,
    body: bool,
    launch: &mut Option<std::path::PathBuf>,
) {
    let label = dir.file_name().unwrap_or(dir.as_os_str()).to_string_lossy();
    ui.push_id(dir, |ui| {
        let response = ui
            .menu_button(format!("       {label}"), |ui| {
                let mut subdirs = std::collections::BTreeSet::new();
                let mut entries = Vec::new();
                for path in files {
                    let Ok(relative) = path.strip_prefix(dir) else {
                        continue;
                    };
                    if path.parent() == Some(dir) {
                        entries.push(path);
                    } else if let Some(first) = relative.iter().next() {
                        subdirs.insert(dir.join(first));
                    }
                }
                ScrollArea::vertical()
                    .id_salt(dir)
                    .max_height(530.)
                    .show(ui, |ui| {
                        for sub in subdirs {
                            script_folder(ui, &sub, files, body, launch);
                        }
                        for file in entries {
                            let name = file.file_stem().unwrap_or_default().to_string_lossy();
                            if ui
                                .add_enabled(
                                    body,
                                    Button::image_and_text(
                                        script_icon(ui, file, false),
                                        clean(&name),
                                    ),
                                )
                                .hint_above(file.display().to_string())
                                .clicked()
                            {
                                *launch = Some(file.clone());
                                ui.close_menu();
                            }
                        }
                    });
            })
            .response;
        let rect =
            Rect::from_center_size(response.rect.left_center() + vec2(12., 0.), vec2(16., 16.));
        script_icon(ui, dir, true).paint_at(ui, rect);
        response.hint_above(dir.display().to_string());
    });
}

impl Editor {
    fn folder_list(&mut self, ui: &mut Ui, body: bool) {
        for root in self.extra.script_folders() {
            script_folder(ui, root, &self.extra.files, body, &mut self.script.launch);
        }
    }
}

pub(super) fn script_icon(ui: &Ui, path: &std::path::Path, folder: bool) -> Image<'static> {
    let id = Id::new(("script-icon", path, folder));
    let tex = ui
        .ctx()
        .data(|d| d.get_temp::<Option<TextureHandle>>(id))
        .unwrap_or_else(|| {
            let mut stem = if folder {
                path.as_os_str().to_owned()
            } else {
                path.with_extension("").into_os_string()
            };
            stem.push(".ico");
            let texture = [std::path::PathBuf::from(stem), path.join("folder.ico")]
                .into_iter()
                .take(if folder { 2 } else { 1 })
                .find_map(|p| {
                    if std::fs::metadata(&p).ok()?.len() > 2_000_000 {
                        return None;
                    }
                    let mut reader = ::image::ImageReader::open(p).ok()?;
                    let mut limits = ::image::Limits::default();
                    limits.max_image_width = Some(512);
                    limits.max_image_height = Some(512);
                    reader.limits(limits);
                    let pixels = reader.decode().ok()?.to_rgba8();
                    let image = ColorImage::from_rgba_unmultiplied(
                        [pixels.width() as usize, pixels.height() as usize],
                        pixels.as_raw(),
                    );
                    Some(
                        ui.ctx()
                            .load_texture("script-icon", image, TextureOptions::LINEAR),
                    )
                });
            ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
            texture
        });
    tex.map(|t| Image::new((t.id(), vec2(16., 16.))))
        .unwrap_or_else(|| sprite(ui, if folder { 1 } else { 400 }, 16.))
}
