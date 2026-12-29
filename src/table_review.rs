// Адаптация четырёх этапов Интерактивная_обработка_таблиц.js.
use super::*;
use roxmltree::{Document, Node};
use std::ops::Range;

const STAGES: [&str; 4] = ["Объединение", "Названия", "Примечания", "Шапки и ячейки"];

#[derive(Default)]
pub struct Review {
    version: usize,
    index: usize,
    pub(super) stage: usize,
    row: usize,
    cell: Option<usize>,
    preview: Option<(String, String, String)>,
    note: String,
}

#[derive(Clone, Copy)]
enum Action {
    Merge(bool),
    Caption,
    Note,
    Header(bool),
}

fn caption(text: &str) -> Option<String> {
    let re = regex::Regex::new(
        r"(?i)^\s*(таблица|табл\.?)\s*(№\s*)?(\d+(?:[.-]\d+)*)(?:[\s.]*[-‐-—−][\s.]*|[\s.]*)",
    )
    .unwrap();
    let m = re.captures(text)?;
    let mut prefix = m[1].to_owned();
    if prefix.to_lowercase() == "табл" {
        prefix.push('.');
    }
    let mut title = format!(
        "{prefix} {}{}.",
        if m.get(2).is_some() { "№ " } else { "" },
        &m[3]
    );
    let rest = text[m.get(0)?.end()..].trim();
    if !rest.is_empty() {
        title.push(' ');
        let word: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
        if word.chars().count() > 1 && word.chars().all(char::is_lowercase) {
            let first = rest.chars().next()?;
            title.extend(first.to_uppercase());
            title.push_str(&rest[first.len_utf8()..]);
        } else {
            title.push_str(rest);
        }
        if !title.ends_with('.') {
            title.push('.');
        }
    }
    Some(title)
}

fn grid(t: &Table) -> Result<usize, String> {
    let mut spans = Vec::new();
    let mut width = 0;
    for (i, row) in t.rows.iter().enumerate() {
        let mut x = 0;
        for c in &row.cells {
            while spans.get(x).is_some_and(|&n| n > i) {
                x += 1;
            }
            let end = x + c.span("colspan");
            let bottom = i + c.span("rowspan");
            if bottom > t.rows.len() || end > 4096 {
                return Err("Проверьте размеры ячеек".into());
            }
            spans.resize(end.max(spans.len()), 0);
            for occupied in &mut spans[x..end] {
                if *occupied > i {
                    return Err("Пересечение ячеек".into());
                }
                *occupied = bottom;
            }
            x = end;
        }
        if i == 0 {
            width = spans.len();
        }
        if width == 0 || width != spans.len() || spans.iter().any(|&v| v <= i) {
            return Err("Неодинаковое число столбцов".into());
        }
    }
    Ok(width)
}

fn inner(n: Node) -> Result<Range<usize>, String> {
    Ok(
        n.first_child().ok_or("Нет содержимого")?.range().start
            ..n.last_child().unwrap().range().end,
    )
}

