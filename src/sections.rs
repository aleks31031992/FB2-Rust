use super::*;
use roxmltree::{Document, Node};
use std::ops::Range;

fn fragment(r: &Rich, range: Range<usize>, title: bool) -> String {
    let mut part = r.clone();
    if range.start > 0 {
        part.set("id", "");
    }
    if title {
        part.rename("p");
    }
    let start = r.text[..range.start].chars().count();
    let end = r.text[..range.end].chars().count();
    part.delete_char_range(end..r.text.chars().count());
    part.delete_char_range(0..start);
    part.xml()
}

impl Editor {
    pub fn split_container(&mut self) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let ((mut i, mut a), (mut j, mut b)) = self.span_bounds().unwrap_or((
            (self.sel.index, self.sel.range.start),
            (self.sel.index, self.sel.range.end),
        ));
        let selected = i != j || a != b;
        if i < j && b == 0 {
            j -= 1;
            b = self.blocks[j].rich.text.len();
        }
        if i < j && a == self.blocks[i].rich.text.len() {
            i += 1;
            a = 0;
        }
        let blocks = self.blocks.get(i..=j).ok_or("Нет выделения")?;
        let first = &blocks[0];
        let last = blocks.last().unwrap();
        let d = Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let node = |block: &Block| {
            d.descendants()
                .find(|n| n.is_element() && n.range() == block.range)
                .ok_or("Не найден абзац")
        };
        let left = node(first)?;
        let right = node(last)?;
        let parent = left.parent_element().ok_or("Нет секции")?;
        let kind = parent.tag_name().name();
        let stanza = kind == "stanza";
        if (!stanza && kind != "section")
            || right.parent_element() != Some(parent)
            || blocks.iter().any(|v| {
                v.parent != kind || !matches!(v.kind.as_str(), "Текст" | "Стих" | "Интервал")
            })
            || blocks
                .windows(2)
                .any(|w| !self.xml[w[0].range.end..w[1].range.start].trim().is_empty())
        {
            return Err("Выберите абзацы одной секции или строки одной строфы".into());
        }
        if !first.rich.text.is_char_boundary(a)
            || !last.rich.text.is_char_boundary(b)
            || (i == j && a > b)
        {
            return Err("Проверьте границы выделения".into());
        }
        let content = |n: Node| {
            n.is_element()
                && !matches!(
                    n.tag_name().name(),
                    "title" | "annotation" | "epigraph" | "image"
                )
        };
        let before = left.prev_siblings().skip(1).any(content);
        if a == 0 && !before && (!selected || left.prev_sibling_element().is_none()) {
            return Err("Это уже начало блока".into());
        }
        let start = parent.range().start;
        let mut open = self.xml[start..parent.first_child().unwrap().range().start].to_owned();
        if let Some(id) = parent.attribute_node("id") {
            open.replace_range(id.range().start - start..id.range().end - start, "");
        }
        let q = open[1..]
            .split(|c: char| c.is_whitespace() || c == '>')
            .next()
            .unwrap();
        let prefix = q.strip_suffix(kind).unwrap();
        let blank = if stanza {
            format!("<{prefix}v/>")
        } else {
            format!("<{prefix}empty-line/>")
        };
        let mut heading = String::new();
        for (k, v) in blocks.iter().enumerate() {
            let from = if k == 0 { a } else { 0 };
            let to = if i + k == j { b } else { v.rich.text.len() };
            let partial = (selected || from > 0) && (from > 0 || to < v.rich.text.len());
            if partial
                && (v.rich.marks.iter().any(|m| m.span.is_empty())
                    || d.descendants().any(|n| {
                        n.range().start > v.range.start
                            && n.range().end <= v.range.end
                            && n.attribute("id").is_some()
                    }))
            {
                return Err(
                    "Разрыв затрагивает вложенный объект или ID. Выделите абзац целиком".into(),
                );
            }
            if selected {
                if !partial && !stanza {
                    heading.push_str(&self.xml[v.range.clone()]);
                } else if from < to {
                    heading.push_str(&fragment(&v.rich, from..to, true));
                }
            }
        }
        if selected && heading.is_empty() {
            return Err("Выделите текст заголовка".into());
        }
        let lead = if a > 0 {
            fragment(&first.rich, 0..a, false)
        } else if !before {
            blank.clone()
        } else {
            String::new()
        };
        let tail = if !selected && b == 0 {
            self.xml[last.range.clone()].to_owned()
        } else if b < last.rich.text.len() {
            fragment(&last.rich, b..last.rich.text.len(), false)
        } else if !right.next_siblings().skip(1).any(content) {
            blank
        } else {
            String::new()
        };
        let title = if selected {
            format!("<{prefix}title>{heading}</{prefix}title>")
        } else {
            String::new()
        };
        let mut xml = self.xml.clone();
        xml.replace_range(
            first.range.start..last.range.end,
            &format!("{lead}</{q}>\n{open}{title}{tail}"),
        );
        self.commit(xml)?;
        self.sel.index = i + usize::from(!lead.is_empty());
        self.go = true;
        Ok(())
    }
}

