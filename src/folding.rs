use super::*;
use std::collections::BTreeSet;
use std::ops::Range;

// Add spacing between structural tags only, never inside mixed cell content.
pub fn format_tables(xml: &str) -> Option<String> {
    let d = roxmltree::Document::parse(xml).ok()?;
    let mut gaps = std::collections::BTreeMap::new();
    for n in d.descendants().filter(|n| {
        n.is_element()
            && matches!(
                n.tag_name().name(),
                "body"
                    | "section"
                    | "description"
                    | "poem"
                    | "stanza"
                    | "cite"
                    | "epigraph"
                    | "annotation"
            )
    }) {
        let depth = n.ancestors().filter(|a| a.is_element()).count().min(24);
        for child in n.children().filter(|c| c.is_element()) {
            if child.prev_sibling().is_none_or(|a| a.is_element()) {
                gaps.insert(child.range().start, format!("\n{}", "  ".repeat(depth - 1)));
            }
        }
        if let Some(last) = n.last_child().filter(|c| c.is_element()) {
            gaps.insert(
                last.range().end,
                format!("\n{}", "  ".repeat(depth.saturating_sub(2))),
            );
        }
    }
    for t in d
        .descendants()
        .filter(|n| n.has_tag_name("table") && n.has_children())
    {
        let base = xml[..t.range().start]
            .rsplit('\n')
            .next()
            .unwrap_or("")
            .chars()
            .take_while(|c| c.is_whitespace())
            .take(64)
            .count();
        let pad = |depth: usize| format!("\n{}", " ".repeat(base + depth));
        if t.prev_sibling_element()
            .is_some_and(|p| p.range().end == t.range().start)
        {
            gaps.insert(t.range().start, pad(0));
        }
        if t.next_sibling_element()
            .is_some_and(|p| p.range().start == t.range().end)
        {
            gaps.insert(t.range().end, pad(0));
        }
        for node in std::iter::once(t).chain(t.children().filter(|n| n.has_tag_name("tr"))) {
            let depth = if node == t { 0 } else { 2 };
            for el in node.children().filter(|n| n.is_element()) {
                if !el
                    .prev_sibling()
                    .is_some_and(|a| a.is_text() && a.text().unwrap_or("").contains('\n'))
                {
                    gaps.insert(el.range().start, pad(depth + 2));
                }
            }
            if let Some(last) = node.last_child().filter(|n| n.is_element()) {
                gaps.insert(last.range().end, pad(depth));
            }
        }
    }
    if gaps.is_empty() {
        return None;
    }
    let mut s = String::with_capacity(xml.len());
    let mut last = 0;
    for (at, pad) in gaps {
        s.push_str(&xml[last..at]);
        s.push_str(&pad);
        last = at;
    }
    s.push_str(&xml[last..]);
    Some(s)
}
#[derive(Default)]
pub struct Folds {
    cache: Option<u64>,
    nodes: Vec<Item>,
    closed: BTreeSet<usize>,
    pub view: String,
    hidden: Vec<Hidden>,
    pub generation: usize,
}
struct Item {
    tag: String,
    at: usize,
    inside: Range<usize>,
    position: Option<usize>,
}
struct Hidden {
    real: Range<usize>,
    visible: Range<usize>,
    token: String,
}
impl Folds {
    pub fn active(&self) -> bool {
        !self.hidden.is_empty()
    }
    pub fn prepare(&mut self, xml: &str) {
        let key = fingerprint(xml);
        if self.cache == Some(key) {
            return;
        }
        self.cache = Some(key);
        self.nodes.clear();
        if let Ok(doc) = roxmltree::Document::parse(xml) {
            for n in doc
                .descendants()
                .filter(|n| n.is_element() && n.has_children())
            {
                let tag = n.tag_name().name();
                if matches!(
                    tag,
                    "description"
                        | "title-info"
                        | "document-info"
                        | "body"
                        | "section"
                        | "table"
                        | "tr"
                        | "title"
                        | "annotation"
                        | "epigraph"
                        | "poem"
                        | "stanza"
                        | "cite"
                        | "binary"
                ) {
                    self.nodes.push(Item {
                        tag: tag.into(),
                        at: n.range().start,
                        inside: n.first_child().unwrap().range().start
                            ..n.last_child().unwrap().range().end,
                        position: None,
                    });
                }
            }
        }
        self.closed
            .retain(|i| self.nodes.binary_search_by_key(i, |n| n.at).is_ok());
        self.rebuild(xml);
    }
    fn rebuild(&mut self, xml: &str) {
        self.view.clear();
        self.hidden.clear();
        let mut prev = 0;
        let mut pos = 0;
        let mut prefix = "⟪… ".to_owned();
        while xml.contains(&prefix) {
            prefix.push('…');
        }
        for n in &mut self.nodes {
            if n.at < prev {
                n.position = None;
                continue;
            }
            pos += xml[prev..n.at].chars().count();
            n.position = Some(pos);
            if !self.closed.is_empty() {
                self.view.push_str(&xml[prev..n.at]);
            }
            prev = n.at;
            if self.closed.contains(&n.at) {
                let head = &xml[n.at..n.inside.start];
                self.view.push_str(head);
                let token = format!("{}{} · {}⟫", prefix, n.tag, self.hidden.len() + 1);
                let start = self.view.len();
                self.view.push_str(&token);
                pos += head.chars().count() + token.chars().count();
                self.hidden.push(Hidden {
                    real: n.inside.clone(),
                    visible: start..self.view.len(),
                    token,
                });
                prev = n.inside.end;
            }
        }
        if self.active() {
            self.view.push_str(&xml[prev..]);
        }
    }
    pub fn expand(&mut self, xml: &str) {
        if !self.closed.is_empty() {
            self.closed.clear();
            self.generation += 1;
            self.rebuild(xml);
        }
    }
    pub fn to_real(&self, at: usize) -> usize {
        let mut src = 0;
        let mut dst = 0;
        for h in &self.hidden {
            if at <= h.visible.start {
                break;
            }
            if at < h.visible.end {
                return h.real.start;
            }
            src = h.real.end;
            dst = h.visible.end;
        }
        src + at - dst
    }
    fn restore(&self, xml: &str, edited: &str) -> Option<(String, Vec<usize>)> {
        let mut result = String::new();
        let mut last = 0;
        let mut starts = Vec::new();
        if let Some(first) = self.hidden.first() {
            let prefix = first.token.split_whitespace().next()?;
            if edited.matches(prefix).count() != self.hidden.len() {
                return None;
            }
        }
        for h in &self.hidden {
            let at = last + edited[last..].find(&h.token)?;

            result.push_str(&edited[last..at]);
            starts.push(result.len());
            result.push_str(&xml[h.real.clone()]);
            last = at + h.token.len();
        }
        result.push_str(&edited[last..]);
        Some((result, starts))
    }
    pub fn toolbar(&mut self, ui: &mut Ui, xml: &str) {
        self.prepare(xml);
        ui.horizontal_wrapped(|ui| {
            ui.label("Код");
            let mut changed = false;
            for (title, tag) in [
                ("Свернуть секции", "section"),
                ("Таблицы", "table"),
                ("Вложения", "binary"),
            ] {
                if ui.button(title).clicked() {
                    self.closed
                        .extend(self.nodes.iter().filter(|n| n.tag == tag).map(|n| n.at));
                    changed = true;
                }
            }
            if ui.button("Развернуть всё").clicked() {
                self.closed.clear();
                changed = true;
            }
            if changed {
                self.generation += 1;
                self.rebuild(xml);
            }
            if self.active() {
                ui.weak("Скрытые блоки сохраняются полностью");
            }
        });
    }
    pub fn gutter(&mut self, ui: &Ui, out: &text_edit::TextEditOutput, xml: &str) {
        let mut toggle = None;
        let mut prev = None;
        let top = out
            .galley
            .cursor_from_pos(pos2(out.galley_pos.x, ui.clip_rect().top() - 20.) - out.galley_pos)
            .ccursor
            .index;

        for n in &self.nodes {
            let Some(at) = n.position else { continue };
            if at < top {
                continue;
            }
            let c = out
                .galley
                .from_ccursor(eframe::egui::text::CCursor::new(at));
            let point = out
                .galley
                .pos_from_cursor(&c)
                .translate(out.galley_pos.to_vec2())
                .left_center();
            if point.y > ui.clip_rect().bottom() {
                break;
            }
            if point.y < ui.clip_rect().top() {
                continue;
            }
            let row = c.rcursor.row;
            if prev == Some(row) {
                continue;
            }
            prev = Some(row);
            let rect =
                Rect::from_center_size(pos2(out.galley_pos.x - 10., point.y), vec2(16., 16.));
            let closed = self.closed.contains(&n.at);
            ui.painter().rect_stroke(
                rect.shrink(2.),
                1.,
                Stroke::new(1_f32, ui.visuals().hyperlink_color),
                StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                if closed { "+" } else { "−" },
                FontId::proportional(13.),
                ui.visuals().hyperlink_color,
            );
            if ui
                .interact(rect, Id::new(("fold", n.at)), Sense::click())
                .on_hover_text(format!(
                    "{} <{}>",
                    if closed {
                        "Раскрыть"
                    } else {
                        "Свернуть"
                    },
                    n.tag
                ))
                .clicked()
            {
                toggle = Some(n.at);
            }
        }
        if let Some(at) = toggle {
            if !self.closed.remove(&at) {
                self.closed.insert(at);
            }
            self.generation += 1;
            self.rebuild(xml);
            ui.ctx().request_repaint();
        }
    }
}
impl Editor {
    pub fn folded_edit(&mut self, edited: String, sel: Range<usize>) {
        let Some((xml, starts)) = self.folds.restore(&self.xml, &edited) else {
            self.message = "Раскройте блок перед изменением его содержимого".into();
            self.folds.generation += 1;
            return;
        };
        let mut offset = 0;
        let mut new_cursor = sel.start;
        for (start, h) in starts.iter().zip(&self.folds.hidden) {
            let view_start = start.saturating_sub_signed(offset);
            if sel.start >= view_start + h.token.len() {
                new_cursor = new_cursor
                    .saturating_add_signed(h.real.len() as isize - h.token.len() as isize);
            }
            offset += h.real.len() as isize - h.token.len() as isize;
        }
        self.xml = xml;
        self.source = new_cursor..new_cursor;
        self.folds.closed.clear();
        self.folds.prepare(&self.xml);
        for node in &self.folds.nodes {
            if starts.binary_search(&node.inside.start).is_ok() {
                self.folds.closed.insert(node.at);
            }
        }
        self.folds.rebuild(&self.xml);
        if !self.folds.active() {
            self.go = true;
        }
        self.dirty = true;
        self.reparse = true;
        self.prev_xml = None;
        self.find.reset();
        self.report.clear();
    }
}

