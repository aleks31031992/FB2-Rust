use super::*;
use roxmltree::{Document, Node};
fn inner(n: Node) -> Result<std::ops::Range<usize>, String> {
    Ok(n.first_child().ok_or("Пустой элемент")?.range().start
        ..n.last_child().ok_or("Пустой элемент")?.range().end)
}
pub fn pair(s: &str, at: usize) -> Option<(usize, usize)> {
    let d = Document::parse(s).ok()?;
    let n = d
        .descendants()
        .filter(|n| n.is_element() && n.range().contains(&at))
        .last()?;
    let r = n.range();
    let close = r.start + s[r.clone()].rfind("</")?;
    Some((r.start, close))
}
impl Editor {
    pub fn command(&mut self, cmd: &str) -> Result<(), String> {
        if !self.code {
            sync(&mut self.xml, &mut self.blocks);
        }
        if cmd == "Ошибка" {
            self.report = check::validate(&self.xml).unwrap_or_else(|e| e);
            let at = self
                .report
                .lines()
                .find_map(|s| nav::diagnostic(s, &self.xml))
                .ok_or("Нет ошибок с указанной позицией")?;
            self.code = true;
            self.description = false;
            self.source = at..at;
            self.go = true;
            return Ok(());
        }
        if cmd == "Пара" {
            let (a, b) = pair(&self.xml, self.source.start).ok_or("Нет парного тега")?;
            let at = if self.source.start >= b { a } else { b };
            self.source = at..at;
            self.go = true;
            return Ok(());
        }
        let sel = self.sel.clone();
        let href = if cmd == "Переход" {
            self.selected().and_then(|r| r.href(sel.range.clone()))
        } else {
            None
        };
        let d = Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let q = d
            .root_element()
            .lookup_prefix("http://www.gribuser.ru/xml/fictionbook/2.0")
            .map_or(String::new(), |s| format!("{s}:"));
        let mut xml = self.xml.clone();
        let mut index = sel.index;
        if cmd == "Тело" {
            let at = d
                .root_element()
                .children()
                .filter(|n| n.has_tag_name("body"))
                .last()
                .ok_or("Нет тела книги")?
                .range()
                .end;
            xml.insert_str(at,&format!("\n<{q}body><{q}title><{q}p/></{q}title><{q}section><{q}p/></{q}section></{q}body>"));
            index = self.blocks.len();
        } else {
            let b = self.blocks.get(index).ok_or("Выберите абзац")?;
            let n = d
                .descendants()
                .find(|n| n.is_element() && n.range() == b.range)
                .ok_or("Нет блока")?;
            let container = || {
                n.ancestors()
                    .find(|a| {
                        matches!(
                            a.tag_name().name(),
                            "section" | "cite" | "stanza" | "epigraph" | "poem"
                        )
                    })
                    .ok_or("Выберите секцию, цитату или стихотворение")
            };
            match cmd {
                "Переход" => {
                    let target = if let Some(h) = href {
                        let id = h.strip_prefix('#').ok_or("Выберите внутреннюю ссылку")?;
                        d.descendants().find(|a| a.attribute("id") == Some(id))
                    } else {
                        let id = n
                            .ancestors()
                            .find_map(|a| a.attribute("id"))
                            .ok_or("Нет ссылки или ID")?;
                        let url = format!("#{id}");
                        d.descendants().find(|a| {
                            a.attribute(("http://www.w3.org/1999/xlink", "href")) == Some(&url)
                        })
                    }
                    .ok_or("Цель не найдена")?;
                    let at = target.range().start;
                    if let Some(j) = self.blocks.iter().position(|b| {
                        b.range.contains(&at) || target.range().contains(&b.range.start)
                    }) {
                        self.sel = book::Selection {
                            index: j,
                            ..Default::default()
                        };
                        if target.has_tag_name("a") {
                            let off = self.xml[..at].len();
                            let mut source = off..off;
                            nav::map(&self.xml, &self.blocks, &mut self.sel, &mut source, false);
                        }
                    } else {
                        self.code = true;
                        self.source = at..at;
                    }
                    self.go = true;
                    return Ok(());
                }
                "Добавить автора" => {
                    let a = n
                        .ancestors()
                        .find(|a| matches!(a.tag_name().name(), "cite" | "poem" | "epigraph"))
                        .ok_or("Выберите цитату, эпиграф или стихотворение")?;
                    let at = inner(a)?.end;
                    index = self.blocks.partition_point(|v| v.range.end <= at);
                    xml.insert_str(at, &format!("<{q}text-author/>"));
                }
                "Автор" => {
                    if !matches!(b.parent.as_str(), "cite" | "epigraph" | "poem")
                        || !n.has_tag_name("p")
                        || n.next_sibling_element().is_some()
                    {
                        return Err("Выберите последний абзац цитаты или эпиграфа".into());
                    }
                    if n.prev_sibling_element().is_none() {
                        return Err("Перед автором нужен текст".into());
                    }
                    let mut r = b.rich.clone();
                    r.rename("text-author");
                    xml.replace_range(n.range(), &r.xml());
                }
                "Клонировать" => {
                    let a = container()?;
                    let tag = a.tag_name().name();
                    let content = match tag {
                        "section" => format!("<{q}title><{q}p/></{q}title><{q}p/>"),
                        "poem" => {
                            format!("<{q}title><{q}p/></{q}title><{q}stanza><{q}v/></{q}stanza>")
                        }
                        "stanza" => format!("<{q}v/>"),
                        _ => format!("<{q}p/>"),
                    };
                    let lang = a
                        .attribute_node(("http://www.w3.org/XML/1998/namespace", "lang"))
                        .map_or(String::new(), |v| format!(" {}", &xml[v.range()]));
                    index = self
                        .blocks
                        .partition_point(|v| v.range.end <= a.range().end);
                    xml.insert_str(
                        a.range().end,
                        &format!("\n<{q}{tag}{lang}>{content}</{q}{tag}>"),
                    );
                }
                "Склеить" => {
                    let a = container()?;
                    let tag = a.tag_name().name();
                    let next = a
                        .next_sibling_element()
                        .filter(|v| {
                            v.has_tag_name(tag) && matches!(tag, "section" | "stanza" | "cite")
                        })
                        .ok_or("Следом нужен такой же элемент")?;
                    let nested = |v: Node| v.children().any(|c| c.has_tag_name("section"));
                    if next.attributes().len() != 0
                        || nested(a) != nested(next)
                        || next.children().any(|v| {
                            matches!(v.tag_name().name(), "title" | "annotation" | "epigraph")
                        })
                        || next
                            .first_element_child()
                            .is_some_and(|v| v.has_tag_name("image"))
                        || a.last_element_child()
                            .is_some_and(|v| v.has_tag_name("text-author"))
                    {
                        return Err(
                            "Склейка потеряет атрибуты, заголовок или нарушит структуру".into()
                        );
                    }
                    let gap = &xml[a.range().end..next.range().start];
                    if !gap.trim().is_empty() {
                        return Err("Между элементами есть разметка".into());
                    }
                    xml.replace_range(inner(a)?.end..inner(next)?.start, "\n");
                }
                "Убрать внешний" => {
                    let a = n
                        .ancestors()
                        .filter(|a| a.has_tag_name("section"))
                        .nth(1)
                        .ok_or("Выберите вложенную секцию")?;
                    if a.attributes().len() != 0
                        || a.children().any(|v| {
                            !(v.has_tag_name("section")
                                || v.is_text() && v.text().unwrap_or("").trim().is_empty())
                        })
                    {
                        return Err(
                            "Внешняя секция должна содержать только разделы и не иметь атрибутов"
                                .into(),
                        );
                    }
                    let content = xml[inner(a)?].to_owned();
                    xml.replace_range(a.range(), &content);
                }
                _ => return self.structural(cmd),
            }
        }
        self.commit(xml)?;
        self.sel.index = index;
        self.go = true;
        Ok(())
    }
}

#[test]
fn notes_and_images() {
    let mut e = Editor::default();
    e.new_book();
    e.commit(
        e.xml
            .replace("<p></p>", "<p>См. здесь</p><p id=\"n1\">Текст сноски</p>"),
    )
    .unwrap();
    e.sel.index = 1;
    e.sel.range = 0..4;
    e.note = true;
    e.set_link("#n1").unwrap();
    e.command("Переход").unwrap();
    assert_eq!(e.sel.index, 2);
    assert!(e.xml.contains("type=\"note\""));
    e.command("Переход").unwrap();
    assert_eq!(e.sel.index, 1);
    let mut r = e.blocks[2].rich.clone();
    r.inline_image(4, "<image/>".into()).unwrap();
    assert!(r.xml().contains("Те<image/>кст"));
}