// Promote the child sections without dropping the outer title, language or link target.
pub fn unwrap_section(xml: &str, node: Node) -> Result<String, String> {
    let mut ancestors = node.ancestors().filter(|n| n.has_tag_name("section"));
    let current = ancestors.next().ok_or("Выберите секцию")?;
    let outer = if current.children().any(|c| c.has_tag_name("section")) {
        current
    } else {
        ancestors.next().ok_or("Нет вложенных секций")?
    };
    let children: Vec<_> = outer
        .children()
        .filter(|n| n.has_tag_name("section"))
        .collect();
    let first = children.first().ok_or("В секции нет вложенных разделов")?;
    let container = outer.parent_element().ok_or("Нет родителя")?;
    if outer
        .namespaces()
        .any(|ns| container.lookup_namespace_uri(ns.name()) != Some(ns.uri()))
    {
        return Err("Сначала перенесите локальные пространства имён XML".into());
    }
    let mut edits = vec![];
    let mut header = String::new();
    for child in outer
        .children()
        .filter(|c| c.is_element() && !c.has_tag_name("section"))
    {
        if !matches!(
            child.tag_name().name(),
            "title" | "annotation" | "epigraph" | "image"
        ) || first.children().any(|n| {
            n.is_element()
                && matches!(
                    n.tag_name().name(),
                    "title" | "annotation" | "epigraph" | "image"
                )
        }) {
            return Err("Перенесите вводные блоки вручную, чтобы сохранить их порядок".into());
        }
        header.push_str(&xml[child.range()]);
        edits.push((child.range(), String::new()));
    }
    if !header.is_empty() {
        let pos = first
            .first_child()
            .ok_or("Пустая дочерняя секция")?
            .range()
            .start;
        edits.push((pos..pos, header));
    }
    for (i, c) in children.iter().enumerate() {
        let mut attrs = String::new();
        for attr in outer.attributes() {
            match (attr.namespace(), attr.name()) {
                (None, "id") if i != 0 => continue,
                (None, "id") if c.attribute("id").is_some() => {
                    return Err("У первой секции уже есть ID".into())
                }
                (None, "id") => {}
                (Some("http://www.w3.org/XML/1998/namespace"), "lang") => {
                    if c.attribute(("http://www.w3.org/XML/1998/namespace", "lang"))
                        .is_some()
                    {
                        continue;
                    }
                }
                _ => return Err("Невозможно безопасно перенести атрибут внешней секции".into()),
            }
            attrs.push(' ');
            attrs.push_str(&xml[attr.range()]);
        }
        if !attrs.is_empty() {
            let pos = c.range().start
                + xml[c.range()]
                    .find(|v: char| v.is_whitespace() || matches!(v, '/' | '>'))
                    .ok_or("Нет открывающего тега")?;
            edits.push((pos..pos, attrs));
        }
    }
    edits.push((
        outer.range().start..outer.first_child().unwrap().range().start,
        String::new(),
    ));
    edits.push((
        outer.last_child().unwrap().range().end..outer.range().end,
        String::new(),
    ));
    edits.sort_by_key(|v| v.0.start);
    let mut result = xml.to_owned();
    for (range, value) in edits.into_iter().rev() {
        result.replace_range(range, &value);
    }
    Ok(result)
}