#[test]
fn folding_roundtrip() {
    let xml = r#"<body><section><title><p>Заголовок</p></title><table id="test"><tr><td>А <emphasis>я</emphasis> Б</td><td>Ж</td></tr></table><p>После</p></section></body>"#;
    let xml = format_tables(xml).unwrap();
    assert!(xml.contains("\n    <td>А <emphasis>я</emphasis> Б</td>\n    <td>Ж</td>"));
    assert_eq!(format_tables(&xml), None);
    let mut f = Folds::default();
    f.prepare(&xml);
    for tag in ["table", "section"] {
        let n = f.nodes.iter().find(|n| n.tag == tag).unwrap();
        f.closed.insert(n.at);
    }
    f.rebuild(&xml);
    assert!(!f.view.contains("Заголовок"));
    assert_eq!(f.restore(&xml, &f.view).unwrap().0, xml);
    f.closed.remove(&xml.find("<section>").unwrap());
    f.rebuild(&xml);
    assert!(f.view.contains("Заголовок"));
    assert!(!f.view.contains("<td>"));
    assert_eq!(
        f.to_real(f.view.find("После").unwrap()),
        xml.find("После").unwrap()
    );
    assert!(f.restore(&xml, &f.view.replace("…", "")).is_none());
    let edit = f.view.replace("После", "Новое");
    assert_eq!(
        f.restore(&xml, &edit).unwrap().0,
        xml.replace("После", "Новое")
    );
}
#[test]
fn edited_table_saved_while_closed() {
    let mut e = Editor::default();
    e.xml = include_str!("../Макет-0.5.fb2").into();
    e.blocks = parse(&e.xml).unwrap();
    let t = e.blocks.iter_mut().find_map(|b| b.table.as_mut()).unwrap();
    t.rows[1].cells[0].insert_text("Зима ", 0);
    t.changed = true;
    e.dirty = true;
    e.switch().unwrap();
    assert!(e.xml.contains("\n    <td>Зима "));
    e.folds.prepare(&e.xml);
    e.folds.closed.insert(e.xml.find("<table>").unwrap());
    e.folds.rebuild(&e.xml);
    assert!(!e.folds.view.contains("Зима "));
    let dir = std::env::temp_dir().join(format!("fold-{}.fb2", std::process::id()));
    write_book(&dir, &e.xml, true).unwrap();
    e.prefs.restore = false;
    e.path = Some(dir.clone());
    e.stamp = fingerprint(&e.xml);
    e.save().unwrap();
    let xml = std::fs::read_to_string(&dir).unwrap();
    std::fs::remove_file(dir).unwrap();
    assert!(xml.contains("Зима "));
    assert!(!xml.contains("⟪"));
    check::validate(&xml).unwrap();
}

#[test]
fn fold_with_mouse() {
    let mut e = Editor::default();
    e.xml = include_str!("../Макет-0.5.fb2").into();
    e.blocks = parse(&e.xml).unwrap();
    e.switch().unwrap();
    e.go = false;
    let ctx = Context::default();
    book::fonts(&ctx);
    let table = e.xml.find("<table>").unwrap();
    let id = Id::new(("fold", table));
    let raw = |events| RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 3000.))),
        events,
        ..Default::default()
    };
    let frame = |e: &mut Editor, events| {
        let _ = ctx.run(raw(events), |ctx| {
            CentralPanel::default().show(ctx, |ui| e.code_ui(ui, 1.));
        });
    };
    frame(&mut e, vec![]);
    let original = e.xml.clone();
    for expected in [true, false] {
        let pos = ctx.read_response(id).expect("Кнопка таблицы").rect.center();
        for pressed in [true, false] {
            frame(
                &mut e,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        frame(&mut e, vec![]);
        assert_eq!(e.folds.active(), expected);
        assert_eq!(e.xml, original);
    }
}
