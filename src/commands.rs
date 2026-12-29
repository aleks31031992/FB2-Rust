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
        match cmd {
            "Преобразовать в абзацы" => return self.to_paragraphs(),
            "Стихи" | "Цитата" => return self.structural(cmd),
            "Добавить заголовок" => return self.insert_heading_block("title"),
            "Эпиграф" => return self.insert_heading_block("epigraph"),
            "Аннотация" => return self.insert_heading_block("annotation"),
            _ => {}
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
                    if a.children()
                        .filter(|n| n.is_element() && !n.has_tag_name("date"))
                        .last()
                        .is_some_and(|n| n.has_tag_name("text-author"))
                    {
                        return Err("Автор уже добавлен".into());
                    }
                    let at = a
                        .children()
                        .find(|n| n.has_tag_name("date"))
                        .map(|n| n.range().start)
                        .unwrap_or(inner(a)?.end);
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
                    let gap = &xml[a.range().end..next.range().start];
                    if !gap.trim().is_empty() {
                        return Err("Между элементами есть разметка".into());
                    }
                    let left = inner(a)?;
                    if nested(a) && !nested(next) {
                        // A container section can accept a leaf as another child, with its ID intact.
                        let close = xml[left.end..a.range().end].to_owned();
                        let leaf = &xml[next.range()];
                        xml.replace_range(
                            left.end..next.range().end,
                            &format!("{gap}{leaf}{close}"),
                        );
                    } else {
                        if next.attributes().len() != 0
                            || nested(a) != nested(next)
                            || next.children().any(|v| {
                                matches!(v.tag_name().name(), "annotation" | "epigraph")
                                    || v.has_tag_name("title") && (tag != "section" || nested(a))
                            })
                            || next
                                .first_element_child()
                                .is_some_and(|v| v.has_tag_name("image"))
                            || tag == "stanza"
                                && next.children().any(|n| n.has_tag_name("subtitle"))
                        {
                            return Err("Склейка потеряет атрибуты или нарушит структуру".into());
                        }
                        let mut edits = vec![(left.end..inner(next)?.start, "\n".to_string())];
                        if tag == "cite" {
                            for author in a.children().filter(|n| n.has_tag_name("text-author")) {
                                let mut r = Rich::read(author, &xml);
                                r.rename("p");
                                edits.push((author.range(), r.xml()));
                            }
                        }
                        if let Some(title) = next.children().find(|n| n.has_tag_name("title")) {
                            if title.attributes().len() != 0
                                || title.children().any(|p| {
                                    p.is_element()
                                        && !matches!(p.tag_name().name(), "p" | "empty-line")
                                })
                            {
                                return Err(
                                    "Заголовок имеет собственные атрибуты или сложную разметку"
                                        .into(),
                                );
                            }
                            let mut value = String::new();
                            for node in title.children() {
                                if node.has_tag_name("p") {
                                    let mut r = Rich::read(node, &xml);
                                    r.rename("subtitle");
                                    value.push_str(&r.xml());
                                } else {
                                    value.push_str(&xml[node.range()]);
                                }
                            }
                            edits.push((title.range(), value));
                        }
                        edits.sort_by_key(|(r, _)| r.start);
                        for (range, value) in edits.into_iter().rev() {
                            xml.replace_range(range, &value);
                        }
                    }
                }
                "Убрать внешний" => xml = sections::unwrap_section(&xml, n)?,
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

#[test]
fn classic_front_blocks() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace(
        "<p></p>",
        "<p>Начало</p><p><strong>Слово</strong> далее</p>",
    );
    e.blocks = parse(&e.xml).unwrap();
    e.sel.index = 2;
    e.sel.range = 0.."Слово".len();
    e.command("Аннотация").unwrap();
    assert!(e
        .xml
        .contains("</title><annotation><p></p></annotation><p>Начало</p>"));
    e.sel.index = 3;
    assert!(e.command("Аннотация").is_err());
    let before = e.xml.clone();
    e.sel.range = 0.."Слово".len();
    e.command("Эпиграф").unwrap();
    assert!(e
        .xml
        .contains("</title><epigraph><p><strong>Слово</strong></p></epigraph><annotation>"));
    assert_eq!(e.sel.index, 1);
    assert!(e.xml.contains("<p> далее</p>"));
    e.rollback(false);
    assert_eq!(e.xml, before);
}

#[test]
fn classic_empty_title_and_verse() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace("<title><p>Глава 1</p></title>", "").replace(
        "<p></p>",
        "<poem><stanza><v>Строка</v></stanza></poem><p>Текст</p>",
    );
    e.blocks = parse(&e.xml).unwrap();
    e.sel.index = 1;
    e.command("Добавить заголовок").unwrap();
    assert!(e.xml.contains("<section><title><p></p></title><poem>"));
    e.sel.index = 1;
    e.sel.range = 0.."Строка".len();
    e.command("Добавить заголовок").unwrap();
    assert!(e
        .xml
        .contains("<stanza><title><p>Строка</p></title><v/></stanza>"));
}

#[test]
fn classic_merge() {
    let mut e = Editor::default();
    e.new_book();
    let x = e.xml.replace(
        "<p></p>",
        "<p>А</p></section><section><title><p id='h'><emphasis>Б</emphasis></p></title><p>В</p>",
    );
    e.commit(x.clone()).unwrap();
    e.command("Склеить").unwrap();
    assert!(e
        .xml
        .contains("<subtitle id='h'><emphasis>Б</emphasis></subtitle>"));
    assert_eq!(e.xml.matches("<section>").count(), 1);
    e.rollback(false);
    assert_eq!(e.xml, x);
    e.commit(x.replace("</section><section>", "</section><section id='b'>"))
        .unwrap();
    assert!(e.command("Склеить").is_err());
    e.commit(x.replace("<p>А</p>", "<section><p>А</p></section>"))
        .unwrap();
    e.command("Склеить").unwrap();
    assert!(e.xml.contains("<p>В</p></section></section>"));
    let mut e = Editor::default();
    e.new_book();
    e.commit(e.xml.replace(
        "<p></p>",
        "<cite><p>А</p><text-author>Б</text-author></cite><cite><p>В</p></cite>",
    ))
    .unwrap();
    e.sel.index = 1;
    e.command("Склеить").unwrap();
    assert!(e.xml.contains("<p>Б</p>\n<p>В</p></cite>"));
}