#[test]
fn split_and_promote() {
    let mut e = Editor::default();
    e.new_book();
    e.commit(e.xml.replace(
        "<p></p>",
        r#"<p id="a"><strong>До Глава После</strong></p>"#,
    ))
    .unwrap();
    let old = e.xml.clone();
    e.sel.index = 1;
    e.sel.range = "До ".len().."До Глава".len();
    e.split_container().unwrap();
    assert!(e
        .xml
        .contains("<title><p><strong>Глава</strong></p></title><p><strong> После</strong></p>"));
    assert_eq!(e.xml.matches("id=\"a\"").count(), 1);
    check::validate(&e.xml).unwrap();
    e.rollback(false);
    assert_eq!(e.xml, old);
    e.commit(old.replace(
        "<p id=\"a\"><strong>До Глава После</strong></p>",
        "<poem><stanza><v>До</v><v>После</v></stanza></poem>",
    ))
    .unwrap();
    e.sel.index = 2;
    e.split_container().unwrap();
    assert_eq!(e.xml.matches("<stanza>").count(), 2);
    check::validate(&e.xml).unwrap();
    e.commit(
        old.replace("<section>", "<section id='outer' xml:lang='ru'>")
            .replace("<p id=\"a\">", "<section><p id=\"a\">")
            .replace(
                "</strong></p>",
                "</strong></p></section><section><p>Б</p></section>",
            ),
    )
    .unwrap();
    e.command("Убрать внешний").unwrap();
    assert_eq!(e.xml.matches("xml:lang='ru'").count(), 2);
    assert_eq!(e.xml.matches("id='outer'").count(), 1);
    assert!(e.xml.contains("<title><p>Глава 1</p></title><p id=\"a\">"));
    check::validate(&e.xml).unwrap();
}

#[test]
fn conflicting_wrapper_is_not_removed() {
    let mut e = Editor::default();
    e.new_book();
    let x = e.xml.replace(
        "<p></p>",
        "<section><title><p>Дочерняя</p></title><p>Текст</p></section>",
    );
    e.commit(x.clone()).unwrap();
    let n = e.undo.len();
    assert!(e.command("Убрать внешний").is_err());
    assert_eq!(e.xml, x);
    assert_eq!(e.undo.len(), n);
}
// Change just the element name. Keep the original attributes, comments and inline XML.
fn verse_tag(raw: &str, old: &str, new: &str) -> Result<String, String> {
    let end = raw
        .find(|c: char| c.is_whitespace() || matches!(c, '/' | '>'))
        .ok_or("Нет имени абзаца")?;
    let name = &raw[1..end];
    let prefix = name.strip_suffix(old).ok_or("Неподходящий тип строки")?;
    if !prefix.is_empty() && !prefix.ends_with(':') {
        return Err("Выберите обычные абзацы".into());
    }
    let mut result = raw.to_owned();
    if !raw.ends_with("/>") {
        let close = raw.rfind("</").ok_or("Нет закрывающего тега")? + 2;
        result.replace_range(close..close + name.len(), &format!("{prefix}{new}"));
    }
    result.replace_range(1..end, &format!("{prefix}{new}"));
    Ok(result)
}

