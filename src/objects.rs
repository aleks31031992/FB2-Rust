use super::*;
pub struct Target {
    pub label: String,
    pub id: String,
    pub at: Option<usize>,
}
pub fn targets(xml: &str) -> Vec<Target> {
    let Ok(d) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut ids: std::collections::HashSet<_> = d
        .descendants()
        .filter_map(|n| n.attribute("id").map(str::to_owned))
        .collect();
    let mut v = vec![];
    let mut seq = 1;
    for n in d.descendants().filter(|n| n.is_element()) {
        let kind = match n.tag_name().name() {
            "section" => "Секция",
            "table" => "Таблица",
            "image"
                if n.parent_element()
                    .is_some_and(|p| matches!(p.tag_name().name(), "section" | "body")) =>
            {
                "Рисунок"
            }
            "binary" => "Вложение",
            "p" if n.attribute("id").is_some() => "Абзац",
            _ => continue,
        };
        let mut at = None;
        let id = if let Some(id) = n.attribute("id") {
            id.to_string()
        } else {
            let mut id = format!("fb-{}-{seq}", n.tag_name().name());
            while ids.contains(&id) {
                seq += 1;
                id = format!("fb-{}-{seq}", n.tag_name().name());
            }
            seq += 1;
            ids.insert(id.clone());
            let start = n.range().start;
            at = xml[n.range()]
                .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .map(|i| i + start);
            id
        };
        let hint = if kind == "Вложение" {
            String::new()
        } else if kind == "Рисунок" {
            n.attribute(("http://www.w3.org/1999/xlink", "href"))
                .unwrap_or("")
                .into()
        } else {
            n.descendants()
                .filter(|a| a.is_text())
                .filter_map(|a| a.text().map(str::trim))
                .filter(|s| !s.is_empty())
                .next()
                .unwrap_or("")
                .chars()
                .take(42)
                .collect()
        };
        v.push(Target {
            label: format!("{kind}  {hint}  #{id}"),
            id,
            at,
        });
    }
    v
}
impl Editor {
    pub fn commit(&mut self, xml: String) -> Result<(), String> {
        let blocks = parse(&xml)?;
        self.remember(Change::Document(self.xml.clone()));
        self.xml = xml;
        self.blocks = blocks;
        self.version += 1;
        self.dirty = true;
        self.anchor = None;
        self.find.reset();
        self.info = description(&self.xml);
        self.covers = extras::covers(&self.xml);
        self.sel = Default::default();
        self.report.clear();
        Ok(())
    }
    pub fn linked(&mut self, url: &str) -> Result<(), String> {
        if self.span_bounds().is_some() {
            return Err("Для ссылки выделите текст в одном абзаце".into());
        }
        let mut s = self.sel.clone();
        let target = self
            .target
            .and_then(|j| self.targets.get(j))
            .filter(|t| url == format!("#{}", t.id))
            .and_then(|t| t.at);
        if let Some(at) = target {
            sync(&mut self.xml, &mut self.blocks);
            let mut xml = self.xml.clone();
            xml.insert_str(at, &format!(" id=\"{}\"", &url[1..]));
            let mut blocks = parse(&xml)?;
            let b = blocks.get_mut(s.index).ok_or("Нет абзаца")?;
            let r = if let Some((y, x)) = s.cell {
                let t = b.table.as_mut().ok_or("Нет таблицы")?;
                t.changed = true;
                &mut t.rows[y].cells[x]
            } else {
                &mut b.rich
            };
            if s.range.is_empty() && r.href(s.range.clone()).is_none() {
                s.range = nav::word(&r.text, s.range.start)
            }
            r.link(s.range.clone(), url)?;
            if self.note {
                r.note();
            }
            sync(&mut xml, &mut blocks);
            self.commit(xml)?;
            self.sel = s;
            Ok(())
        } else {
            self.set_link(url)
        }
    }
    pub fn properties(&mut self, ui: &mut Ui) {
        let Some(b) = self.blocks.get(self.sel.index) else {
            return;
        };
        ui.strong(&b.kind);
        for (depth, key) in b.sections.iter().enumerate() {
            if let Some((j, first)) = self
                .blocks
                .iter()
                .enumerate()
                .find(|(_, a)| a.sections.get(depth) == Some(key))
            {
                let label = if first.heading && first.sections.len() == depth + 1 {
                    first.rich.text.clone()
                } else {
                    format!("Секция с блока {}", j + 1)
                };
                ui.label(format!("{}└ {}", "  ".repeat(depth), label));
            }
        }
        ui.label(format!("Блок {} • уровень {}", self.sel.index + 1, b.depth));
        if !b.images.is_empty() {
            for name in &b.images {
                ui.separator();
                ui.label(name);
                if let Some(Some(t)) = self.extra.cache.get(name) {
                    ui.label(format!("Миниатюра {} × {}", t.size()[0], t.size()[1]));
                }
                if let Some((w, h, mime, bytes)) = self.extra.image_info.get(name) {
                    ui.label(format!("{mime} · {} КБ", bytes / 1024));
                    ui.label(format!("Оригинал {w} × {h}"));
                } else {
                    ui.weak("Нет данных или загрузка отключена");
                }
            }
        }
        if let Some(t) = &b.table {
            ui.label(format!("Таблица • строк: {}", t.rows.len()));
            if let Some((y, x)) = self.sel.cell {
                let Some(c) = t.rows.get(y).and_then(|row| row.cells.get(x)) else {
                    return;
                };
                let (_, ay, ax) = self
                    .anchor
                    .filter(|a| a.0 == self.sel.index)
                    .unwrap_or((0, y, x));
                ui.label(format!(
                    "Выделение {} × {}",
                    ay.abs_diff(y) + 1,
                    ax.abs_diff(x) + 1
                ));
                ui.label(format!(
                    "Ячейка {} : {}   •   {} × {}",
                    y + 1,
                    x + 1,
                    c.span("rowspan"),
                    c.span("colspan")
                ));
                let mut cmd = None;
                for line in [
                    ["Слева", "По центру", "Справа"],
                    ["Сверху", "Посередине", "Снизу"],
                    ["Шапка", "Объединить", "Разделить"],
                ] {
                    ui.horizontal_wrapped(|ui| {
                        for action in line {
                            if ui.small_button(action).clicked() {
                                cmd = Some(action);
                            }
                        }
                    });
                }
                if let Some(action) = cmd {
                    self.message = self.structural(action).err().unwrap_or_default();
                }
            }
        }
        if self
            .blocks
            .get(self.sel.index)
            .is_some_and(|b| b.kind == "Интервал")
            && ui.button("Удалить пустую строку").clicked()
        {
            self.message = self
                .structural("Удалить интервал")
                .err()
                .unwrap_or_default();
            return;
        }
        let sel = self.sel.range.clone();
        if let Some(r) = self.selected() {
            ui.separator();
            ui.label(format!("Символов: {}", r.text.chars().count()));
            ui.label(format!(
                "Выделено: {}",
                r.text.get(sel.clone()).unwrap_or_default().chars().count()
            ));
            if let Some(url) = r.href(sel) {
                ui.strong("Адрес ссылки");
                ui.label(url);
            }
            ui.monospace(&r.open);
            if ui.button("Ссылка…   Ctrl+K").clicked() {
                self.start_link();
            }
        }
    }
}