fn plain_title(r: &Rich) -> Result<String, String> {
    if r.marks
        .iter()
        .any(|m| !matches!(m.tag.as_str(), "strong" | "emphasis") || m.open.contains('='))
    {
        return Err(
            "Сложная разметка названия. Оставьте её без изменений или исправьте вручную.".into(),
        );
    }
    let text = caption(&r.text).ok_or("Название вида «Таблица 1» не найдено")?;
    Ok(text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}

impl Review {
    fn plan(&self, e: &Editor, i: usize, action: Action) -> Result<(String, String), String> {
        let xml = &e.xml;
        let b = e.blocks.get(i).ok_or("Нет таблицы")?;
        let t = b.table.as_ref().ok_or("Нет таблицы")?;
        let doc = Document::parse(xml).map_err(|e| e.to_string())?;
        let node = doc
            .descendants()
            .find(|n| n.has_tag_name("table") && n.range() == b.range)
            .ok_or("Таблица изменилась")?;
        let rows: Vec<_> = node.children().filter(|n| n.has_tag_name("tr")).collect();
        let mut result = xml.clone();
        let summary = match action {
            Action::Merge(drop_header) => {
                let next = e.blocks[i + 1..]
                    .iter()
                    .find(|b| b.kind != "Интервал")
                    .ok_or("Нет следующей таблицы")?;
                let other = next
                    .table
                    .as_ref()
                    .ok_or("Далее идёт текст. Объединение отменено")?;
                let second = doc
                    .descendants()
                    .find(|n| n.has_tag_name("table") && n.range() == next.range)
                    .ok_or("Не найдена вторая таблица")?;
                if node.parent() != second.parent()
                    || second.attributes().len() != 0
                    || t.open != other.open
                    || grid(t)? != grid(other)?
                {
                    return Err("Разные секции, атрибуты таблиц или несовместимая сетка".into());
                }
                let gap = &xml[b.range.end..next.range.start];
                if !gap.replace("<empty-line/>", "").trim().is_empty() {
                    return Err("В промежутке есть данные. Объединение отменено".into());
                }
                let mut start = inner(second)?.start;
                if drop_header {
                    let head = second.first_element_child().ok_or("Нет второй шапки")?;
                    let first = node.first_element_child().ok_or("Нет первой шапки")?;
                    if other.rows.len() < 2
                        || xml[first.range()] != xml[head.range()]
                        || head.descendants().any(|n| {
                            n.attribute("id").is_some()
                                || n.has_tag_name("a")
                                || n.has_tag_name("image")
                        })
                        || other.rows[0]
                            .cells
                            .iter()
                            .any(|c| c.span("rowspan") != 1 || !c.close.ends_with("th>"))
                    {
                        return Err("Нет точного повтора простой шапки TH".into());
                    }
                    start = head.range().end;
                }
                result.replace_range(inner(node)?.end..start, "\n");
                format!("Объединить две таблицы. Строк после объединения: {}. Удалить повтор шапки: {}.",
                    rows.len()+other.rows.len()-usize::from(drop_header), if drop_header {"да"}else{"нет"})
            }
            Action::Note | Action::Caption => {
                let is_title = matches!(action, Action::Caption);
                let row = if is_title {
                    0
                } else {
                    rows.len().saturating_sub(1)
                };
                let tr = *rows.get(row).ok_or("Нет строк")?;
                let cells = &t.rows[row].cells;
                let width = grid(t)?;
                let full = rows.len() > 1
                    && cells.len() == 1
                    && cells[0].span("rowspan") == 1
                    && cells[0].span("colspan") == width;
                if is_title && !(full && caption(&cells[0].text).is_some()) {
                    let prev = e.blocks[..i]
                        .iter()
                        .rev()
                        .find(|b| b.kind != "Интервал")
                        .ok_or("Нет названия")?;
                    let p = doc
                        .descendants()
                        .find(|n| {
                            n.range() == prev.range
                                && n.has_tag_name("p")
                                && n.parent() == node.parent()
                        })
                        .ok_or("Нет абзаца с названием перед таблицей")?;
                    let title = plain_title(&prev.rich)?;
                    result.replace_range(inner(p)?, &title);
                    format!("Исправить название: {title}")
                } else {
                    if !full || (!is_title && (width == 1 || caption(&cells[0].text).is_some())) {
                        return Err("Нужна одна ячейка на всю ширину таблицы".into());
                    }
                    let td = tr.first_element_child().ok_or("Нет ячейки")?;
                    if tr.attributes().len() != 0
                        || td.attributes().any(|a| {
                            !matches!(a.name(), "colspan" | "rowspan" | "align" | "valign")
                        })
                        || tr.children().any(|n| {
                            n != td && (!n.is_text() || !n.text().unwrap_or("").trim().is_empty())
                        })
                    {
                        return Err("В строке есть ID или дополнительные данные".into());
                    }
                    let content = if is_title {
                        plain_title(&cells[0])?
                    } else {
                        xml[inner(td)?].to_owned()
                    };
                    let prefix = t
                        .open
                        .trim_start_matches('<')
                        .split([' ', '>', '\n', '\t', '\r'])
                        .next()
                        .unwrap()
                        .strip_suffix("table")
                        .unwrap_or("");
                    let p = format!("<{prefix}p>{content}</{prefix}p>");
                    if is_title {
                        result.replace_range(tr.range(), "");
                        result.insert_str(b.range.start, &format!("{p}\n"));
                    } else {
                        result.insert_str(b.range.end, &format!("\n{p}"));
                        result.replace_range(tr.range(), "");
                    }
                    format!(
                        "{}: {content}",
                        if is_title {
                            "Вынести перед таблицей"
                        } else {
                            "Вынести за таблицу"
                        }
                    )
                }
            }
            Action::Header(th) => {
                let tr = *rows.get(self.row).ok_or("Выберите строку")?;
                let data = &t.rows[self.row].cells;
                let cells: Vec<_> = tr.children().filter(Node::is_element).collect();
                let mut count = 0;
                let wanted = if th { "th" } else { "td" };
                let width = grid(t)?;
                for (j, c) in cells.iter().enumerate().rev() {
                    if self.cell.is_some_and(|index| index != j) || c.has_tag_name(wanted) {
                        continue;
                    }
                    if !matches!(c.tag_name().name(), "th" | "td") {
                        return Err("Неизвестный тип ячейки".into());
                    }
                    let span = data[j].span("colspan");
                    if th && span != 1 && span != width {
                        continue;
                    }
                    // Меняем только имена тегов. Атрибуты и вложенная разметка остаются побайтно.
                    let raw = &xml[c.range()];
                    let name = raw[1..]
                        .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
                        .next()
                        .unwrap();
                    let at = c.range().start + 1 + name.len() - 2;
                    if let Some(close) = raw.rfind("</") {
                        let end = c.range().start + close + 2 + name.len();
                        result.replace_range(end - 2..end, wanted);
                    }
                    result.replace_range(at..at + 2, wanted);
                    count += 1;
                }
                format!(
                    "Строка {}. Изменить ячеек на {}: {count}",
                    self.row + 1,
                    wanted.to_uppercase()
                )
            }
        };
        if result == *xml {
            return Err("Изменения не нужны".into());
        }
        parse(&result)?;
        Ok((result, summary))
    }
}

impl Editor {
    pub fn start_tables(&mut self) {
        sync(&mut self.xml, &mut self.blocks);
        let Some(i) = self.blocks.iter().position(|b| b.table.is_some()) else {
            self.message = "Таблицы не найдены".into();
            return;
        };
        self.tables = Some(Review {
            version: self.version,
            ..Default::default()
        });
        self.sel = book::Selection {
            index: i,
            cell: Some((0, 0)),
            ..Default::default()
        };
        self.go = true;
    }

    pub fn review_tables(&mut self, ctx: &Context) {
        let Some(mut review) = self.tables.take() else {
            return;
        };
        if self.version != review.version || self.code || self.description {
            self.message = "Структура изменилась. Откройте обработку таблиц заново.".into();
            return;
        }
        let indices: Vec<_> = self
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.table.as_ref().map(|_| i))
            .collect();
        if indices.is_empty() {
            return;
        }
        review.index = review.index.min(indices.len() - 1);
        let i = indices[review.index];
        let table = self.blocks[i].table.as_ref().unwrap();
        let mut open = true;
        let mut action = None;
        let mut apply = false;
        let mut navigate = false;
        Window::new("Интерактивная обработка таблиц")
            .open(&mut open)
            .default_width(430.)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(review.index > 0, Button::new("← Назад"))
                        .clicked()
                    {
                        review.index -= 1;
                        navigate = true;
                    }
                    ui.strong(format!("Таблица {} из {}", review.index + 1, indices.len()));
                    if ui.button("Пропустить →").clicked() {
                        review.index += 1;
                        if review.index == indices.len() {
                            review.index = 0;
                            review.stage = (review.stage + 1) % 4;
                        }
                        navigate = true;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for (j, name) in STAGES.iter().enumerate() {
                        if ui.selectable_value(&mut review.stage, j, *name).changed() {
                            navigate = true;
                        }
                    }
                });
                if navigate {
                    review.row = 0;
                    review.cell = None;
                    return;
                }
                if let Some((_, _, summary)) = &review.preview {
                    ui.strong("Предпросмотр");
                    ui.label(summary);
                    ui.horizontal(|ui| {
                        apply = ui.button("Применить").clicked();
                        if ui.button("Отменить").clicked() {
                            review.preview = None;
                        }
                    });
                    return;
                }
                ui.separator();
                if table.rows.is_empty() {
                    ui.label("Нет строк");
                    return;
                }
                review.row = review.row.min(table.rows.len() - 1);
                let row = &table.rows[review.row];
                if review.stage == 3 {
                    ui.horizontal(|ui| {
                        if ui.add_enabled(review.row > 0, Button::new("↑")).clicked() {
                            review.row -= 1;
                            review.cell = None;
                            navigate = true;
                        }
                        ui.label(format!("Строка {} из {}", review.row + 1, table.rows.len()));
                        if ui
                            .add_enabled(review.row + 1 < table.rows.len(), Button::new("↓"))
                            .clicked()
                        {
                            review.row += 1;
                            review.cell = None;
                            navigate = true;
                        }
                    });
                    if navigate {
                        return;
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_value(&mut review.cell, None, "Вся строка")
                            .changed()
                        {
                            navigate = true;
                        }
                        for (j, c) in row.cells.iter().enumerate() {
                            let tag = if c.close.ends_with("th>") { "TH" } else { "TD" };
                            if ui
                                .selectable_value(
                                    &mut review.cell,
                                    Some(j),
                                    format!("{} · {tag}", j + 1),
                                )
                                .changed()
                            {
                                navigate = true;
                            }
                        }
                    });
                }
                let shown = match review.stage {
                    2 => table.rows.last().unwrap(),
                    3 => row,
                    _ => &table.rows[0],
                };
                ui.label(
                    shown
                        .cells
                        .iter()
                        .map(|c| c.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" | "),
                );
                let mut choice = |label: &str, op| {
                    if ui.button(label).clicked() {
                        action = Some(op);
                    }
                };
                match review.stage {
                    0 => {
                        choice(
                            "Объединить со следующей, сохранить строки",
                            Action::Merge(false),
                        );
                        choice("Объединить без точного повтора шапки", Action::Merge(true));
                    }
                    1 => choice("Вынести или исправить название", Action::Caption),
                    2 => choice("Вынести примечание за таблицу", Action::Note),
                    _ => {
                        choice("Сделать TH", Action::Header(true));
                        choice("Сделать TD", Action::Header(false));
                    }
                }
                ui.label(&review.note);
            });
        if !open {
            return;
        }
        if navigate {
            review.preview = None;
            review.note.clear();
        }
        if let Some(op) = action {
            sync(&mut self.xml, &mut self.blocks);
            match review.plan(self, i, op) {
                Ok((after, summary)) => review.preview = Some((self.xml.clone(), after, summary)),
                Err(err) => review.note = err,
            }
        }
        if apply {
            if let Some((before, after, _)) = review.preview.take() {
                sync(&mut self.xml, &mut self.blocks);
                if self.xml != before {
                    review.note = "Книга изменилась. Повторите предпросмотр.".into();
                } else if let Err(err) = self.commit(after) {
                    review.note = err;
                } else {
                    review.version = self.version;
                    review.note = "Изменения применены. Ctrl+Z — отменить.".into();
                    review.cell = None;
                    let j = self
                        .blocks
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| b.table.is_some())
                        .nth(review.index)
                        .map(|(i, _)| i)
                        .unwrap_or(i);
                    self.sel = book::Selection {
                        index: j,
                        cell: Some((0, 0)),
                        ..Default::default()
                    };
                    self.go = true;
                }
            }
        } else if navigate {
            self.sel = book::Selection {
                index: indices[review.index],
                cell: Some((review.row, review.cell.unwrap_or(0))),
                ..Default::default()
            };
            self.go = true;
        }
        self.tables = Some(review);
    }
}