impl Editor {
    pub fn wrap_lines(&mut self, poem: bool) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let mut ranges = self
            .span_ranges()
            .unwrap_or_else(|| vec![(self.sel.index, self.sel.range.clone())]);
        if ranges.len() > 1 && ranges.iter().all(|(_, r)| r.is_empty()) {
            return Err("Выделите текст абзацев".into());
        }
        if ranges.len() > 1 && ranges.last().unwrap().1.end == 0 {
            ranges.pop();
        }
        if ranges.len() > 1
            && ranges[0].1.is_empty()
            && !self.blocks[ranges[0].0].rich.text.is_empty()
        {
            ranges.remove(0);
        }
        let start = ranges[0].0;
        let end = ranges.last().unwrap().0;
        let blocks = self.blocks.get(start..=end).ok_or("Выберите абзацы")?;
        let first = &blocks[0];
        let last = blocks.last().unwrap();
        let d = Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let node = d
            .descendants()
            .find(|n| n.is_element() && n.range() == first.range)
            .ok_or("Нет абзаца")?;
        let parent = node.parent_element().ok_or("Нет контейнера")?;
        if self.sel.cell.is_some()
            || !matches!(parent.tag_name().name(), "section" | "annotation")
                && !(poem && matches!(parent.tag_name().name(), "cite" | "epigraph"))
        {
            return Err("Выберите абзацы одной секции или аннотации. Стихи также можно вставить в цитату или эпиграф.".into());
        }
        let mut siblings = node.next_siblings().filter(|n| n.is_element());
        let p = parent
            .lookup_prefix("http://www.gribuser.ru/xml/fictionbook/2.0")
            .map_or(String::new(), |s| format!("{s}:"));
        let mut body = String::new();
        let mut before = String::new();
        let mut after = String::new();
        let mut prev = first.range.start;
        let mut verses = 0;
        let mut stanza = false;
        for ((_, range), block) in ranges.iter().zip(blocks) {
            let n = siblings
                .next()
                .ok_or("Выделение выходит за границы блока")?;
            if n.range() != block.range
                || n.tag_name().namespace() != parent.tag_name().namespace()
                || !matches!(n.tag_name().name(), "p" | "empty-line")
            {
                return Err("Выберите соседние абзацы без таблиц и других блоков".into());
            }
            body.push_str(&self.xml[prev..block.range.start]);
            prev = block.range.end;
            let raw = &self.xml[block.range.clone()];
            if poem && n.has_tag_name("empty-line") {
                if n.attributes().len() != 0 || n.has_children() {
                    return Err("У разделителя строф есть собственная разметка".into());
                }
                if stanza {
                    body.push_str(&format!("</{p}stanza>"));
                    stanza = false;
                } else {
                    return Err(
                        "Между строфами оставьте одну пустую строку. Начните выделение со стиха."
                            .into(),
                    );
                }
                continue;
            }
            let r = &block.rich;
            let partial = !range.is_empty() && (range.start != 0 || range.end != r.text.len());
            let mut line = raw.to_owned();
            if partial {
                if r.text.get(range.clone()).is_none()
                    || r.marks.iter().any(|m| m.span.is_empty())
                    || n.descendants()
                        .skip(1)
                        .any(|c| c.attribute("id").is_some() || c.is_comment() || c.is_pi())
                {
                    return Err("Выделите абзац целиком, чтобы сохранить вложенную разметку".into());
                }
                if range.start > 0 {
                    before = fragment(r, 0..range.start, false);
                }
                if range.end < r.text.len() {
                    after = fragment(r, range.end..r.text.len(), false);
                }
                line = fragment(r, range.clone(), false);
            }
            if poem {
                if !stanza {
                    body.push_str(&format!("<{p}stanza>"));
                    stanza = true;
                }
                body.push_str(&verse_tag(&line, "p", "v")?);
                verses += 1;
            } else {
                body.push_str(&line);
            }
        }
        let tag = if poem {
            if !stanza || verses == 0 {
                return Err("Закончите выделение строкой стихотворения".into());
            }
            body.push_str(&format!("</{p}stanza>"));
            "poem"
        } else {
            "cite"
        };
        let mut xml = self.xml.clone();
        let target = start + usize::from(!before.is_empty());
        xml.replace_range(
            first.range.start..last.range.end,
            &format!("{before}<{p}{tag}>{body}</{p}{tag}>{after}"),
        );
        self.commit(xml)?;
        self.sel.index = target;
        self.go = true;
        Ok(())
    }
}

