pub mod check;
pub mod script_engine;
use eframe::egui::TextBuffer;
use roxmltree::Node;
use std::ops::Range;
const NS: &str = "http://www.gribuser.ru/xml/fictionbook/2.0";
pub const STYLES: [&str; 7] = ["strong", "emphasis", "underline", "strikethrough", "sup", "sub", "code"];

#[derive(Clone, Default, Debug)]
pub struct Mark {
    pub span: Range<usize>,
    pub tag: String,
    pub open: String,
    close: String,
}
#[derive(Clone, Default, Debug)]
pub struct Rich {
    pub text: String,
    pub marks: Vec<Mark>,
    pub changed: bool,
    pub open: String,
    pub close: String,
    pub prefix: String,
    pub pending: Vec<Mark>,
}
fn wrap(n: Node, xml: &str) -> (String, String) {
    let raw = &xml[n.range()];
    let name = raw[1..]
        .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
        .next()
        .unwrap();
    if let Some(s) = raw.strip_suffix("/>") {
        return (format!("{s}>"), format!("</{name}>"));
    }
    let end = raw.rfind("</").unwrap_or(raw.len());
    let start = n
        .first_child()
        .map_or(end, |c| c.range().start - n.range().start);
    (raw[..start].to_owned(), raw[end..].to_owned())
}
fn prefix(open: &str) -> String {
    let name = open
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_start_matches('<');
    name.split_once(':')
        .map_or(String::new(), |(ns, _)| format!("{ns}:"))
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
impl Rich {
    pub fn read(n: Node, xml: &str) -> Self {
        let (open, close) = wrap(n, xml);
        let mut r = Self {
            prefix: prefix(&open),
            open,
            close,
            ..Default::default()
        };
        r.walk(n, xml);
        r
    }
    fn walk(&mut self, n: Node, xml: &str) {
        for c in n.children() {
            let start = self.text.len();
            if c.is_text() {
                self.text.push_str(c.text().unwrap_or(""));
                continue;
            }
            let i = self.marks.len();
            let (open, close) = if !c.is_element() || !c.has_children() {
                (xml[c.range()].into(), String::new())
            } else {
                wrap(c, xml)
            };
            self.marks.push(Mark {
                span: start..start,
                tag: c.tag_name().name().into(),
                open,
                close,
            });
            self.walk(c, xml);
            self.marks[i].span.end = self.text.len();
        }
    }
    pub fn format(&mut self, range: Range<usize>, tag: &str) {
        if range.is_empty() || range.end > self.text.len() {
            return;
        }
        let remove = self
            .marks
            .iter()
            .any(|m| m.tag == tag && m.span.start <= range.start && m.span.end >= range.end);
        let mut marks = vec![];
        for m in self.marks.drain(..) {
            if (m.tag == tag || tag == "clear" && STYLES.contains(&m.tag.as_str()))
                && !m.span.is_empty()
                && m.span.start < range.end
                && range.start < m.span.end
            {
                if m.span.start < range.start {
                    marks.push(Mark {
                        span: m.span.start..range.start,
                        ..m.clone()
                    });
                }
                if range.end < m.span.end {
                    marks.push(Mark {
                        span: range.end..m.span.end,
                        ..m
                    });
                }
            } else {
                marks.push(m)
            }
        }
        if !remove && tag != "clear" {
            let q = format!("{}{tag}", self.prefix);
            marks.push(Mark {
                span: range,
                tag: tag.into(),
                open: format!("<{q}>"),
                close: format!("</{q}>"),
            });
        }
        self.marks = marks;
        self.changed = true;
    }
    pub fn cuts(&self) -> Vec<usize> {
        let mut cuts = vec![0, self.text.len()];
        for m in &self.marks {
            cuts.extend([m.span.start, m.span.end]);
        }
        cuts.sort_unstable();
        cuts.dedup();
        cuts
    }
    pub fn xml(&self) -> String {
        if self.text.is_empty() && self.marks.is_empty() && self.close.ends_with("empty-line>") {
            return format!("{}/>", self.open.trim_end_matches('>'));
        }
        let mut s = self.open.clone();
        let mut stack: Vec<usize> = vec![];
        let cuts = self.cuts();
        for (j, &pos) in cuts.iter().enumerate() {
            let next: Vec<_> = self
                .marks
                .iter()
                .enumerate()
                .filter(|(_, m)| m.span.contains(&pos))
                .map(|(i, _)| i)
                .collect();
            let same = stack.iter().zip(&next).take_while(|(a, b)| a == b).count();
            for &i in stack[same..].iter().rev() {
                s.push_str(&self.marks[i].close);
            }
            for m in self
                .marks
                .iter()
                .filter(|m| m.span.is_empty() && m.close.is_empty() && m.span.start == pos)
            {
                s.push_str(&m.open);
                s.push_str(&m.close);
            }
            for &i in &next[same..] {
                s.push_str(&self.marks[i].open);
            }
            stack = next;
            if let Some(&end) = cuts.get(j + 1) {
                s.push_str(&esc(&self.text[pos..end]));
            }
        }
        s + &self.close
    }
    pub fn rename(&mut self, name: &str) {
        let end = self
            .open
            .find(|c: char| c.is_whitespace() || c == '>')
            .unwrap();
        let q = format!("{}{name}", self.prefix);
        self.open.replace_range(1..end, &q);
        self.close = format!("</{q}>");
        self.changed = true;
    }
}
impl TextBuffer for Rich {
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        &self.text
    }
    fn insert_text(&mut self, s: &str, at: usize) -> usize {
        let p = self.byte_index_from_char_index(at);
        for m in self.pending.drain(..) {
            if m.span.start == p {
                self.marks.push(m);
            }
        }
        for m in &mut self.marks {
            if m.span.start > p || m.span.is_empty() && m.close.is_empty() && m.span.start == p {
                m.span.start += s.len();
            }
            if m.span.end >= p {
                m.span.end += s.len();
            }
        }
        self.text.insert_str(p, s);
        self.changed = true;
        s.chars().count()
    }
    fn delete_char_range(&mut self, r: Range<usize>) {
        let a = self.byte_index_from_char_index(r.start);
        let b = self.byte_index_from_char_index(r.end);
        let shift = |v: usize| v - (v.clamp(a, b) - a);
        self.pending.clear();
        self.marks.retain_mut(|m| {
            let empty = m.span.is_empty();
            m.span = shift(m.span.start)..shift(m.span.end);
            if !empty && m.span.is_empty() {
                self.pending.push(m.clone());
            }
            empty || !m.span.is_empty()
        });
        self.text.replace_range(a..b, "");
        self.changed = true;
    }
}

#[derive(Clone, Default)]
pub struct Block {
    pub range: Range<usize>,
    pub rich: Rich,
    pub heading: bool,
    pub depth: usize,
    pub sections: Vec<usize>,
    pub containers: Vec<(String, usize)>,
    pub group_id: usize,
    pub kind: String,
    pub table: Option<Table>,
    pub parent: String,
    pub images: Vec<String>,
}
#[derive(Clone, Default)]
pub struct Table {
    pub open: String,
    pub close: String,
    pub rows: Vec<Row>,
    pub changed: bool,
}
#[derive(Clone, Default)]
pub struct Row {
    pub open: String,
    pub close: String,
    pub cells: Vec<Rich>,
}
impl Table {
    pub fn xml(&self) -> String {
        let mut s = self.open.clone();
        for row in &self.rows {
            s.push_str("\n  ");
            s.push_str(&row.open);
            for c in &row.cells {
                s.push_str("\n    ");
                s.push_str(&c.xml());
            }
            s.push_str("\n  ");
            s.push_str(&row.close);
        }
        s + "\n" + &self.close
    }
    pub fn blank(&self, tag: &str) -> Rich {
        let p = prefix(&self.open);
        Rich {
            open: format!("<{p}{tag}>"),
            close: format!("</{p}{tag}>"),
            prefix: p,
            ..Default::default()
        }
    }
    pub fn row(&self, n: usize) -> Row {
        let r = self.blank("tr");
        Row {
            open: r.open,
            close: r.close,
            cells: vec![self.blank("td"); n],
        }
    }
    pub fn rectangular(&self) -> bool {
        self.rows.iter().all(|r| {
            r.cells.len() == self.rows[0].cells.len()
                && r.cells
                    .iter()
                    .all(|c| !c.open.contains("colspan") && !c.open.contains("rowspan"))
        })
    }
}
// В FB2 текст перед вложенными разделами хранится в первом безымянном разделе.
// Показываем его на уровне родителя, не меняя XML.
pub fn text_container(n: Node) -> bool {
    n.has_tag_name((NS, "section"))
        && n.attributes().len() == 0
        && n.parent_element()
            .is_some_and(|p| p.has_tag_name((NS, "section")))
        && !n
            .prev_siblings()
            .skip(1)
            .any(|p| p.has_tag_name((NS, "section")))
        && n.next_sibling_element()
            .is_some_and(|p| p.has_tag_name((NS, "section")))
        && n.children().any(|c| c.has_tag_name((NS, "p")))
        && !n
            .children()
            .any(|c| c.has_tag_name((NS, "title")) || c.has_tag_name((NS, "section")))
}

pub fn parse(xml: &str) -> Result<Vec<Block>, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if !root.has_tag_name((NS, "FictionBook"))
        || !root.children().any(|n| n.has_tag_name((NS, "body")))
    {
        return Err("Нужен документ FB2 с разделом body".into());
    }
    let containers: std::collections::HashSet<_> = root
        .descendants()
        .filter(|&n| text_container(n))
        .map(|n| n.id())
        .collect();
    let mut list = vec![];
    let mut until = 0;
    for n in root
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().namespace() == Some(NS))
    {
        let tag = n.tag_name().name();
        if n.range().start < until
            || !matches!(
                tag,
                "p" | "subtitle" | "v" | "text-author" | "table" | "empty-line" | "image"
            )
            || !n.ancestors().any(|a| a.has_tag_name((NS, "body")))
        {
            continue;
        }
        until = n.range().end;
        let parent = n.parent_element().unwrap().tag_name().name();
        let depth = n
            .ancestors()
            .filter(|a| a.has_tag_name((NS, "section")) && !containers.contains(&a.id()))
            .count();
        let heading = parent == "title";
        let kind = match tag {
            "subtitle" => "Подзаголовок",
            "v" => "Стих",
            "text-author" => "Автор",
            "table" => "Таблица",
            "empty-line" => "Интервал",
            "image" => "Рисунок",
            _ if heading && depth > 0 => "Заголовок секции",
            _ if heading => "Заголовок",
            _ if n.ancestors().any(|a| a.has_tag_name((NS, "cite"))) => "Цитата",
            _ if n.ancestors().any(|a| a.has_tag_name((NS, "epigraph"))) => "Эпиграф",
            _ => "Текст",
        };
        let mut b = Block {
            images: n
                .descendants()
                .filter(|v| v.has_tag_name("image"))
                .map(|v| {
                    v.attribute(("http://www.w3.org/1999/xlink", "href"))
                        .or_else(|| v.attribute("href"))
                        .unwrap_or_default()
                        .to_owned()
                })
                .collect(),
            range: n.range(),
            depth,
            group_id: if matches!(tag, "table" | "image" | "subtitle") {
                n.id().get() as usize
            } else {
                n.parent_element().unwrap().id().get() as usize
            },
            sections: n
                .ancestors()
                .filter(|a| a.has_tag_name((NS, "section")) && !containers.contains(&a.id()))
                .map(|a| a.id().get() as usize)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect(),
            containers: n.ancestors()
                .filter(|a| a.has_tag_name((NS, "cite")) || a.has_tag_name((NS, "epigraph"))
                    || a.has_tag_name((NS, "poem")) || a.has_tag_name((NS, "stanza"))
                    || a.has_tag_name((NS, "annotation")) || a.has_tag_name((NS, "history")))
                .map(|a| (a.tag_name().name().to_owned(), a.id().get() as usize))
                .collect::<Vec<_>>()
                .into_iter().rev().collect(),
            heading,
            kind: kind.into(),
            parent: parent.into(),
            ..Default::default()
        };
        if tag == "table" {
            let (open, close) = wrap(n, xml);
            let mut t = Table {
                open,
                close,
                ..Default::default()
            };
            for tr in n.children().filter(|v| v.has_tag_name((NS, "tr"))) {
                let (open, close) = wrap(tr, xml);
                let cells = tr
                    .children()
                    .filter(|v| v.is_element())
                    .map(|v| Rich::read(v, xml))
                    .collect();
                t.rows.push(Row { open, close, cells });
            }
            b.table = Some(t);
        } else {
            b.rich = Rich::read(n, xml);
        }
        list.push(b);
    }
    Ok(list)
}

