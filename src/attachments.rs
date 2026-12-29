use super::*;
use std::collections::HashMap;
use std::ops::Range;

const XLINK: &str = "http://www.w3.org/1999/xlink";
struct File {
    id: String,
    mime: String,
    node: Range<usize>,
    id_range: Range<usize>,
    refs: Vec<Range<usize>>,
    locked: bool,
}
impl File {
    fn unused(&self) -> bool {
        !self.locked && self.refs.is_empty()
    }
}

#[derive(Default)]
pub struct Manager {
    files: Vec<File>,
    issues: Vec<(usize, String)>,
    selected: Option<usize>,
    filter: String,
    unused: bool,
    name: String,
    confirm: bool,
    error: String,
    stamp: u64,
}

impl Manager {
    pub fn scan(xml: &str) -> Result<Self, String> {
        let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
        let root = doc.root_element();
        let mut state = Self {
            stamp: fingerprint(xml),
            ..Default::default()
        };
        let mut ids = HashMap::new();
        let mut indices = HashMap::new();
        for n in doc.descendants().filter(|n| n.is_element()) {
            if let Some(id) = n.attribute("id") {
                let count = ids.entry(id).or_insert(0);
                *count += 1;
                if *count == 2 {
                    state
                        .issues
                        .push((n.range().start, format!("Повторяется ID {id}")));
                }
            }
            if n.parent() != Some(root)
                || !n.has_tag_name("binary")
                || n.tag_name().namespace() != root.tag_name().namespace()
            {
                continue;
            }
            let Some(attr) = n
                .attribute_node("id")
                .filter(|a| !a.value().trim().is_empty())
            else {
                state
                    .issues
                    .push((n.range().start, "Вложение без ID".into()));
                continue;
            };
            indices.insert(attr.value(), state.files.len());
            state.files.push(File {
                id: attr.value().into(),
                mime: n.attribute("content-type").unwrap_or("не указан").into(),
                node: n.range(),
                id_range: attr.range_value(),
                refs: vec![],
                locked: false,
            });
        }
        let styles: Vec<_> = root
            .children()
            .filter(|n| n.has_tag_name("stylesheet"))
            .flat_map(|n| {
                n.children()
                    .filter(|v| v.is_text())
                    .filter_map(|v| v.text())
            })
            .collect();
        for f in &mut state.files {
            f.locked =
                ids.get(f.id.as_str()) != Some(&1) || styles.iter().any(|css| css.contains(&f.id));
        }
        for n in doc.descendants().filter(|n| n.is_element()) {
            let image = n.has_tag_name("image");
            let mut found = false;
            for a in n.attributes().filter(|a| a.name() == "href") {
                let raw = a.value();
                let value = raw.trim();
                let canonical = a.namespace() == Some(XLINK);
                found |= canonical && !value.is_empty() && value != "#";
                let target = value.strip_prefix('#');
                if image
                    && canonical
                    && target.is_none()
                    && !value.is_empty()
                    && !value.contains(':')
                {
                    state.issues.push((
                        n.range().start,
                        format!("Ссылка на рисунок без # — {value}"),
                    ));
                }
                if let Some(&j) = indices.get(target.unwrap_or(value)) {
                    let f = &mut state.files[j];
                    f.refs.push(a.range_value());
                    f.locked |= target.is_none() || !canonical || raw != value;
                    if image && !f.mime.starts_with("image/") {
                        state
                            .issues
                            .push((n.range().start, format!("У рисунка {value} тип {}", f.mime)));
                    }
                } else if let Some(id) = target.filter(|id| !id.is_empty()) {
                    if image || !ids.contains_key(id) {
                        let what = if image {
                            "Нет вложения"
                        } else {
                            "Не найдена цель"
                        };
                        state
                            .issues
                            .push((n.range().start, format!("{what} #{id}")));
                    }
                }
            }
            if image && !found {
                state
                    .issues
                    .push((n.range().start, "Рисунок без ссылки xlink:href".into()));
            }
            if n.has_tag_name("a") && !found {
                state
                    .issues
                    .push((n.range().start, "Ссылка без адреса".into()));
            }
        }
        state.issues.sort_by_key(|v| v.0);
        Ok(state)
    }
    fn edit(&self, e: &mut Editor, index: usize, new: Option<&str>) -> Result<(), String> {
        if e.code {
            return Err("Вернитесь в режим книги".into());
        }
        sync(&mut e.xml, &mut e.blocks);
        if self.stamp != fingerprint(&e.xml) {
            return Err("Книга изменилась. Откройте список заново.".into());
        }
        let f = self.files.get(index).ok_or("Выберите вложение")?;
        if f.locked {
            return Err("Проверьте ID и нестандартные ссылки".into());
        }
        let mut xml = e.xml.clone();
        if let Some(id) = new {
            if !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$")
                .unwrap()
                .is_match(id)
            {
                return Err("Начните ID с буквы или подчёркивания. Пробелы недопустимы.".into());
            }
            let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
            if doc.descendants().any(|n| n.attribute("id") == Some(id)) {
                return Err("Этот ID уже занят".into());
            }
            let mut changes = f.refs.clone();
            changes.push(f.id_range.clone());
            changes.sort_by_key(|r| r.start);
            let href = format!("#{id}");
            for r in changes.into_iter().rev() {
                let v = if r == f.id_range { id } else { &href };
                xml.replace_range(r, v);
            }
        } else {
            if !f.unused() {
                return Err("На вложение есть ссылки".into());
            }
            xml.replace_range(f.node.clone(), "");
        }
        let sel = e.sel.clone();
        e.commit(xml)?;
        e.sel = sel;
        e.extra.cache.clear();
        e.extra.image_info.clear();
        Ok(())
    }
}