#[test]
fn four_stages_keep_table_markup() {
    let mut e = Editor::default();
    e.new_book();
    let xml=e.xml.replace("<p></p>",r#"<table><tr><td colspan="2"><strong>Таблица 1 — данные</strong></td></tr><tr><td>А</td><td>Б</td></tr></table><empty-line/><table><tr><td id="a"><emphasis>В</emphasis></td><td>Г</td></tr><tr><td colspan="2">Примечание</td></tr></table>"#);
    e.commit(xml.clone()).unwrap();
    let mut rev = Review::default();
    for op in [
        Action::Merge(false),
        Action::Caption,
        Action::Note,
        Action::Header(true),
    ] {
        let i = e.blocks.iter().position(|b| b.table.is_some()).unwrap();
        rev.row = 1;
        rev.cell = Some(0);
        let (after, _) = rev.plan(&e, i, op).unwrap();
        check::validate(&after).unwrap();
        e.commit(after).unwrap();
    }
    assert!(e.xml.contains("<p>Таблица 1. Данные.</p>"));
    assert!(e.xml.contains("<p>Примечание</p>"));
    assert!(e.xml.contains(r#"<th id="a"><emphasis>В</emphasis></th>"#));
    for _ in 0..4 {
        e.rollback(false);
    }
    assert_eq!(e.xml, xml);
}