fn placeholder_line(block: &Block) -> Option<String> {
    if let Some(table) = block.table.as_ref() {
        let columns = table.rows.iter().map(|row| row.cells.iter().map(|cell| cell.span("colspan")).sum::<usize>()).max().unwrap_or(0);
        let rows = table.rows.iter().map(|row| {
            let cells = row.cells.iter().map(|cell| cell.text.replace(['\n', '\r'], " ").trim().to_owned()).collect::<Vec<_>>();
            format!("│ {} │", cells.join(" │ "))
        }).collect::<Vec<_>>().join(" ║ ");
        return Some(format!("⟦ Таблица: {} × {} ⟧ {rows}", table.rows.len(), columns));
    }
    if block.kind == "Рисунок" {
        let reference = block.images.first().filter(|value| !value.is_empty()).map_or(String::new(), |value| format!(" · {value}"));
        return Some(format!("⟦ Рисунок{reference} ⟧"));
    }
    None
}

fn rendered_line(block: &Block) -> String {
    if let Some(placeholder) = placeholder_line(block) { return placeholder; }
    let mut images = block.rich.marks.iter()
        .filter(|mark| mark.tag == "image" && mark.span.is_empty() && mark.close.is_empty())
        .map(|mark| mark.span.start)
        .collect::<Vec<_>>();
    if images.is_empty() { return block.rich.text.replace(['\n', '\r'], " "); }
    images.sort_unstable();
    let mut output = String::new();
    let mut last = 0;
    for position in images {
        if position < last || position > block.rich.text.len() || !block.rich.text.is_char_boundary(position) { continue; }
        output.push_str(&block.rich.text[last..position]);
        output.push('\u{fffc}');
        last = position;
    }
    output.push_str(&block.rich.text[last..].replace(['\n', '\r'], " "));
    output
}

impl Block {
    // Пустая строка имеет собственный тег FB2, но редактируется как абзац.
    pub fn refresh_line(&mut self) {
        if self.rich.close.ends_with("empty-line>") {
            if self.rich.text.is_empty() && self.rich.marks.is_empty() {
                self.kind = "Интервал".into();
                return;
            }
            self.rich.rename("p");
        }
        if self.kind == "Интервал" {
            self.kind = self.paragraph_kind().into();
        }
    }

    pub fn paragraph_kind(&self) -> &'static str {
        match self.parent.as_str() {
            "title" if self.depth > 0 => "Заголовок секции",
            "title" => "Заголовок",
            "cite" => "Цитата",
            "epigraph" => "Эпиграф",
            "annotation" => "Аннотация",
            _ => "Текст",
        }
    }
}

pub fn sync(xml: &mut String, blocks: &mut [Block]) {
    if !blocks
        .iter()
        .any(|b| b.rich.changed || b.table.as_ref().is_some_and(|t| t.changed))
    {
        return;
    }
    let mut s = String::with_capacity(xml.len());
    let mut last = 0;
    for b in blocks {
        s.push_str(&xml[last..b.range.start]);
        let start = s.len();
        if let Some(t) = b.table.as_mut().filter(|t| t.changed) {
            s.push_str(&t.xml());
            t.changed = false;
        } else if b.rich.changed {
            b.refresh_line();
            s.push_str(&b.rich.xml());
            b.rich.changed = false;
        } else {
            s.push_str(&xml[b.range.clone()]);
        }
        last = b.range.end;
        b.range = start..s.len();
    }
    s.push_str(&xml[last..]);
    *xml = s;
}