#[test]
fn links_and_alignment() {
    for tag in ["section", "table", "image"] {
        let xml = include_str!("../Макет-0.4.fb2")
            .replace(" id=\"river\"", "")
            .replace("#river", "https://example.org");
        let mut ed = Editor {
            blocks: parse(&xml).unwrap(),
            targets: targets(&xml),
            xml,
            ..Default::default()
        };
        let target = ed
            .targets
            .iter()
            .position(|v| v.id.starts_with(&format!("fb-{tag}-")))
            .unwrap();
        ed.target = Some(target);
        ed.sel.range = 0..2;
        let id = ed.targets[target].id.clone();
        ed.linked(&format!("#{id}")).unwrap();
        assert!(ed.xml.contains(&format!("id=\"{id}\"")));
        check::validate(&ed.xml).unwrap();
        let i = ed.blocks.iter().position(|b| b.table.is_some()).unwrap();
        ed.sel.index = i;
        ed.sel.cell = Some((2, 2));
        ed.anchor = Some((i, 1, 1));
        ed.structural("По центру").unwrap();
        assert_eq!(ed.xml.matches("align=\"center\"").count(), 4);
        ed.structural("Снизу").unwrap();
        assert_eq!(ed.xml.matches("valign=\"bottom\"").count(), 4);
        ed.sel.index = ed.blocks.iter().position(|b| b.kind == "Интервал").unwrap();
        ed.sel.cell = None;
        ed.structural("Удалить интервал").unwrap();
        assert!(!ed.xml.contains("<empty-line"));
    }
}