impl Editor {
    pub fn attachments_ui(&mut self, ctx: &Context) {
        let Some(mut m) = self.attachments.take() else {
            return;
        };
        let mut close = false;
        let mut jump = None;
        let mut change = None;
        Modal::new(Id::new("attachments")).show(ctx, |ui| {
            ui.set_width((ctx.screen_rect().width() - 60.).clamp(300., 680.));
            ui.horizontal(|ui| {
                ui.heading("Вложения и ссылки");
                if ui.button("Закрыть").clicked() || ui.input(|i| i.key_pressed(Key::Escape))
                {
                    close = true;
                }
            });
            ScrollArea::vertical()
                .id_salt("attachment-content")
                .max_height((ctx.screen_rect().height() - 110.).max(125.))
                .show(ui, |ui| {
                    let unused = m.files.iter().filter(|f| f.unused()).count();
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Всего {} · Без ссылок {unused}", m.files.len()));
                        ui.checkbox(&mut m.unused, "Только без ссылок");
                        ui.add(
                            TextEdit::singleline(&mut m.filter)
                                .hint_text("Фильтр по ID")
                                .desired_width(155.),
                        );
                    });
                    let filter = m.filter.to_lowercase();
                    let rows: Vec<_> = m
                        .files
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| {
                            (!m.unused || f.unused())
                                && (filter.is_empty() || f.id.to_lowercase().contains(&filter))
                        })
                        .collect();
                    if !rows.iter().any(|(i, _)| Some(*i) == m.selected) {
                        m.selected = None;
                        m.confirm = false;
                    }
                    if rows.is_empty() {
                        ui.label("Нет подходящих вложений");
                    }
                    ScrollArea::vertical()
                        .id_salt("files")
                        .max_height(145.)
                        .show_rows(ui, 22., rows.len(), |ui, range| {
                            for k in range {
                                let (i, f) = rows[k];
                                let label = format!(
                                    "{}   ·   {}   ·   ссылок {}{}",
                                    f.id,
                                    f.mime,
                                    f.refs.len(),
                                    if f.locked {
                                        "   ·   защищено"
                                    } else {
                                        ""
                                    }
                                );
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 22.],
                                        Button::new(label)
                                            .selected(m.selected == Some(i))
                                            .truncate(),
                                    )
                                    .clicked()
                                {
                                    m.selected = Some(i);
                                    m.name = f.id.clone();
                                    m.confirm = false;
                                    m.error.clear();
                                }
                            }
                        });
                    if let Some(i) = m.selected {
                        let f = &m.files[i];
                        ui.separator();
                        if f.mime.starts_with("image/") && !f.locked {
                            ui.scope(|ui| {
                                ui.set_max_width(290.);
                                self.extra.picture(ui, &self.xml, &format!("#{}", f.id));
                            });
                        }
                        if f.locked {
                            ui.label("Проверьте повторяющиеся ID, стили и нестандартные ссылки.");
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Показать в XML").clicked() {
                                jump = Some(f.node.start);
                            }
                            if let Some(r) = f.refs.first() {
                                if ui.button("Первая ссылка").clicked() {
                                    jump = Some(r.start);
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("ID");
                            ui.add(TextEdit::singleline(&mut m.name).desired_width(195.));
                            if ui
                                .add_enabled(
                                    !f.locked && m.name != f.id,
                                    Button::new("Переименовать"),
                                )
                                .clicked()
                            {
                                change = Some((i, Some(m.name.clone())));
                            }
                            if ui
                                .add_enabled(f.unused(), Button::new("Удалить…"))
                                .clicked()
                            {
                                m.confirm = true;
                            }
                        });
                        if m.confirm {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(format!("Удалить {} из книги?", f.id));
                                if ui.button("Да, удалить").clicked() {
                                    change = Some((i, None));
                                }
                                if ui.button("Отмена").clicked() {
                                    m.confirm = false;
                                }
                            });
                        }
                    }
                    if !m.error.is_empty() {
                        ui.colored_label(ui.visuals().error_fg_color, &m.error);
                    }
                    ui.separator();
                    ui.strong(format!("Замечания по ссылкам и ID · {}", m.issues.len()));
                    ScrollArea::vertical()
                        .id_salt("issues")
                        .max_height(112.)
                        .show_rows(ui, 22., m.issues.len(), |ui, range| {
                            for j in range {
                                let (at, label) = &m.issues[j];
                                if ui.link(label).clicked() {
                                    jump = Some(*at);
                                }
                            }
                        });
                });
        });
        if close {
            return;
        }
        if let Some(at) = jump {
            sync(&mut self.xml, &mut self.blocks);
            if fingerprint(&self.xml) == m.stamp {
                self.folds = Default::default();
                self.source = at..at;
                self.code = true;
                self.description = false;
                self.prev_xml = None;
                self.go = true;
                return;
            }
            m.error = "Книга изменилась. Откройте список заново.".into();
        }
        if let Some((i, id)) = change {
            match m
                .edit(self, i, id.as_deref())
                .and_then(|_| Manager::scan(&self.xml))
            {
                Ok(mut updated) => {
                    updated.unused = m.unused;
                    updated.filter = m.filter;
                    m = updated;
                }
                Err(err) => m.error = err,
            }
        }
        self.attachments = Some(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Editor {
        let mut e = Editor::default();
        e.new_book();
        let xml=e.xml.replace("<lang>",r##"<coverpage><image l:href="#pic"/></coverpage><lang>"##)
            .replace("<p></p>",r##"<p id="here"><image l:href='#pic'/> <a l:href="#pic">см.</a></p>"##)
            .replace("</FictionBook>",r#"<binary id="pic" content-type="image/png">AQ==</binary><binary id="extra" content-type="image/png">Ag==</binary></FictionBook>"#);
        e.commit(xml).unwrap();
        e
    }

    #[test]
    fn rename_remove_and_undo() {
        let mut e = sample();
        let old = e.xml.clone();
        let m = Manager::scan(&old).unwrap();
        assert_eq!(m.files[0].refs.len(), 3);
        assert!(m.issues.is_empty());
        assert!(m.edit(&mut e, 0, None).is_err());
        assert!(m.edit(&mut e, 0, Some("here")).is_err());
        assert!(m.edit(&mut e, 0, Some("bad id")).is_err());
        assert_eq!(old, e.xml);
        m.edit(&mut e, 0, Some("новый.png")).unwrap();
        assert_eq!(e.xml.matches("#новый.png").count(), 3);
        assert!(e.xml.contains("l:href='#новый.png'"));
        assert_eq!(e.covers[0].1, "#новый.png");
        assert!(m.edit(&mut e, 1, None).is_err());
        let next = Manager::scan(&e.xml).unwrap();
        assert!(next.files[1].unused());
        next.edit(&mut e, 1, None).unwrap();
        assert!(!e.xml.contains("Ag=="));
        assert!(e.xml.contains("AQ=="));
        check::validate(&e.xml).unwrap();
        e.rollback(false);
        e.rollback(false);
        assert_eq!(e.xml, old);
    }

    #[test]
    fn broken_links_and_protected_files() {
        let xml = r##"<FictionBook xmlns:x="http://www.w3.org/1999/xlink">
        <stylesheet>url(#style)</stylesheet>
        <body><section id="dup"><image x:href="#dup"/><image/><image x:href="#unknown"/><a x:href="#missing"/><a x:href="https://example.org"/><image href="#raw"/></section></body>
        <binary id="dup"/><binary id="raw"/><binary id="style"/><binary id="again"/><binary id="again"/></FictionBook>"##;
        let m = Manager::scan(xml).unwrap();
        assert!(m.files.iter().all(|f| f.locked));
        assert!(m
            .issues
            .iter()
            .any(|(i, s)| s.contains("#unknown") && xml[*i..].starts_with("<image")));
        assert!(m
            .issues
            .iter()
            .any(|(i, s)| s.contains("#missing") && xml[*i..].starts_with("<a ")));
        assert!(m.issues.iter().any(|(_, s)| s.contains("без ссылки")));
        assert!(!m.issues.iter().any(|(_, s)| s.contains("example.org")));
    }

    #[test]
    fn attachment_dialog_escape() {
        let mut e = sample();
        let ctx = Context::default();
        e.attachments = Some(Manager::scan(&e.xml).unwrap());
        let old = e.xml.clone();
        let _ = ctx.run(RawInput::default(), |ctx| e.attachments_ui(ctx));
        assert!(e.attachments.is_some());
        let _ = ctx.run(
            RawInput {
                events: vec![Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ctx| e.attachments_ui(ctx),
        );
        assert!(e.attachments.is_none());
        assert_eq!(old, e.xml);
    }

    #[test]
    fn click_unused_file() {
        let mut e = sample();
        let ctx = Context::default();
        e.attachments = Some(Manager::scan(&e.xml).unwrap());
        let frame = |e: &mut Editor, events: Vec<Event>| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| e.attachments_ui(ctx),
            )
        };
        for _ in 0..3 {
            frame(&mut e, vec![]);
        }
        let output = frame(&mut e, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                epaint::Shape::Text(t) if t.galley.text().starts_with("extra ") => {
                    Some(t.pos + vec2(6., 6.))
                }
                _ => None,
            })
            .unwrap();
        for pressed in [true, false] {
            frame(
                &mut e,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        let m = e.attachments.unwrap();
        assert_eq!(m.name, "extra");
        assert!(!m.confirm);
    }
}