/// Minimal stable C ABI used by the Qt front end during migration.
/// Lines in the returned document correspond one-to-one with editable FB2 blocks.
#[no_mangle]
pub unsafe extern "C" fn fb2_rust_render(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let text = blocks.iter().map(rendered_line).collect::<Vec<_>>().join("\n");
        CString::new(text).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_validate(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let (valid, message) = match check::validate(source) {
            Ok(message) => (true, message),
            Err(message) => (false, message),
        };
        CString::new(serde_json::json!({"valid": valid, "message": message}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_outline(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let outline = blocks.iter().enumerate().filter(|(_, b)| b.kind == "Заголовок секции")
            .map(|(index, b)| serde_json::json!({
                "index": index,
                "depth": b.depth,
                "title": b.rich.text,
                "sectionId": b.sections.last().copied()
            }))
            .collect::<Vec<_>>();
        CString::new(serde_json::to_string(&outline).ok()?).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_block_info(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let info = blocks.iter().enumerate().map(|(index, b)| serde_json::json!({
            "index": index, "kind": b.kind, "depth": b.depth, "heading": b.heading,
            "text": b.rich.text, "images": b.images, "sections": b.sections,
            "containers": b.containers.iter().map(|(kind, id)| serde_json::json!({"kind": kind, "id": id})).collect::<Vec<_>>(),
            // Qt positions text in UTF-16 code units; keep the editor and Rust
            // model aligned even when a paragraph contains supplementary chars.
            "marks": b.rich.marks.iter().filter_map(|mark| {
                if mark.span.start > mark.span.end || mark.span.end > b.rich.text.len()
                    || !b.rich.text.is_char_boundary(mark.span.start)
                    || !b.rich.text.is_char_boundary(mark.span.end) { return None; }
                let image_count_before = |offset: usize| b.rich.marks.iter().filter(|image| {
                    image.tag == "image" && image.span.is_empty() && image.close.is_empty()
                        && image.span.start < offset
                }).count();
                let start = b.rich.text[..mark.span.start].encode_utf16().count() + image_count_before(mark.span.start);
                let end = b.rich.text[..mark.span.end].encode_utf16().count() + image_count_before(mark.span.end);
                Some(serde_json::json!({"tag": mark.tag, "start": start, "end": end,
                    "note": mark.open.contains("type=\"note\"") || mark.open.contains("type='note'")}))
            }).collect::<Vec<_>>()
        })).collect::<Vec<_>>();
        CString::new(serde_json::to_string(&info).ok()?).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_document_stats(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let mut text = String::new();
        for block in &blocks {
            if let Some(table) = &block.table {
                for row in &table.rows { for cell in &row.cells { text.push_str(&cell.text); text.push(' '); } }
            } else {
                text.push_str(&block.rich.text);
                text.push(' ');
            }
        }
        let word_count = regex::Regex::new(r"[\p{L}\p{N}]+(?:['’ʼ-][\p{L}\p{N}]+)*")
            .ok()?.find_iter(&text).count();
        let doc = roxmltree::Document::parse(source).ok()?;
        let count = |tag: &str| doc.descendants().filter(|node| node.has_tag_name((NS, tag))).count();
        let stats = serde_json::json!({
            "words": word_count,
            "characters": text.chars().count(),
            "characters_without_spaces": text.chars().filter(|ch| !ch.is_whitespace()).count(),
            "paragraphs": count("p"),
            "sections": count("section"),
            "tables": count("table"),
            "images": count("image")
        });
        CString::new(stats.to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_image_data(xml: *const std::ffi::c_char, reference: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || reference.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let reference = CStr::from_ptr(reference).to_str().ok()?.trim_start_matches('#');
        let doc = roxmltree::Document::parse(source).ok()?;
        let binary = doc.descendants().find(|n| n.has_tag_name("binary") && n.attribute("id") == Some(reference))?;
        let data = binary.text().unwrap_or_default();
        let content_type = binary.attribute("content-type").unwrap_or("image/png");
        CString::new(serde_json::json!({"data":data,"content_type":content_type}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_image_list(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        let files = root.children().filter(|n| n.has_tag_name("binary"))
            .filter_map(|n| Some(serde_json::json!({"id":n.attribute("id")?,"content_type":n.attribute("content-type").unwrap_or("не указан")})))
            .collect::<Vec<_>>();
        CString::new(serde_json::to_string(&files).ok()?).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_attachment_list(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::collections::HashMap;
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        let mut ids = HashMap::<&str, usize>::new();
        for node in doc.descendants().filter(|n| n.is_element()) {
            if let Some(id) = node.attribute("id") { *ids.entry(id).or_default() += 1; }
        }
        let styles = root.children().filter(|n| n.has_tag_name("stylesheet"))
            .filter_map(|n| n.text()).collect::<Vec<_>>();
        let files = root.children().filter(|n| n.has_tag_name("binary")).map(|binary| {
            let id = binary.attribute("id").unwrap_or("");
            let mut refs = 0usize;
            let mut locked = id.is_empty() || ids.get(id) != Some(&1) || styles.iter().any(|css| css.contains(id));
            for node in doc.descendants().filter(|n| n.is_element()) {
                for attr in node.attributes().filter(|a| a.name() == "href") {
                    let raw = attr.value();
                    let value = raw.trim();
                    if value.strip_prefix('#') == Some(id) {
                        refs += 1;
                        if raw != value || attr.namespace() != Some("http://www.w3.org/1999/xlink") { locked = true; }
                    }
                }
            }
            serde_json::json!({"id":id,"content_type":binary.attribute("content-type").unwrap_or("не указан"),"references":refs,"locked":locked})
        }).collect::<Vec<_>>();
        CString::new(serde_json::to_string(&files).ok()?).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_attachment_edit(xml: *const std::ffi::c_char, index: usize, new_id: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || new_id.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let new_id = CStr::from_ptr(new_id).to_str().ok()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        let binaries = root.children().filter(|n| n.has_tag_name("binary")).collect::<Vec<_>>();
        let binary = *binaries.get(index)?;
        let id_attr = binary.attribute_node("id")?;
        let old_id = id_attr.value();
        let mut ids = std::collections::HashMap::<&str, usize>::new();
        for node in doc.descendants().filter(|n| n.is_element()) {
            if let Some(id) = node.attribute("id") { *ids.entry(id).or_default() += 1; }
        }
        if ids.get(old_id) != Some(&1) { return None; }
        let styles = root.children().filter(|n| n.has_tag_name("stylesheet"))
            .filter_map(|n| n.text()).collect::<Vec<_>>();
        if styles.iter().any(|css| css.contains(old_id)) { return None; }
        let mut refs = Vec::new();
        for node in doc.descendants().filter(|n| n.is_element()) {
            for attr in node.attributes().filter(|a| a.name() == "href") {
                let raw = attr.value();
                if raw.trim().strip_prefix('#') == Some(old_id) {
                    if raw.trim() != raw || attr.namespace() != Some("http://www.w3.org/1999/xlink") { return None; }
                    refs.push(attr.range_value());
                }
            }
        }
        let mut output = source.to_owned();
        if new_id.is_empty() {
            if !refs.is_empty() { return None; }
            output.replace_range(binary.range(), "");
        } else {
            if !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$").ok()?.is_match(new_id)
                || (new_id != old_id && ids.contains_key(new_id)) { return None; }
            let mut changes = refs;
            changes.push(id_attr.range_value());
            changes.sort_by_key(|r| r.start);
            for range in changes.into_iter().rev() {
                let value = if range == id_attr.range_value() { new_id.to_owned() } else { format!("#{new_id}") };
                output.replace_range(range, &value);
            }
        }
        roxmltree::Document::parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_set_image(xml: *const std::ffi::c_char, block_index: usize, id: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || id.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let id = CStr::from_ptr(id).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        if block.kind != "Рисунок" || id.trim().is_empty() { return None; }
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.has_tag_name((NS, "image")) && n.range() == block.range)?;
        let escaped = id.replace('&', "&amp;").replace('"', "&quot;");
        let mut output = source.to_owned();
        if let Some(attr) = node.attribute_node(("http://www.w3.org/1999/xlink", "href")).or_else(|| node.attribute_node("href")) {
            output.replace_range(attr.range_value(), &format!("#{escaped}"));
        } else {
            let root = doc.root_element();
            let prefix = if source.contains("xmlns:xlink=") { "xlink" } else { "l" };
            let raw = &source[node.range()];
            let mut insertion = node.range().start + raw.find('>')?;
            if raw[..raw.find('>')?].ends_with('/') { insertion -= 1; }
            output.insert_str(insertion, &format!(" {prefix}:href=\"#{escaped}\""));
            if !source.contains(&format!("xmlns:{prefix}=")) {
                let raw_root = &source[root.range()];
                let root_end = root.range().start + raw_root.find('>')?;
                output.insert_str(root_end, &format!(" xmlns:{prefix}=\"http://www.w3.org/1999/xlink\""));
            }
        }
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_embed_image(
    xml: *const std::ffi::c_char,
    block_index: usize,
    id: *const std::ffi::c_char,
    content_type: *const std::ffi::c_char,
    encoded_data: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || id.is_null() || content_type.is_null() || encoded_data.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let id = CStr::from_ptr(id).to_str().ok()?;
        let content_type = CStr::from_ptr(content_type).to_str().ok()?;
        let encoded_data = CStr::from_ptr(encoded_data).to_str().ok()?;
        if id.trim().is_empty() || encoded_data.is_empty() || !encoded_data.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) { return None; }
        let blocks = parse(source).ok()?;
        if blocks.get(block_index)?.kind != "Рисунок" { return None; }
        let doc = roxmltree::Document::parse(source).ok()?;
        if doc.descendants().any(|node| node.attribute("id") == Some(id)) { return None; }
        let root = doc.root_element();
        let close = root.range().start + source[root.range()].rfind("</")?;
        let id_xml = id.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let type_xml = content_type.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let binary = format!("<binary id=\"{id_xml}\" content-type=\"{type_xml}\">{encoded_data}</binary>");
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(close, &binary);
        let intermediate = CString::new(output).ok()?;
        let id_c = CString::new(id).ok()?;
        let linked = unsafe { fb2_rust_set_image(intermediate.as_ptr(), block_index, id_c.as_ptr()) };
        if linked.is_null() { return None; }
        let output = unsafe { CStr::from_ptr(linked).to_str().ok()?.to_owned() };
        unsafe { fb2_rust_string_free(linked) };
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_table_data(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let table = block.table.as_ref()?;
        let positions = table.positions();
        let mut columns = 0usize;
        let mut cells = Vec::new();
        for (row_index, row) in table.rows.iter().enumerate() {
            for (cell_index, cell) in row.cells.iter().enumerate() {
                let column = positions[row_index][cell_index];
                let colspan = cell.span("colspan");
                columns = columns.max(column + colspan);
                cells.push(serde_json::json!({"row":row_index,"cell":cell_index,"column":column,"rowspan":cell.span("rowspan"),"colspan":colspan,"heading":cell.close.ends_with("th>"),"text":cell.text}));
            }
        }
        CString::new(serde_json::json!({"rows":table.rows.len(),"columns":columns,"cells":cells,"label":placeholder_line(block)?}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_table_set_cell(xml: *const std::ffi::c_char, block_index: usize, row: usize, cell: usize, text: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || text.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let value = CStr::from_ptr(text).to_str().ok()?;
        let mut blocks = parse(&source).ok()?;
        let table = blocks.get_mut(block_index)?.table.as_mut()?;
        let target = table.rows.get_mut(row)?.cells.get_mut(cell)?;
        if target.text != value {
            target.text = value.to_owned();
            target.marks.clear();
            target.pending.clear();
            target.changed = true;
            table.changed = true;
        }
        sync(&mut source, &mut blocks);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_table_action(xml: *const std::ffi::c_char, block_index: usize, row: usize, cell: usize, action: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || action.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let action = CStr::from_ptr(action).to_str().ok()?;
        let mut blocks = parse(&source).ok()?;
        let table = blocks.get_mut(block_index)?.table.as_mut()?;
        table.action(row, cell, action).ok()?;
        table.changed = true;
        sync(&mut source, &mut blocks);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

fn table_review_caption(text: &str) -> Option<String> {
    let re = regex::Regex::new(r"(?i)^\s*(таблица|табл\.?)\s*(№\s*)?(\d+(?:[.-]\d+)*)(?:[\s.]*[-‐—−][\s.]*|[\s.]*)").ok()?;
    let captures = re.captures(text)?;
    let mut prefix = captures.get(1)?.as_str().to_owned();
    if prefix.to_lowercase() == "табл" { prefix.push('.'); }
    let mut title = format!("{prefix} {}{}.", if captures.get(2).is_some() { "№ " } else { "" }, captures.get(3)?.as_str());
    let rest = text[captures.get(0)?.end()..].trim();
    if !rest.is_empty() {
        let word: String = rest.chars().take_while(|ch| ch.is_alphabetic()).collect();
        if word.chars().count() > 1 && word.chars().all(char::is_lowercase) {
            let first = rest.chars().next()?;
            title.extend(first.to_uppercase());
            title.push_str(&rest[first.len_utf8()..]);
        } else { title.push_str(rest); }
        if !title.ends_with('.') { title.push('.'); }
    }
    Some(title)
}

fn table_review_inner(node: roxmltree::Node<'_, '_>) -> Option<std::ops::Range<usize>> {
    Some(node.first_child()?.range().start..node.last_child()?.range().end)
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_table_review(xml: *const std::ffi::c_char, block_index: usize, stage: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || !(1..=3).contains(&stage) { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let table = block.table.as_ref()?;
        let document = roxmltree::Document::parse(source).ok()?;
        let node = document.descendants().find(|n| n.has_tag_name((NS, "table")) && n.range() == block.range)?;
        let rows: Vec<_> = node.children().filter(|n| n.has_tag_name((NS, "tr"))).collect();
        let positions = table.positions();
        let width = table.rows.iter().enumerate().flat_map(|(r, row)| {
            let row_positions = &positions[r];
            row.cells.iter().enumerate()
                .map(move |(c, cell)| row_positions[c] + cell.span("colspan"))
        }).max()?;
        let prefix = table.open.trim_start_matches('<').split([' ', '>', '\n', '\t', '\r']).next()?.strip_suffix("table").unwrap_or("");
        let mut output = source.to_owned();
        let message = if stage == 1 {
            let next_index = (block_index + 1..blocks.len()).find(|index| blocks[*index].kind != "Интервал")?;
            let next_block = &blocks[next_index];
            let next_table = next_block.table.as_ref()?;
            if block.sections != next_block.sections || table.open != next_table.open
                || table.rows.iter().any(|row| row.cells.len() != width)
                || next_table.rows.iter().any(|row| row.cells.len() != width)
                || table.rows.iter().chain(&next_table.rows).flat_map(|row| &row.cells)
                    .any(|cell| cell.span("colspan") != 1 || cell.span("rowspan") != 1)
                || (block_index + 1..next_index).any(|index| blocks[index].kind != "Интервал") { return None; }
            let second = document.descendants().find(|n| n.has_tag_name((NS, "table")) && n.range() == next_block.range)?;
            if node.parent() != second.parent() { return None; }
            let insert_at = node.range().start + source[node.range()].rfind("</")?;
            let rows_xml = source[table_review_inner(second)?].to_owned();
            let mut removals: Vec<_> = blocks[block_index + 1..=next_index].iter().map(|b| b.range.clone()).collect();
            removals.sort_by(|left, right| right.start.cmp(&left.start));
            for range in removals { output.replace_range(range, ""); }
            output.insert_str(insert_at, &rows_xml);
            String::from("Следующая таблица объединена с текущей")
        } else if stage == 2 {
            if rows.len() <= 1 { return None; }
            let first = *rows.first()?;
            let cells: Vec<_> = first.children().filter(|n| n.is_element()).collect();
            let data = table.rows.first()?;
            if first.attributes().next().is_none() && cells.len() == 1
                && cells[0].attributes().all(|a| matches!(a.name(), "colspan" | "rowspan" | "align" | "valign"))
                && data.cells.len() == 1 && data.cells[0].span("rowspan") == 1
                && data.cells[0].span("colspan") == width
                && !cells[0].descendants().any(|n| n.has_tag_name((NS, "a")) || n.has_tag_name((NS, "image")) || n.attribute("id").is_some()) {
                let title = table_review_caption(&data.cells[0].text)?;
                let safe = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                output.replace_range(first.range(), "");
                output.insert_str(block.range.start, &format!("<{prefix}p>{safe}</{prefix}p>\n"));
                format!("Название таблицы вынесено перед таблицей: {title}")
            } else {
                let previous = blocks[..block_index].iter().rev().find(|b| b.kind != "Интервал")?;
                if previous.kind != "Текст" || previous.parent != block.parent
                    || previous.rich.marks.iter().any(|m| !matches!(m.tag.as_str(), "strong" | "emphasis") || m.open.contains('=')) { return None; }
                let title = table_review_caption(&previous.rich.text)?;
                let safe = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                let p = document.descendants().find(|n| n.has_tag_name((NS, "p")) && n.range() == previous.range)?;
                output.replace_range(table_review_inner(p)?, &safe);
                format!("Название перед таблицей нормализовано: {title}")
            }
        } else {
            let last = *rows.last()?;
            let data = table.rows.last()?;
            let cells: Vec<_> = last.children().filter(|n| n.is_element()).collect();
            if width <= 1 || cells.len() != 1 || data.cells.len() != 1 || data.cells[0].span("rowspan") != 1
                || data.cells[0].span("colspan") != width || table_review_caption(&data.cells[0].text).is_some()
                || last.attributes().next().is_some()
                || cells[0].attributes().any(|a| !matches!(a.name(), "colspan" | "rowspan" | "align" | "valign")) { return None; }
            let content = source[table_review_inner(cells[0])?].to_owned();
            output.insert_str(block.range.end, &format!("\n<{prefix}p>{content}</{prefix}p>"));
            output.replace_range(last.range(), "");
            String::from("Примечание вынесено за таблицу")
        };
        parse(&output).ok()?;
        CString::new(serde_json::json!({"xml":output,"message":message}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_metadata(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let title = doc.descendants().find(|n| n.has_tag_name((NS, "book-title")))
            .map(|n| n.text().unwrap_or_default()).unwrap_or_default();
        let language = doc.descendants().find(|n| n.has_tag_name((NS, "lang")))
            .map(|n| n.text().unwrap_or_default()).unwrap_or_default();
        let authors = doc.descendants().filter(|n| n.has_tag_name((NS, "author"))
                && n.ancestors().any(|parent| parent.has_tag_name((NS, "title-info"))))
            .map(|a| a.children().filter(|n| n.is_element()).filter_map(|n| n.text())
                .collect::<Vec<_>>().join(" ")).collect::<Vec<_>>();
        let genres = doc.descendants().filter(|n| n.has_tag_name((NS, "genre"))
                && n.ancestors().any(|parent| parent.has_tag_name((NS, "title-info"))))
            .filter_map(|n| n.text()).collect::<Vec<_>>();
        let text_of = |tag: &str| {
            let parent = if tag == "history" { "document-info" } else { "title-info" };
            doc.descendants().find(|n| n.has_tag_name((NS, tag))
                && n.parent_element().is_some_and(|p| p.has_tag_name((NS, parent))))
            .map(|n| n.descendants().filter_map(|child| child.text()).collect::<Vec<_>>().join("\n"))
            .unwrap_or_default()
        };
        let annotation = text_of("annotation");
        let history = text_of("history");
        let labels = [
            ("genre", "Жанр"), ("first-name", "Имя"), ("middle-name", "Отчество"),
            ("last-name", "Фамилия"), ("nickname", "Псевдоним"), ("home-page", "Сайт"),
            ("email", "Почта"), ("book-title", "Название"), ("keywords", "Ключевые слова"),
            ("date", "Дата"), ("lang", "Язык"), ("src-lang", "Язык оригинала"),
            ("program-used", "Программа"), ("src-url", "Источник"), ("src-ocr", "Распознавание"),
            ("id", "ID"), ("version", "Версия"), ("publisher", "Издатель"),
            ("book-name", "Название издания"), ("city", "Город"), ("year", "Год"), ("isbn", "ISBN"),
        ];
        let mut fields = Vec::new();
        for group in ["title-info", "src-title-info", "document-info", "publish-info"] {
            if let Some(parent) = doc.descendants().find(|n| n.has_tag_name((NS, group))) {
                let mut counts = std::collections::HashMap::<String, usize>::new();
                for node in parent.descendants().filter(|n| n.is_element()) {
                    let tag = node.tag_name().name();
                    if node.children().any(|child| child.is_element()) { continue; }
                    let index = counts.entry(tag.to_owned()).or_default();
                    let occurrence = *index;
                    *index += 1;
                    let label = labels.iter().find(|(name, _)| *name == tag).map(|(_, label)| *label);
                    let Some(label) = label else { continue; };
                    fields.push(serde_json::json!({"group":group,"tag":tag,"label":label,"index":occurrence,"value":node.text().unwrap_or("")}));
                }
            }
        }
        CString::new(serde_json::json!({"title":title,"language":language,"authors":authors,"genres":genres,"annotation":annotation,"history":history,"fields":fields}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_set_metadata_field(
    xml: *const std::ffi::c_char,
    group: *const std::ffi::c_char,
    tag: *const std::ffi::c_char,
    index: usize,
    value: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || group.is_null() || tag.is_null() || value.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let group = CStr::from_ptr(group).to_str().ok()?;
        let tag = CStr::from_ptr(tag).to_str().ok()?;
        let value = CStr::from_ptr(value).to_str().ok()?;
        let doc = roxmltree::Document::parse(&source).ok()?;
        let parent = doc.descendants().find(|n| n.has_tag_name((NS, group)))?;
        let node = parent.descendants().filter(|n| n.is_element() && n.tag_name().name() == tag
            && !n.children().any(|child| child.is_element())).nth(index)?;
        let range = node.range();
        let raw = source[range.clone()].to_owned();
        let escaped = value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let (replace_range, replacement) = if raw.trim_end().ends_with("/>") {
            let qname = raw[1..].split(|c: char| c.is_whitespace() || matches!(c, '/' | '>')).next()?;
            let slash = raw.rfind('/')?;
            (range, format!("{}>{escaped}</{qname}>", &raw[..slash].trim_end()))
        } else {
            let start = range.start + raw.find('>')? + 1;
            let end = range.start + raw.rfind("</")?;
            (start..end, escaped)
        };
        drop(doc);
        source.replace_range(replace_range, &replacement);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_set_metadata(xml: *const std::ffi::c_char, title: *const std::ffi::c_char, language: *const std::ffi::c_char, annotation: *const std::ffi::c_char, history: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let title = if title.is_null() { None } else { Some(CStr::from_ptr(title).to_str().ok()?) };
        let language = if language.is_null() { None } else { Some(CStr::from_ptr(language).to_str().ok()?) };
        let annotation = if annotation.is_null() { None } else { Some(CStr::from_ptr(annotation).to_str().ok()?) };
        let history = if history.is_null() { None } else { Some(CStr::from_ptr(history).to_str().ok()?) };
        let doc = roxmltree::Document::parse(&source).ok()?;
        let mut edits = Vec::new();
        for (tag, value) in [("book-title", title), ("lang", language)] {
            let Some(value) = value else { continue; };
            let node = doc.descendants().find(|n| n.has_tag_name((NS, tag)))?;
            let raw = &source[node.range()];
            let escaped = value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            if raw.trim_end().ends_with("/>") {
                edits.push((node.range(), format!("<{tag}>{escaped}</{tag}>")));
            } else {
                let content_start = node.range().start + raw.find('>')? + 1;
                let content_end = node.range().start + raw.rfind("</")?;
                edits.push((content_start..content_end, escaped));
            }
        }
        for (tag, value) in [("annotation", annotation), ("history", history)] {
            let Some(value) = value else { continue; };
            let parent = if tag == "history" { "document-info" } else { "title-info" };
            let content = value.lines().filter(|line| !line.is_empty()).map(|line| {
                format!("<p>{}</p>", line.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
            }).collect::<String>();
            if let Some(node) = doc.descendants().find(|n| n.has_tag_name((NS, tag))
                && n.parent_element().is_some_and(|p| p.has_tag_name((NS, parent)))) {
                let raw = &source[node.range()];
                if raw.trim_end().ends_with("/>") {
                    edits.push((node.range(), format!("<{tag}>{content}</{tag}>")));
                } else {
                    let start = node.range().start + raw.find('>')? + 1;
                    let end = node.range().start + raw.rfind("</")?;
                    edits.push((start..end, content));
                }
            } else if !content.is_empty() {
                let node = doc.descendants().find(|n| n.has_tag_name((NS, parent)))?;
                let raw = &source[node.range()];
                let end = node.range().start + raw.rfind("</")?;
                edits.push((end..end, format!("<{tag}>{content}</{tag}>")));
            }
        }
        for (range, value) in edits.into_iter().rev() { source.replace_range(range, &value); }
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_format(
    xml: *const std::ffi::c_char,
    index: usize,
    start: usize,
    end: usize,
    tag: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || tag.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let tag = CStr::from_ptr(tag).to_str().ok()?;
        if !matches!(tag, "strong" | "emphasis" | "underline" | "strikethrough" | "sub" | "sup" | "code" | "clear") { return None; }
        let mut blocks = parse(&source).ok()?;
        let block = blocks.get_mut(index)?;
        if block.table.is_some() || start >= end || end > block.rich.text.len() { return None; }
        block.rich.format(start..end, tag);
        sync(&mut source, &mut blocks);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_set_link(
    xml: *const std::ffi::c_char,
    index: usize,
    start: usize,
    end: usize,
    href: *const std::ffi::c_char,
    note: bool,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || href.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let href = CStr::from_ptr(href).to_str().ok()?;
        let mut blocks = parse(&source).ok()?;
        let block = blocks.get_mut(index)?;
        if block.table.is_some() { return None; }
        block.rich.link(start..end, href).ok()?;
        if note && !href.is_empty() { block.rich.note(); }
        sync(&mut source, &mut blocks);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_link_data(
    xml: *const std::ffi::c_char,
    index: usize,
    start: usize,
    end: usize,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let rich = &blocks.get(index)?.rich;
        let range = start..end;
        CString::new(serde_json::json!({"href":rich.href(range.clone()).unwrap_or_default(),"note":rich.is_note(range)}).to_string())
            .ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_link_target(
    xml: *const std::ffi::c_char,
    index: usize,
    start: usize,
    end: usize,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let href = blocks.get(index)?.rich.href(start..end)?;
        let id = href.strip_prefix('#')?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let position = doc.descendants().find(|node| node.attribute("id") == Some(id))?.range().start;
        let target = blocks.iter().position(|block| block.range.contains(&position)
            || block.range.start == position)?;
        CString::new(target.to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_run_script(
    xml: *const std::ffi::c_char,
    path: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || path.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let path_text = CStr::from_ptr(path).to_str().ok()?;
        let path = std::path::Path::new(path_text);
        let bytes = std::fs::read(path).ok()?;
        let script = String::from_utf8(bytes).unwrap_or_else(|error| {
            encoding_rs::WINDOWS_1251.decode(error.as_bytes()).0.into_owned()
        });
        let result = match script_engine::execute(source, &script) {
            Ok((xml, message)) => serde_json::json!({"ok":true,"xml":xml,"message":message}),
            Err(error) => serde_json::json!({"ok":false,"error":error}),
        };
        CString::new(result.to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_make_section(xml: *const std::ffi::c_char, index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let blocks = parse(&source).ok()?;
        let block = blocks.get(index)?;
        if block.heading || block.table.is_some() || block.parent != "section" || block.rich.text.trim().is_empty()
            || !block.rich.close.ends_with("</p>") { return None; }
        let wrapped = format!("<section><title>{}</title></section>", &source[block.range.clone()]);
        source.replace_range(block.range.clone(), &wrapped);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_wrap_container(xml: *const std::ffi::c_char, first_index: usize, last_index: usize, poem: bool) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || last_index < first_index { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        if last_index >= blocks.len() { return None; }
        let selected = &blocks[first_index..=last_index];
        if selected.iter().any(|b| !matches!(b.kind.as_str(), "Текст" | "Интервал")) { return None; }
        let first_range = selected.first()?.range.clone();
        let last_range = selected.last()?.range.clone();
        let doc = roxmltree::Document::parse(source).ok()?;
        let first = doc.descendants().find(|n| n.is_element() && n.range() == first_range)?;
        let last = doc.descendants().find(|n| n.is_element() && n.range() == last_range)?;
        let parent = first.parent_element()?;
        if !(matches!(parent.tag_name().name(), "section" | "annotation")
            || poem && matches!(parent.tag_name().name(), "cite" | "epigraph")) || last.parent_element() != Some(parent) { return None; }
        if selected.windows(2).any(|pair| !source[pair[0].range.end..pair[1].range.start].trim().is_empty()) { return None; }
        let tag = if poem { "poem" } else { "cite" };
        let prefix = parent.lookup_prefix(NS).filter(|p| !p.is_empty()).map_or(String::new(), |p| format!("{p}:"));
        let mut content = String::new();
        if poem {
            if selected.first()?.kind == "Интервал" || selected.last()?.kind == "Интервал" { return None; }
            let mut in_stanza = false;
            for block in selected {
                if block.kind == "Интервал" {
                    if !in_stanza { return None; }
                    content.push_str(&format!("</{prefix}stanza>"));
                    in_stanza = false;
                } else {
                    if !in_stanza { content.push_str(&format!("<{prefix}stanza>")); in_stanza = true; }
                    let mut line = block.rich.clone();
                    line.rename("v");
                    content.push_str(&line.xml());
                }
            }
            if in_stanza { content.push_str(&format!("</{prefix}stanza>")); }
        } else {
            content = source[selected.first()?.range.start..selected.last()?.range.end].to_owned();
        }
        let start = selected.first()?.range.start;
        let end = selected.last()?.range.end;
        drop(doc);
        let mut output = source.to_owned();
        output.replace_range(start..end, &format!("<{prefix}{tag}>{content}</{prefix}{tag}>"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_transform_block(
    xml: *const std::ffi::c_char,
    index: usize,
    command: *const std::ffi::c_char,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || command.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let command = CStr::from_ptr(command).to_str().ok()?;
        let mut blocks = parse(&source).ok()?;
        let block = blocks.get_mut(index)?;
        if block.table.is_some() || block.kind == "Рисунок" || block.kind == "Интервал" { return None; }
        let mut rich = block.rich.clone();
        let prefix = rich.prefix.clone();
        let wrapper = match command {
            "Текст" if block.parent != "title" => { rich.rename("p"); None }
            "Подзаголовок" if block.parent == "section" => { rich.rename("subtitle"); None }
            "Автор" if matches!(block.parent.as_str(), "cite" | "epigraph" | "poem") => { rich.rename("text-author"); None }
            "Цитата" if matches!(block.parent.as_str(), "section" | "annotation") => {
                rich.rename("p"); Some("cite")
            }
            "Эпиграф" if matches!(block.parent.as_str(), "section" | "annotation") => {
                rich.rename("p"); Some("epigraph")
            }
            "Стихи" if block.parent == "section" => {
                rich.rename("v"); Some("poem/stanza")
            }
            _ => return None,
        };
        let replacement = if wrapper == Some("poem/stanza") {
            format!("<{prefix}poem><{prefix}stanza>{}</{prefix}stanza></{prefix}poem>", rich.xml())
        } else if let Some(name) = wrapper {
            format!("<{prefix}{name}>{}</{prefix}{name}>", rich.xml())
        } else {
            rich.xml()
        };
        source.replace_range(block.range.clone(), &replacement);
        parse(&source).ok()?;
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_epigraph(xml: *const std::ffi::c_char, index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|node| node.is_element() && node.range() == block.range)?;
        let parent = node.ancestors().find(|node| matches!(node.tag_name().name(), "section" | "body" | "poem"))?;
        let parent_name = parent.tag_name().name();
        let at = parent.children().filter(|node| node.is_element()).find(|node| {
            let name = node.tag_name().name();
            !(matches!(name, "title" | "epigraph") || parent_name == "body" && name == "image")
        }).map(|node| node.range().start).or_else(|| {
            let raw = &source[parent.range()];
            Some(parent.range().start + raw.rfind("</")?)
        })?;
        let prefix = parent.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(at, &format!("<{prefix}epigraph><{prefix}p/></{prefix}epigraph>\n"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_annotation(xml: *const std::ffi::c_char, index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|node| node.is_element() && node.range() == block.range)?;
        let parent = node.ancestors().find(|node| node.has_tag_name((NS, "section")))?;
        if parent.children().any(|child| child.has_tag_name((NS, "annotation"))) { return None; }
        let at = parent.children().filter(|child| child.is_element()).find(|child| {
            !matches!(child.tag_name().name(), "title" | "epigraph" | "image")
        }).map(|child| child.range().start).or_else(|| {
            let raw = &source[parent.range()];
            Some(parent.range().start + raw.rfind("</")?)
        })?;
        let prefix = parent.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(at, &format!("<{prefix}annotation><{prefix}p/></{prefix}annotation>\n"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_image(xml: *const std::ffi::c_char, block_index: usize, id: *const std::ffi::c_char, content_type: *const std::ffi::c_char, encoded_data: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || id.is_null() || content_type.is_null() || encoded_data.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let id = CStr::from_ptr(id).to_str().ok()?;
        let content_type = CStr::from_ptr(content_type).to_str().ok()?;
        let encoded_data = CStr::from_ptr(encoded_data).to_str().ok()?;
        if !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$").ok()?.is_match(id)
            || encoded_data.is_empty() || !encoded_data.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) { return None; }
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        if doc.descendants().any(|n| n.attribute("id") == Some(id)) { return None; }
        if doc.descendants().any(|n| n.attribute("id") == Some(id)) { return None; }
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let section = node.ancestors().find(|n| n.has_tag_name((NS, "section")))?;
        let child = node.ancestors().find(|n| n.parent() == Some(section))?;
        let at = child.range().end;
        let root_close = root.range().start + source[root.range()].rfind("</")?;
        let content_type = content_type.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let id = id.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let ns_prefix = root.lookup_prefix("http://www.w3.org/1999/xlink").filter(|p| !p.is_empty());
        let link_prefix = ns_prefix.map(str::to_owned).unwrap_or_else(|| "xlink".to_owned());
        let add_namespace = ns_prefix.is_none();
        let raw_root = &source[root.range()];
        let root_start = root.range().start + raw_root.find('>')?;
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(root_close, &format!("<binary id=\"{id}\" content-type=\"{content_type}\">{encoded_data}</binary>"));
        output.insert_str(at, &format!("\n<{link_prefix}:image {link_prefix}:href=\"#{id}\"/>"));
        if add_namespace { output.insert_str(root_start, &format!(" xmlns:{link_prefix}=\"http://www.w3.org/1999/xlink\"")); }
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_section_image(xml: *const std::ffi::c_char, block_index: usize, id: *const std::ffi::c_char, content_type: *const std::ffi::c_char, encoded_data: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || id.is_null() || content_type.is_null() || encoded_data.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let id = CStr::from_ptr(id).to_str().ok()?;
        let content_type = CStr::from_ptr(content_type).to_str().ok()?.trim();
        let encoded_data = CStr::from_ptr(encoded_data).to_str().ok()?;
        if !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$").ok()?.is_match(id)
            || content_type.is_empty() || encoded_data.is_empty()
            || !encoded_data.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) { return None; }
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        if doc.descendants().any(|node| node.attribute("id") == Some(id)) { return None; }
        let node = doc.descendants().find(|node| node.is_element() && node.range() == block.range)?;
        let section = node.ancestors().find(|node| node.has_tag_name((NS, "section")))?;
        let at = section.children().filter(|child| child.is_element()).find(|child| {
            !matches!(child.tag_name().name(), "title" | "epigraph" | "image")
        }).map(|child| child.range().start).or_else(|| {
            let raw = &source[section.range()];
            Some(section.range().start + raw.rfind("</")?)
        })?;
        let root_range = root.range();
        let root_close = root_range.start + source[root_range.clone()].rfind("</")?;
        let root_start = root_range.start + source[root_range].find('>')?;
        let ns_prefix = root.lookup_prefix("http://www.w3.org/1999/xlink").filter(|prefix| !prefix.is_empty());
        let link_prefix = ns_prefix.map(str::to_owned).unwrap_or_else(|| "xlink".to_owned());
        let add_namespace = ns_prefix.is_none();
        let fb_prefix = root.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        let escaped_id = id.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let escaped_type = content_type.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(root_close, &format!("\n<{fb_prefix}binary id=\"{escaped_id}\" content-type=\"{escaped_type}\">{encoded_data}</{fb_prefix}binary>"));
        output.insert_str(at, &format!("<{link_prefix}:image {link_prefix}:href=\"#{escaped_id}\"/>\n"));
        if add_namespace { output.insert_str(root_start, " xmlns:xlink=\"http://www.w3.org/1999/xlink\""); }
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_inline_image(xml: *const std::ffi::c_char, block_index: usize, char_position: usize, id: *const std::ffi::c_char, content_type: *const std::ffi::c_char, encoded_data: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || id.is_null() || content_type.is_null() || encoded_data.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let id = CStr::from_ptr(id).to_str().ok()?;
        let content_type = CStr::from_ptr(content_type).to_str().ok()?.trim();
        let encoded_data = CStr::from_ptr(encoded_data).to_str().ok()?;
        if !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$").ok()?.is_match(id)
            || content_type.is_empty() || encoded_data.is_empty()
            || !encoded_data.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) { return None; }
        let mut blocks = parse(source).ok()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        if !root.has_tag_name((NS, "FictionBook")) || doc.descendants().any(|node| node.attribute("id") == Some(id)) { return None; }
        let xlink_prefix = root.lookup_prefix("http://www.w3.org/1999/xlink")
            .filter(|prefix| !prefix.is_empty()).unwrap_or("xlink");
        let fb_prefix = root.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        let add_xlink_namespace = root.lookup_prefix("http://www.w3.org/1999/xlink").is_none();
        let escaped_id = id.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let escaped_type = content_type.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        drop(doc);

        let block = blocks.get_mut(block_index)?;
        if block.table.is_some() || !matches!(block.kind.as_str(), "Текст" | "Заголовок" | "Заголовок секции" | "Подзаголовок" | "Стих" | "Автор" | "Аннотация") { return None; }
        let byte_position = if char_position == block.rich.text.chars().count() { block.rich.text.len() }
            else { block.rich.text.char_indices().nth(char_position)?.0 };
        block.rich.inline_image(byte_position, format!("<{xlink_prefix}:image {xlink_prefix}:href=\"#{escaped_id}\"/>" )).ok()?;
        let mut output = source.to_owned();
        sync(&mut output, &mut blocks);
        let updated_doc = roxmltree::Document::parse(&output).ok()?;
        let updated_root = updated_doc.root_element();
        let updated_root_range = updated_root.range();
        let root_close = updated_root_range.start + output[updated_root_range.clone()].rfind("</")?;
        let root_start = updated_root_range.start + output[updated_root_range].find('>')?;
        drop(updated_doc);
        output.insert_str(root_close, &format!("\n<{fb_prefix}binary id=\"{escaped_id}\" content-type=\"{escaped_type}\">{encoded_data}</{fb_prefix}binary>"));
        if add_xlink_namespace { output.insert_str(root_start, " xmlns:xlink=\"http://www.w3.org/1999/xlink\""); }
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_add_binary(xml: *const std::ffi::c_char, id: *const std::ffi::c_char, content_type: *const std::ffi::c_char, encoded_data: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || id.is_null() || content_type.is_null() || encoded_data.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let id = CStr::from_ptr(id).to_str().ok()?;
        let content_type = CStr::from_ptr(content_type).to_str().ok()?;
        let encoded_data = CStr::from_ptr(encoded_data).to_str().ok()?;
        if !regex::Regex::new(r"^[\p{L}_][\p{L}\p{M}\d_.-]*$").ok()?.is_match(id)
            || content_type.trim().is_empty() || encoded_data.is_empty()
            || !encoded_data.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) { return None; }
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        if !root.has_tag_name((NS, "FictionBook")) || doc.descendants().any(|node| node.attribute("id") == Some(id)) { return None; }
        let root_close = root.range().start + source[root.range()].rfind("</")?;
        let prefix = root.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        let escaped_id = id.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        let escaped_type = content_type.trim().replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(root_close, &format!("\n<{prefix}binary id=\"{escaped_id}\" content-type=\"{escaped_type}\">{encoded_data}</{prefix}binary>"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_block(xml: *const std::ffi::c_char, index: usize, kind: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || kind.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let kind = CStr::from_ptr(kind).to_str().ok()?;
        if !matches!(kind, "p" | "empty-line") && !kind.starts_with("table:") { return None; }
        let blocks = parse(source).ok()?;
        let block = blocks.get(index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|node| node.is_element() && node.range() == block.range)?;
        let section = node.ancestors().find(|node| node.has_tag_name((NS, "section")))?;
        let child = node.ancestors().find(|node| node.parent() == Some(section))?;
        let at = child.range().end;
        let prefix = section.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        drop(doc);
        let element = match kind {
            "p" => format!("<{prefix}p></{prefix}p>"),
            "empty-line" => format!("<{prefix}empty-line/>"),
            _ => {
                let mut dimensions = kind.strip_prefix("table:")?.split(':');
                let rows = dimensions.next()?.parse::<usize>().ok()?;
                let columns = dimensions.next()?.parse::<usize>().ok()?;
                if dimensions.next().is_some() || !(1..=50).contains(&rows) || !(1..=50).contains(&columns) { return None; }
                let cell = format!("<{prefix}td><{prefix}p/></{prefix}td>");
                let row = format!("<{prefix}tr>{}</{prefix}tr>", cell.repeat(columns));
                format!("<{prefix}table>{}</{prefix}table>", row.repeat(rows))
            }
        };
        let mut output = source.to_owned();
        output.insert_str(at, &format!("\n{element}"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_body(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let root = doc.root_element();
        let bodies = root.children().filter(|n| n.has_tag_name((NS, "body"))).collect::<Vec<_>>();
        let at = bodies.last()?.range().end;
        let prefix = root.lookup_prefix(NS).filter(|p| !p.is_empty()).map_or(String::new(), |p| format!("{p}:"));
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(at, &format!("\n<{prefix}body><{prefix}title><{prefix}p/></{prefix}title><{prefix}section><{prefix}p/></{prefix}section></{prefix}body>"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_insert_text_author(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let parent = node.ancestors().find(|n| matches!(n.tag_name().name(), "cite" | "poem" | "epigraph"))?;
        if parent.children().filter(|n| n.is_element() && !n.has_tag_name((NS, "date"))).last()
            .is_some_and(|n| n.has_tag_name((NS, "text-author"))) { return None; }
        let at = parent.children().find(|n| n.has_tag_name((NS, "date"))).map(|n| n.range().start)
            .or_else(|| parent.last_child().map(|n| n.range().end))?;
        let prefix = parent.lookup_prefix(NS).filter(|p| !p.is_empty()).map_or(String::new(), |p| format!("{p}:"));
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(at, &format!("<{prefix}text-author/>"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_decode_xml(data: *const u8, len: usize) -> *mut std::ffi::c_char {
    use std::ffi::CString;
    if data.is_null() || len == 0 { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let bytes = std::slice::from_raw_parts(data, len);
        let header = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).to_ascii_lowercase();
        let (xml, charset) = if header.trim_start_matches('\u{feff}').trim_start().starts_with("<?xml")
            && header.split("?>").next().is_some_and(|s| s.contains("windows-1251") || s.contains("cp1251")) {
            let (decoded, bad) = encoding_rs::WINDOWS_1251.decode_without_bom_handling(bytes);
            if bad { return None; }
            (decoded.into_owned(), "windows-1251")
        } else {
            (std::str::from_utf8(bytes).ok()?.trim_start_matches('\u{feff}').to_owned(), "UTF-8")
        };
        CString::new(serde_json::json!({"xml":xml,"charset":charset}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_encode_xml(xml: *const std::ffi::c_char, charset: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use base64::Engine;
    use std::ffi::{CStr, CString};
    if xml.is_null() || charset.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let charset = CStr::from_ptr(charset).to_str().ok()?;
        if !charset.eq_ignore_ascii_case("UTF-8") && !charset.eq_ignore_ascii_case("windows-1251") && !charset.eq_ignore_ascii_case("cp1251") { return None; }
        let canonical = if charset.eq_ignore_ascii_case("UTF-8") { "UTF-8" } else { "windows-1251" };
        if source.trim_start_matches('\u{feff}').starts_with("<?xml") {
            if let Some(end) = source.find("?>") {
                let re = regex::Regex::new(r#"(?i)encoding\s*=\s*['\"]([^'\"]+)['\"]"#).ok()?;
                if let Some(capture) = re.captures(&source[..end]) {
                    let range = capture.get(1)?.range();
                    if !source[range.clone()].eq_ignore_ascii_case(canonical) { source.replace_range(range, canonical); }
                } else if canonical == "windows-1251" { source.insert_str(end, " encoding=\"windows-1251\""); }
            }
        } else if canonical == "windows-1251" { source.insert_str(0, "<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n"); }
        let bytes = if canonical == "windows-1251" {
            source = source.trim_start_matches('\u{feff}').to_owned();
            let (encoded, _, bad) = encoding_rs::WINDOWS_1251.encode(&source);
            if bad { return None; }
            encoded.into_owned()
        } else { source.as_bytes().to_vec() };
        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
        CString::new(serde_json::json!({"xml":source,"data":encoded,"charset":canonical}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_unwrap_section(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let mut sections = node.ancestors().filter(|n| n.has_tag_name((NS, "section")));
        let current = sections.next()?;
        let outer = if current.children().any(|c| c.has_tag_name((NS, "section"))) { current } else { sections.next()? };
        let children = outer.children().filter(|n| n.has_tag_name((NS, "section"))).collect::<Vec<_>>();
        let first = *children.first()?;
        let container = outer.parent_element()?;
        if outer.namespaces().any(|ns| container.lookup_namespace_uri(ns.name()) != Some(ns.uri())) { return None; }
        let mut edits = Vec::<(std::ops::Range<usize>, String)>::new();
        let mut header = String::new();
        for child in outer.children().filter(|c| c.is_element() && !c.has_tag_name((NS, "section"))) {
            if !matches!(child.tag_name().name(), "title" | "annotation" | "epigraph" | "image")
                || first.children().any(|n| n.is_element() && matches!(n.tag_name().name(), "title" | "annotation" | "epigraph" | "image")) { return None; }
            header.push_str(&source[child.range()]);
            edits.push((child.range(), String::new()));
        }
        if !header.is_empty() {
            let at = first.first_child()?.range().start;
            edits.push((at..at, header));
        }
        for (i, child) in children.iter().enumerate() {
            let mut attrs = String::new();
            for attr in outer.attributes() {
                match (attr.namespace(), attr.name()) {
                    (None, "id") if i != 0 => continue,
                    (None, "id") if child.attribute("id").is_some() => return None,
                    (None, "id") => {},
                    (Some("http://www.w3.org/XML/1998/namespace"), "lang") => {
                        if child.attribute(("http://www.w3.org/XML/1998/namespace", "lang")).is_some() { continue; }
                    },
                    _ => return None,
                }
                attrs.push(' ');
                attrs.push_str(&source[attr.range()]);
            }
            if !attrs.is_empty() {
                let raw = &source[child.range()];
                let offset = raw.find(|c: char| c.is_whitespace() || matches!(c, '/' | '>'))?;
                let at = child.range().start + offset;
                edits.push((at..at, attrs));
            }
        }
        let open_end = outer.first_child()?.range().start;
        let close_start = outer.last_child()?.range().end;
        edits.push((outer.range().start..open_end, String::new()));
        edits.push((close_start..outer.range().end, String::new()));
        drop(doc);
        edits.sort_by_key(|(range, _)| range.start);
        let mut output = source.to_owned();
        for (range, value) in edits.into_iter().rev() { output.replace_range(range, &value); }
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_split_container(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let container = node.ancestors().find(|n| {
            n.is_element() && matches!(n.tag_name().name(), "section" | "cite" | "epigraph" | "poem")
        })?;
        let child = node.ancestors().find(|n| n.parent() == Some(container))?;
        if child.has_tag_name((NS, "title")) { return None; }
        let has_following_element = container.children()
            .skip_while(|sibling| *sibling != child)
            .skip(1)
            .any(|sibling| sibling.is_element());
        if !has_following_element { return None; }
        let container_source = &source[container.range()];
        let close_start = container.range().start + container_source.rfind("</")?;
        if child.range().end >= close_start { return None; }
        let trailing_content = source[child.range().end..close_start].to_owned();
        let tag = container.tag_name().name();
        let prefix = container.lookup_prefix(NS).filter(|prefix| !prefix.is_empty())
            .map_or(String::new(), |prefix| format!("{prefix}:"));
        let language = container.attribute(("http://www.w3.org/XML/1998/namespace", "lang"))
            .map(|value| format!(" xml:lang=\"{}\"", value.replace('&', "&amp;").replace('"', "&quot;")))
            .unwrap_or_default();
        let container_end = container.range().end;
        let child_end = child.range().end;
        drop(doc);
        let mut output = source[..child_end].to_owned();
        output.push_str(&source[close_start..container_end]);
        output.push_str(&format!("\n<{prefix}{tag}{language}>{trailing_content}</{prefix}{tag}>"));
        output.push_str(&source[container_end..]);
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_delete_section(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let section = node.ancestors().find(|n| n.has_tag_name((NS, "section")))?;
        let parent = section.parent_element()?;
        if parent.has_tag_name((NS, "body"))
            && parent.children().filter(|child| child.has_tag_name((NS, "section"))).count() <= 1 { return None; }
        let ids = std::iter::once(section).chain(section.descendants()).filter(|child| child.is_element())
            .filter_map(|child| child.attribute("id")).collect::<Vec<_>>();
        let section_range = section.range();
        if !ids.is_empty() {
            for other in doc.descendants().filter(|other| other.is_element()
                && (other.range().start < section_range.start || other.range().end > section_range.end)) {
                for attribute in other.attributes() {
                    if ids.iter().any(|id| attribute.value() == format!("#{id}")) { return None; }
                }
            }
        }
        let range = section.range();
        let mut output = source.to_owned();
        output.replace_range(range, "");
        drop(doc);
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_clone_container(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let container = node.ancestors().find(|n| matches!(n.tag_name().name(), "section" | "poem" | "stanza" | "cite" | "epigraph"))?;
        let tag = container.tag_name().name();
        let qname = source[container.range().start + 1..].split(|c: char| c.is_whitespace() || c == '>' || c == '/').next()?;
        let prefix = qname.strip_suffix(tag)?;
        let content = match tag {
            "section" => format!("<{prefix}title><{prefix}p/></{prefix}title><{prefix}p/>"),
            "poem" => format!("<{prefix}title><{prefix}p/></{prefix}title><{prefix}stanza><{prefix}v/></{prefix}stanza>"),
            "stanza" => format!("<{prefix}v/>"),
            _ => format!("<{prefix}p/>"),
        };
        let language = container.attribute_node(("http://www.w3.org/XML/1998/namespace", "lang"))
            .map_or(String::new(), |attr| format!(" {}", &source[attr.range()]));
        let at = container.range().end;
        drop(doc);
        let mut output = source.to_owned();
        output.insert_str(at, &format!("\n<{qname}{language}>{content}</{qname}>"));
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_merge_container(xml: *const std::ffi::c_char, block_index: usize) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let block = blocks.get(block_index)?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let node = doc.descendants().find(|n| n.is_element() && n.range() == block.range)?;
        let container = node.ancestors().find(|n| matches!(n.tag_name().name(), "section" | "cite" | "stanza"))?;
        let tag = container.tag_name().name();
        let next = container.next_sibling_element().filter(|n| n.has_tag_name(tag))?;
        let nested = |n: roxmltree::Node| n.children().any(|c| c.has_tag_name((NS, "section")));
        let gap = &source[container.range().end..next.range().start];
        if !gap.trim().is_empty() { return None; }
        let first = container.first_child()?.range().start..container.last_child()?.range().end;
        let second = next.first_child()?.range().start..next.last_child()?.range().end;
        let mut output = source.to_owned();
        if tag == "section" && nested(container) && !nested(next) {
            let close = source[first.end..container.range().end].to_owned();
            let leaf = source[next.range()].to_owned();
            output.replace_range(first.end..next.range().end, &format!("{gap}{leaf}{close}"));
        } else {
            if next.attributes().len() != 0 || nested(container) != nested(next)
                || next.children().any(|v| matches!(v.tag_name().name(), "annotation" | "epigraph")
                    || v.has_tag_name((NS, "title")) && (tag != "section" || nested(container)))
                || next.first_element_child().is_some_and(|v| v.has_tag_name((NS, "image")))
                || tag == "stanza" && next.children().any(|n| n.has_tag_name((NS, "subtitle"))) { return None; }
            let mut edits = vec![(first.end..second.start, "\n".to_owned())];
            if tag == "cite" {
                for author in container.children().filter(|n| n.has_tag_name((NS, "text-author"))) {
                    let mut rich = Rich::read(author, source);
                    rich.rename("p");
                    edits.push((author.range(), rich.xml()));
                }
            }
            if let Some(title) = next.children().find(|n| n.has_tag_name((NS, "title"))) {
                if title.attributes().len() != 0 || title.children().any(|p| p.is_element()
                    && !matches!(p.tag_name().name(), "p" | "empty-line")) { return None; }
                let mut value = String::new();
                for item in title.children() {
                    if item.has_tag_name((NS, "p")) {
                        let mut rich = Rich::read(item, source);
                        rich.rename("subtitle");
                        value.push_str(&rich.xml());
                    } else { value.push_str(&source[item.range()]); }
                }
                edits.push((title.range(), value));
            }
            drop(doc);
            edits.sort_by_key(|(range, _)| range.start);
            for (range, value) in edits.into_iter().rev() { output.replace_range(range, &value); }
        }
        roxmltree::Document::parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

fn list_marker_range(text: &str) -> Option<std::ops::Range<usize>> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let captures = RE.get_or_init(|| regex::Regex::new(r"^\s*(?:([•●○▪■□◦‣►◆◇✓])\s*|([-–—]|\d+(?:\.\d+)*[.)]|\(\d+\)|[IVXLCDM]+[.)]|\([IVXLCDM]+\)|[A-Za-zА-Яа-яЁё][.)]|\([A-Za-zА-Яа-яЁё]\))\s+)\S").unwrap()).captures(text)?;
    captures.get(1).or_else(|| captures.get(2)).map(|m| m.range())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_marker_count(xml: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let items = blocks.iter().enumerate().filter(|(_, b)| b.kind == "Текст"
            && matches!(b.parent.as_str(), "section" | "body") && b.rich.id_value().is_none())
            .filter_map(|(index, b)| list_marker_range(&b.rich.text).map(|range|
                serde_json::json!({"index":index,"marker":&b.rich.text[range],"text":b.rich.text.chars().take(180).collect::<String>()})))
            .collect::<Vec<_>>();
        CString::new(serde_json::json!({"count":items.len(),"items":items}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_replace_markers(xml: *const std::ffi::c_char, replacement: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || replacement.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let replacement = CStr::from_ptr(replacement).to_str().ok()?;
        if replacement.chars().count() != 1 || replacement.chars().any(char::is_whitespace) { return None; }
        let blocks = parse(&source).ok()?;
        let mut changed = 0usize;
        for block in blocks.iter().rev().filter(|b| b.kind == "Текст"
            && matches!(b.parent.as_str(), "section" | "body") && b.rich.id_value().is_none()) {
            let Some(range) = list_marker_range(&block.rich.text) else { continue; };
            let mut rich = block.rich.clone();
            let start = rich.text[..range.start].chars().count();
            let end = rich.text[..range.end].chars().count();
            rich.delete_char_range(start..end);
            rich.insert_text(replacement, start);
            source.replace_range(block.range.clone(), &rich.xml());
            changed += 1;
        }
        if changed == 0 { return None; }
        parse(&source).ok()?;
        CString::new(serde_json::json!({"xml":source,"changed":changed}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_process_markers(
    xml: *const std::ffi::c_char,
    replacement: *const std::ffi::c_char,
    remove_empty_before: bool,
) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    use std::ops::Range;
    if xml.is_null() || replacement.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let replacement = CStr::from_ptr(replacement).to_str().ok()?;
        if replacement.chars().count() != 1 || replacement.chars().any(char::is_whitespace) { return None; }
        let blocks = parse(source).ok()?;
        let document = roxmltree::Document::parse(source).ok()?;
        let nodes: std::collections::HashMap<_, _> = document.descendants()
            .filter(|node| node.is_element()).map(|node| (node.range().start, node)).collect();
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        let mut changed = 0usize;
        let mut removed = 0usize;
        for (index, block) in blocks.iter().enumerate() {
            if block.kind != "Текст" || !matches!(block.parent.as_str(), "section" | "body") || block.rich.id_value().is_some() { continue; }
            let Some(range) = list_marker_range(&block.rich.text) else { continue; };
            let mut rich = block.rich.clone();
            let start = rich.text[..range.start].chars().count();
            let end = rich.text[..range.end].chars().count();
            if &rich.text[range.clone()] != replacement {
                rich.delete_char_range(start..end);
                rich.insert_text(replacement, start);
                edits.push((block.range.clone(), rich.xml()));
                changed += 1;
            }
            if remove_empty_before {
                let mut node = *nodes.get(&block.range.start)?;
                for previous in blocks[..index].iter().rev() {
                    let Some(prev_node) = node.prev_siblings().skip(1)
                        .find(|candidate| !candidate.is_text() || !candidate.text().unwrap_or("").trim().is_empty()) else { break; };
                    if prev_node.range() != previous.range { break; }
                    let empty = previous.kind == "Интервал"
                        || previous.kind == "Текст" && previous.rich.marks.is_empty()
                            && previous.rich.text.trim_matches(|ch: char| ch.is_whitespace() || matches!(ch, '\u{200b}' | '\u{feff}')).is_empty();
                    if !empty || previous.rich.id_value().is_some() { break; }
                    edits.push((previous.range.clone(), String::new()));
                    removed += 1;
                    node = prev_node;
                }
            }
        }
        if changed == 0 && removed == 0 { return None; }
        edits.sort_by(|left, right| right.0.start.cmp(&left.0.start));
        let mut output = source.to_owned();
        for (range, replacement) in edits { output.replace_range(range, &replacement); }
        parse(&output).ok()?;
        CString::new(serde_json::json!({"xml":output,"changed":changed,"removed":removed}).to_string()).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_move_section(xml: *const std::ffi::c_char, block_index: usize, inward: bool) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let source = CStr::from_ptr(xml).to_str().ok()?;
        let blocks = parse(source).ok()?;
        let section_id = *blocks.get(block_index)?.sections.last()?;
        let doc = roxmltree::Document::parse(source).ok()?;
        let section = doc.descendants().find(|n| n.has_tag_name((NS, "section")) && n.id().get() as usize == section_id)?;
        let range = section.range();
        let moving = source[range.clone()].to_owned();
        let (mut output, at) = if inward {
            let target = section.prev_siblings().find(|n| n.has_tag_name((NS, "section")))?;
            let raw = &source[target.range()];
            let at = target.range().start + raw.rfind("</")?;
            (source.to_owned(), at)
        } else {
            let parent = section.parent_element()?;
            if !parent.has_tag_name((NS, "section")) { return None; }
            let at = parent.range().end.checked_sub(range.len())?;
            (source.to_owned(), at)
        };
        output.replace_range(range, "");
        output.insert_str(at, &moving);
        parse(&output).ok()?;
        CString::new(output).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_update(xml: *const std::ffi::c_char, text: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    use std::ffi::{CStr, CString};
    if xml.is_null() || text.is_null() { return std::ptr::null_mut(); }
    let result = std::panic::catch_unwind(|| {
        let mut source = CStr::from_ptr(xml).to_str().ok()?.to_owned();
        let edited = CStr::from_ptr(text).to_str().ok()?;
        let mut blocks = parse(&source).ok()?;
        let lines = edited.split('\n').collect::<Vec<_>>();
        if lines.len() != blocks.len() {
            // Align old FB2 blocks with edited lines. This lets Enter and
            // Backspace create/remove ordinary paragraphs while protecting
            // section headings, tables, and other structural elements.
            if lines.len().checked_add(blocks.len())? > 2_000_000
                || lines.len().checked_mul(blocks.len())? > 2_000_000 { return None; }
            let old = blocks.iter().map(rendered_line).collect::<Vec<_>>();
            let n = old.len();
            let m = lines.len();
            let width = m + 1;
            let mut cost = vec![0u32; (n + 1) * (m + 1)];
            for i in 0..=n { cost[i * width] = i as u32; }
            for j in 0..=m { cost[j] = j as u32; }
            for i in 1..=n {
                for j in 1..=m {
                    let sub = cost[(i - 1) * width + j - 1] + if old[i - 1].as_str() == lines[j - 1] { 0 } else { 1 };
                    let del = cost[(i - 1) * width + j] + 1;
                    let ins = cost[i * width + j - 1] + 1;
                    cost[i * width + j] = sub.min(del).min(ins);
                }
            }
            let mut new_to_old = vec![None; m];
            let mut old_used = vec![false; n];
            let (mut i, mut j) = (n, m);
            while i > 0 || j > 0 {
                if i > 0 && j > 0 {
                    let sub = cost[(i - 1) * width + j - 1] + if old[i - 1].as_str() == lines[j - 1] { 0 } else { 1 };
                    if cost[i * width + j] == sub {
                        new_to_old[j - 1] = Some(i - 1);
                        old_used[i - 1] = true;
                        i -= 1; j -= 1; continue;
                    }
                }
                if i > 0 && cost[i * width + j] == cost[(i - 1) * width + j] + 1 {
                    i -= 1;
                } else if j > 0 {
                    j -= 1;
                } else { return None; }
            }
            let can_edit_structure = |b: &Block| {
                !b.heading && b.table.is_none() && matches!(b.parent.as_str(), "section" | "cite" | "epigraph")
                    && (b.rich.close.ends_with("</p>") || b.kind == "Интервал")
            };
            let mut edits: Vec<(std::ops::Range<usize>, String, usize)> = Vec::new();
            for (old_index, block) in blocks.iter().enumerate() {
                if !old_used[old_index] {
                    if !can_edit_structure(block) { return None; }
                    edits.push((block.range.clone(), String::new(), 0));
                }
            }
            for new_index in 0..m {
                if new_to_old[new_index].is_some() { continue; }
                let before = new_to_old[..new_index].iter().rev().flatten().copied().find(|&k| can_edit_structure(&blocks[k]));
                let after = new_to_old[new_index + 1..].iter().flatten().copied().find(|&k| can_edit_structure(&blocks[k]));
                let template = before.or(after)?;
                let at = if let Some(k) = before { blocks[k].range.end } else { blocks[template].range.start };
                let value = lines[new_index].trim_end_matches('\r')
                    .replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                edits.push((at..at, format!("<p>{value}</p>"), new_index + 1));
            }
            edits.sort_by(|a, b| b.0.start.cmp(&a.0.start).then_with(|| b.2.cmp(&a.2)));
            for (range, value, _) in edits { source.replace_range(range, &value); }
            blocks = parse(&source).ok()?;
            if blocks.len() != m { return None; }
        }
        for (block, line) in blocks.iter_mut().zip(lines) {
            let mut value = line.trim_end_matches('\r').to_owned();
            if let Some(placeholder) = placeholder_line(block) {
                if placeholder != value && !(block.kind == "Рисунок" && value == "\u{fffc}") { return None; }
                continue;
            }
            let inline_image_count = block.rich.marks.iter()
                .filter(|mark| mark.tag == "image" && mark.span.is_empty() && mark.close.is_empty()).count();
            if inline_image_count > 0 {
                if value.chars().filter(|ch| *ch == '\u{fffc}').count() != inline_image_count { return None; }
                value = value.replace('\u{fffc}', "");
            }
            if block.rich.text != value {
                let old = block.rich.text.chars().collect::<Vec<_>>();
                let new = value.chars().collect::<Vec<_>>();
                let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
                let suffix = old[prefix..].iter().rev().zip(new[prefix..].iter().rev())
                    .take_while(|(a, b)| a == b).count();
                block.rich.delete_char_range(prefix..old.len() - suffix);
                block.rich.insert_text(&new[prefix..new.len() - suffix].iter().collect::<String>(), prefix);
            }
        }
        sync(&mut source, &mut blocks);
        CString::new(source).ok().map(CString::into_raw)
    });
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn fb2_rust_string_free(value: *mut std::ffi::c_char) {
    if !value.is_null() { drop(std::ffi::CString::from_raw(value)); }
}

impl Rich {
    pub fn id_value(&self) -> Option<String> {
        self.attr("id")
            .and_then(|r| self.open[r].split(['\'', '"']).nth(1).map(str::to_owned))
    }
    fn attr(&self, key: &str) -> Option<Range<usize>> {
        let bytes = self.open.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let name = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
                i += 1;
            }
            let found = &self.open[name..i] == key;
            if start == 0 {
                continue;
            }
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if bytes.get(i) != Some(&b'=') {
                break;
            }
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let q = *bytes.get(i)?;
            i += 1;
            while i < bytes.len() && bytes[i] != q {
                i += 1;
            }
            i += 1;
            if found {
                return Some(start..i);
            }
        }
        None
    }
    pub fn span(&self, key: &str) -> usize {
        self.attr(key)
            .and_then(|r| {
                self.open[r]
                    .split(['\'', '"'])
                    .nth(1)?
                    .parse::<usize>()
                    .ok()
            })
            .unwrap_or(1)
            .clamp(1, 256)
    }
    pub fn set(&mut self, key: &str, val: &str) {
        if let Some(range) = self.attr(key) {
            self.open.replace_range(range, "");
        }
        if !val.is_empty() {
            self.open
                .insert_str(self.open.len() - 1, &format!(" {key}=\"{val}\""));
        }
    }
    pub fn join(&mut self, other: Rich) {
        if !self.text.is_empty() && !other.text.is_empty() {
            self.text.push(' ');
        }
        self.append_inline(other);
    }
    pub fn append_inline(&mut self, other: Rich) {
        let start = self.text.len();
        self.text.push_str(&other.text);
        self.marks.extend(other.marks.into_iter().map(|mut m| {
            m.span.start += start;
            m.span.end += start;
            m
        }));
    }
}
impl Table {
    pub fn positions(&self) -> Vec<Vec<usize>> {
        let mut occupied = vec![];
        self.rows
            .iter()
            .enumerate()
            .map(|(y, row)| {
                let mut x = 0;
                row.cells
                    .iter()
                    .map(|c| {
                        while occupied.get(x).is_some_and(|&e| e > y) {
                            x += 1;
                        }
                        let pos = x;
                        x += c.span("colspan");
                        if occupied.len() < x {
                            occupied.resize(x, 0);
                        }
                        occupied[pos..x].fill(y + c.span("rowspan"));
                        pos
                    })
                    .collect()
            })
            .collect()
    }
    pub fn action(&mut self, y: usize, x: usize, cmd: &str) -> Result<(), String> {
        let Some(c) = self.rows.get(y).and_then(|r| r.cells.get(x)) else {
            return Err("Выберите ячейку".into());
        };
        let pos = self.positions();
        let left = pos[y][x];
        let w = c.span("colspan");
        let h = c.span("rowspan");
        let blank = self.blank("td");
        let cols = self.rows[y].cells.len();
        let bad = "У соседней ячейки другой размер или есть ID";
        match cmd {
            "Шапка" => {
                let name = if c.close.ends_with("th>") { "td" } else { "th" };
                self.rows[y].cells[x].rename(name);
            }
            "Слева" | "Справа" | "По центру" => self.rows[y].cells[x].set(
                "align",
                match cmd {
                    "Слева" => "left",
                    "Справа" => "right",
                    _ => "center",
                },
            ),
            "Разделить" => {
                if y + h > self.rows.len() || w * h > 4096 {
                    return Err("Проверьте размер ячейки".into());
                }
                let c = &mut self.rows[y].cells[x];
                c.set("colspan", "");
                c.set("rowspan", "");
                for j in 0..h {
                    let at = pos[y + j].partition_point(|&p| p <= left);
                    for _ in (if j == 0 { 1 } else { 0 })..w {
                        self.rows[y + j].cells.insert(at, blank.clone());
                    }
                }
            }
            "Вправо" if x + 1 < cols => {
                let right = &self.rows[y].cells[x + 1];
                let width = w + right.span("colspan");
                if pos[y][x + 1] != left + w
                    || right.attr("id").is_some()
                    || h != right.span("rowspan")
                    || width > 256
                {
                    return Err(bad.into());
                }
                let right = self.rows[y].cells.remove(x + 1);
                let c = &mut self.rows[y].cells[x];
                c.join(right);
                c.set("colspan", &width.to_string());
            }
            "Вниз" if y + h < self.rows.len() && self.rows[y + h].cells.len() > 1 => {
                let j = pos[y + h].iter().position(|&n| n == left).ok_or(bad)?;
                let lower = &self.rows[y + h].cells[j];
                let height = h + lower.span("rowspan");
                if lower.attr("id").is_some() || w != lower.span("colspan") || height > 256 {
                    return Err(bad.into());
                }
                let lower = self.rows[y + h].cells.remove(j);
                let c = &mut self.rows[y].cells[x];
                c.join(lower);
                c.set("rowspan", &height.to_string());
            }
            _ if !self.rectangular() => {
                return Err(
                    "Перед изменением числа строк или столбцов разделите объединённые ячейки"
                        .into(),
                )
            }
            "Строка выше" => self.rows.insert(y, self.row(cols)),
            "Столбец слева" => {
                for row in &mut self.rows {
                    row.cells.insert(x, blank.clone());
                }
            }
            "+ Строка" => self.rows.insert(y + 1, self.row(cols)),
            "+ Столбец" => {
                for row in &mut self.rows {
                    row.cells.insert(x + 1, blank.clone());
                }
            }
            "− Строка" if self.rows.len() > 1 => {
                self.rows.remove(y);
            }
            "− Столбец" if cols > 1 => {
                for row in &mut self.rows {
                    row.cells.remove(x);
                }
            }
            _ => return Err("Операция недоступна на этой границе таблицы".into()),
        }
        Ok(())
    }
}

#[test]
fn preserve() {
    let mut xml = include_str!("../Макет.fb2").to_string();
    let original = xml.clone();
    let mut blocks = parse(&xml).unwrap();
    sync(&mut xml, &mut blocks);
    assert_eq!(xml, original);
    let b = blocks
        .iter_mut()
        .find(|b| b.rich.text.starts_with("Берег"))
        .unwrap();
    let r = &mut b.rich;
    let a = r.text.find("реки").unwrap();
    r.format(0..a + 4, "strong");
    r.insert_text(" & < >", 0);
    sync(&mut xml, &mut blocks);
    assert!(xml.contains("&amp; &lt; &gt;"));
    assert!(xml.contains("l:href=\"#river\""));
    check::validate(&xml).unwrap();
    let mut blocks = parse(&xml).unwrap();
    let t = blocks.iter_mut().find_map(|b| b.table.as_mut()).unwrap();
    t.rows[1].cells[0].insert_text("Север ", 0);
    t.changed = true;
    sync(&mut xml, &mut blocks);
    assert!(xml.contains("Север "));
    check::validate(&xml).unwrap();
}

#[test]
fn replace_selected() {
    let mut xml = include_str!("../Пример.fb2").to_string();
    let mut blocks = parse(&xml).unwrap();
    let r = &mut blocks.last_mut().unwrap().rich;
    r.delete_char_range(0..r.text.chars().count());
    r.insert_text("Новый текст", 0);
    sync(&mut xml, &mut blocks);
    assert!(xml.contains("<emphasis>Новый текст</emphasis>"));
}

impl Rich {
    pub fn is_note(&self, r: Range<usize>) -> bool {
        self.marks.iter().any(|m| {
            if m.tag != "a" || m.span.start > r.start || m.span.end < r.end {
                return false;
            }
            let link = Rich {
                open: m.open.clone(),
                ..Default::default()
            };
            link.attr("type")
                .is_some_and(|a| link.open[a].split(['\'', '"']).nth(1) == Some("note"))
        })
    }
    pub fn href(&self, r: Range<usize>) -> Option<String> {
        let m = self
            .marks
            .iter()
            .find(|m| m.tag == "a" && m.span.start <= r.start && m.span.end >= r.end)?;
        let (_, s) = m.open.split_once(":href")?;
        let s = s.trim_start().strip_prefix('=')?.trim_start();
        let q = s.chars().next()?;
        Some(
            s[1..]
                .split(q)
                .next()?
                .replace("&quot;", "\"")
                .replace("&amp;", "&"),
        )
    }
    pub fn link(&mut self, mut r: Range<usize>, url: &str) -> Result<(), String> {
        if let Some(m) = self
            .marks
            .iter()
            .find(|m| m.tag == "a" && m.span.start <= r.start && m.span.end >= r.end)
        {
            r = m.span.clone();
        }
        if r.is_empty() || r.end > self.text.len() {
            return Err("Выделите текст ссылки".into());
        }
        self.marks
            .retain(|m| m.tag != "a" || m.span.end <= r.start || m.span.start >= r.end);
        if !url.is_empty() {
            let q = format!("{}a", self.prefix);
            let u = esc(url).replace('"', "&quot;");
            self.marks.insert(
                0,
                Mark {
                    tag: "a".into(),
                    span: r,
                    open: format!(
                        "<{q} xmlns:fbx=\"http://www.w3.org/1999/xlink\" fbx:href=\"{u}\">"
                    ),
                    close: format!("</{q}>"),
                },
            );
        }
        self.changed = true;
        Ok(())
    }
}
impl Table {
    pub fn group(
        &mut self,
        a: (usize, usize),
        b: (usize, usize),
        split: bool,
    ) -> Result<(), String> {
        let pos = self.positions();
        let x = |c: (usize, usize)| {
            pos.get(c.0)
                .and_then(|v| v.get(c.1))
                .copied()
                .ok_or("Повторите выделение")
        };
        let (ax, bx) = (x(a)?, x(b)?);
        let (top, bottom, left, right) = (a.0.min(b.0), a.0.max(b.0), ax.min(bx), ax.max(bx));
        if split {
            for y in (top..=bottom).rev() {
                for j in (0..pos[y].len()).rev() {
                    if (left..=right).contains(&pos[y][j]) {
                        self.action(y, j, "Разделить")?;
                    }
                }
            }
            return Ok(());
        }
        if !self.rectangular() {
            return Err("Сначала разделите объединённые ячейки".into());
        }
        if left == right && top == bottom {
            return Err("Выделите прямоугольник мышью или с Shift".into());
        }
        if right - left >= 256 || bottom - top >= 256 {
            return Err("Слишком большой диапазон".into());
        }
        if top != bottom && right - left + 1 == self.rows[top].cells.len() {
            return Err("В каждой строке FB2 должна оставаться хотя бы одна ячейка".into());
        }
        let mut merged = self.rows[top].cells[left].clone();
        for y in top..=bottom {
            for j in left..=right {
                if (y, j) == (top, left) {
                    continue;
                }
                let c = &self.rows[y].cells[j];
                if c.attr("id").is_some() {
                    return Err("У одной из ячеек есть ID".into());
                }
                merged.join(c.clone());
            }
        }
        if right > left {
            merged.set("colspan", &(right - left + 1).to_string())
        }
        if bottom > top {
            merged.set("rowspan", &(bottom - top + 1).to_string())
        }
        for y in top..=bottom {
            self.rows[y].cells.drain(left..=right);
        }
        self.rows[top].cells.insert(left, merged);
        Ok(())
    }
}

impl Table {
    pub fn style_range(
        &mut self,
        a: (usize, usize),
        b: (usize, usize),
        cmd: &str,
    ) -> Result<(), String> {
        let p = self.positions();
        let col = |(y, x): (usize, usize)| {
            p.get(y)
                .and_then(|row| row.get(x))
                .copied()
                .ok_or("Выберите ячейки ещё раз")
        };
        let (ax, bx) = (col(a)?, col(b)?);
        let header = !self.rows[b.0].cells[b.1].close.ends_with("th>");
        for y in a.0.min(b.0)..=a.0.max(b.0) {
            for (j, c) in self.rows[y].cells.iter_mut().enumerate() {
                if !(ax.min(bx)..=ax.max(bx)).contains(&p[y][j]) {
                    continue;
                }
                match cmd {
                    "Шапка" => c.rename(if header { "th" } else { "td" }),
                    "Слева" => c.set("align", "left"),
                    "Справа" => c.set("align", "right"),
                    "По центру" => c.set("align", "center"),
                    "Сверху" => c.set("valign", "top"),
                    "Посередине" => c.set("valign", "middle"),
                    "Снизу" => c.set("valign", "bottom"),
                    _ => return Err("Недоступная команда".into()),
                }
            }
        }
        Ok(())
    }
}

impl Rich {
    pub fn inline_image(&mut self, at: usize, tag: String) -> Result<(), String> {
        if !self.text.is_char_boundary(at) {
            return Err("Неверная позиция курсора".into());
        }
        self.marks.push(Mark {
            tag: "image".into(),
            span: at..at,
            open: tag,
            close: String::new(),
        });
        self.changed = true;
        Ok(())
    }
    pub fn note(&mut self) {
        if let Some(m) = self.marks.first_mut().filter(|m| m.tag == "a") {
            m.open = m.open.replacen(" xmlns:", " type=\"note\" xmlns:", 1);
        }
    }
}