impl Editor {
    pub fn create_note(&mut self, text: &str) -> Result<(), String> {
        if self.span_bounds().is_some() || text.trim().is_empty() {
            return Err("Введите примечание и выберите место ссылки в одном абзаце".into());
        }
        sync(&mut self.xml, &mut self.blocks);
        let mut xml = self.xml.clone();
        let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
        let root = doc.root_element();
        let bodies: Vec<_> = root
            .children()
            .filter(|n| {
                n.has_tag_name("body") && n.tag_name().namespace() == root.tag_name().namespace()
            })
            .collect();
        let notes = bodies.iter().find(|n| n.attribute("name") == Some("notes"));
        let ids: std::collections::HashSet<_> = doc
            .descendants()
            .filter_map(|n| n.attribute("id"))
            .collect();
        let mut number = 1 + notes.map_or(0, |n| {
            n.children().filter(|c| c.has_tag_name("section")).count()
        });
        while ids.contains(format!("note{number}").as_str()) {
            number += 1;
        }
        let id = format!("note{number}");
        let ns = match root.tag_name().namespace() {
            Some("http://www.gribuser.ru/xml/fictionbook/2.0") => {
                r#" xmlns="http://www.gribuser.ru/xml/fictionbook/2.0""#
            }
            None => r#" xmlns="""#,
            _ => return Err("Неизвестное пространство имён FB2".into()),
        };
        let mut section = format!(r#"<section{ns} id="{id}"><title><p>{number}</p></title>"#);
        for line in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
            if line.is_empty() {
                section.push_str("<empty-line/>");
            } else {
                section.push_str(&format!(
                    "<p>{}</p>",
                    line.replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;")
                ));
            }
        }
        section.push_str("</section>");
        let (at, insert) = if let Some(body) = notes {
            let at = xml[body.range()]
                .rfind("</")
                .ok_or("Нет закрывающего тега тела примечаний")?;
            (body.range().start + at, section)
        } else {
            (
                bodies.last().ok_or("Нет тела книги")?.range().end,
                format!(r#"<body{ns} name="notes">{section}</body>"#),
            )
        };
        let mut sel = self.sel.clone();
        let mut b = self.blocks.get(sel.index).cloned().ok_or("Нет абзаца")?;
        if b.range.end > at {
            return Err("Выберите абзац перед концом тела примечаний".into());
        }
        let r = if let Some((y, x)) = sel.cell {
            let t = b.table.as_mut().ok_or("Нет таблицы")?;
            t.changed = true;
            t.rows
                .get_mut(y)
                .and_then(|row| row.cells.get_mut(x))
                .ok_or("Нет ячейки")?
        } else {
            if b.table.is_some() || !b.images.is_empty() && b.rich.text.is_empty() {
                return Err("Выберите текстовый абзац".into());
            }
            &mut b.rich
        };
        if (sel.range.is_empty() && r.href(sel.range.clone()).is_some())
            || r.text.get(sel.range.clone()).is_none()
            || r.marks.iter().any(|m| {
                m.tag == "a" && m.span.start < sel.range.end && m.span.end > sel.range.start
            })
        {
            return Err("Выберите текст вне существующей ссылки".into());
        }
        if sel.range.is_empty() {
            let label = format!("[{number}]");
            r.insert_text(&label, r.text[..sel.range.start].chars().count());
            sel.range.end += label.len();
        }
        r.link(sel.range.clone(), &format!("#{id}"))?;
        r.note();
        // Insert after the source without invalidating the source block's offsets.
        let source = b.range.clone();
        let replacement = if let Some(t) = &b.table {
            t.xml()
        } else {
            b.refresh_line();
            b.rich.xml()
        };
        xml.insert_str(at, &insert);
        xml.replace_range(source, &replacement);
        self.commit(xml)?;
        self.sel = sel;
        self.go = true;
        Ok(())
    }
}

#[test]
fn create_notes_and_undo() {
    let mut e = Editor::default();
    e.new_book();
    let original = e.xml.replace("<p></p>", r#"<p id="note1">Текст</p>"#);
    e.commit(original.clone()).unwrap();
    e.sel.index = 1;
    e.sel.range = 10..10;
    e.create_note("A & B\n\n<пример>").unwrap();
    assert!(e.xml.contains("[2]</a>"));
    assert!(e
        .xml
        .contains("<p>A &amp; B</p><empty-line/><p>&lt;пример&gt;</p>"));
    e.start_link();
    assert!(e.note);
    e.sel.range = 10..10;
    assert!(e.create_note("Рядом со ссылкой").is_err());
    e.sel.range = 0..4;
    e.create_note("Ещё").unwrap();
    assert_eq!(e.xml.matches("name=\"notes\"").count(), 1);
    assert!(e.xml.contains("#note3"));
    check::validate(&e.xml).unwrap();
    e.rollback(false);
    e.rollback(false);
    assert_eq!(e.xml, original);
}