fn plain_lines(xml: &str, group: Node, prefix: &str) -> Result<String, String> {
    let parent = group.parent_element().ok_or("Нет родителя")?;
    if group.attributes().len() != 0
        || group
            .namespaces()
            .any(|ns| parent.lookup_namespace_uri(ns.name()) != Some(ns.uri()))
    {
        return Err("У блока есть ID, атрибуты или локальные пространства имён. Сначала перенесите их в XML.".into());
    }
    let mut result = String::new();
    let mut stanza = false;
    for n in group.children() {
        let raw = &xml[n.range()];
        if !n.is_element() {
            result.push_str(raw);
            continue;
        }
        if n.tag_name().namespace() != group.tag_name().namespace() {
            return Err("В блоке есть нестандартная разметка".into());
        }
        match n.tag_name().name(){
            "stanza" if group.has_tag_name("poem")=>{
                if stanza{result.push_str(&format!("<{prefix}empty-line/>"));}
                result.push_str(&plain_lines(xml,n,prefix)?);
                stanza=true;
            }
            "v" if group.has_tag_name("stanza")=>result.push_str(&verse_tag(raw,"v","p")?),
            "text-author"=>result.push_str(&verse_tag(raw,"text-author","p")?),
            "p"|"empty-line"|"subtitle"|"poem"|"table"=>result.push_str(raw),
            _=>return Err("В блоке есть заголовок, дата или другая сложная разметка. Снятие оформления отменено.".into()),
        }
    }
    if result.trim().is_empty() {
        return Err("Блок пуст".into());
    }
    Ok(result)
}

impl Editor {
    pub fn to_paragraphs(&mut self) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let d = Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let current = self.blocks.get(self.sel.index).ok_or("Выберите абзац")?;
        let node = d
            .descendants()
            .find(|n| n.is_element() && n.range() == current.range)
            .ok_or("Нет абзаца")?;
        let group = node
            .ancestors()
            .find(|n| matches!(n.tag_name().name(), "poem" | "cite" | "epigraph"))
            .ok_or("Выберите стихотворение, цитату или эпиграф")?;
        if let Some(((a, _), (b, _))) = self.span_bounds() {
            if !group.range().contains(&self.blocks[a].range.start)
                || !group.range().contains(&self.blocks[b].range.start)
            {
                return Err("Выделите текст одного блока".into());
            }
        }
        let parent = group.parent_element().ok_or("Нет контейнера")?;
        if !matches!(
            parent.tag_name().name(),
            "section" | "annotation" | "cite" | "epigraph"
        ) || group.has_tag_name("epigraph")
            && group.next_siblings().skip(1).any(|n| {
                matches!(
                    n.tag_name().name(),
                    "epigraph" | "annotation" | "image" | "section"
                )
            })
        {
            return Err("В этом месте обычные абзацы нарушат структуру FB2".into());
        }
        let prefix = parent
            .lookup_prefix("http://www.gribuser.ru/xml/fictionbook/2.0")
            .map_or(String::new(), |p| format!("{p}:"));
        let plain = plain_lines(&self.xml, group, &prefix)?;
        let mut xml = self.xml.clone();
        let index = self
            .blocks
            .partition_point(|b| b.range.start < group.range().start);
        xml.replace_range(group.range(), &plain);
        self.commit(xml)?;
        self.sel.index = index;
        self.go = true;
        Ok(())
    }
}

#[test]
fn restore_verse_and_author() {
    let mut e = Editor::default();
    e.new_book();
    let poem = r#"<poem><stanza><v id="a">А</v></stanza><stanza><v>Б</v></stanza><text-author><emphasis>Автор</emphasis></text-author></poem>"#;
    let old = e.xml.replace("<p></p>", poem);
    e.commit(old.clone()).unwrap();
    e.sel.index = 1;
    e.command("Преобразовать в абзацы").unwrap();
    assert!(e
        .xml
        .contains(r#"<p id="a">А</p><empty-line/><p>Б</p><p><emphasis>Автор</emphasis></p>"#));
    check::validate(&e.xml).unwrap();
    e.rollback(false);
    assert_eq!(e.xml, old);
    let protected = old.replace("<poem>", r#"<poem id="keep">"#);
    e.commit(protected.clone()).unwrap();
    e.sel.index = 1;
    assert!(e.command("Преобразовать в абзацы").is_err());
    assert_eq!(e.xml, protected);
}
