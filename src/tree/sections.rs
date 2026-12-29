use super::*;
use roxmltree::{Document, Node};

fn sections<'a, 'input>(doc: &'a Document<'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    doc.descendants()
        .filter(|n| n.has_tag_name("section") && n.ancestors().any(|a| a.has_tag_name("body")))
}

impl Tree {
    pub(super) fn pick(&mut self, i: usize, modifiers: Modifiers, rows: &[(usize, usize, bool)]) {
        self.selected = Some(i);
        let item = &self.nodes[i];
        if item.section.is_none() {
            self.marked.clear();
            self.anchor = None;
            return;
        }
        let same_parent = self
            .anchor
            .is_some_and(|a| self.nodes[a].parent == item.parent);
        if !same_parent || !(modifiers.shift || modifiers.ctrl) {
            self.marked.clear();
        }
        if modifiers.shift && same_parent {
            let a = self.anchor.unwrap();
            self.marked.clear();
            for &(j, _, _) in rows {
                if (a.min(i)..=a.max(i)).contains(&j)
                    && self.nodes[j].section.is_some()
                    && self.nodes[j].parent == item.parent
                {
                    self.marked.insert(j);
                }
            }
        } else {
            if modifiers.ctrl && self.marked.contains(&i) {
                self.marked.remove(&i);
            } else {
                self.marked.insert(i);
            }
            self.anchor = Some(i);
        }
    }
}

fn prefix<'a>(xml: &'a str, node: Node<'_, '_>) -> &'a str {
    let name = xml[node.range()]
        .trim_start_matches('<')
        .split([' ', '\n', '\r', '\t', '>'])
        .next()
        .unwrap();
    name.strip_suffix("section").unwrap_or("")
}

// Срезы берутся после sync: длина отредактированных абзацев могла измениться.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Placement {
    Before,
    Inside,
    After,
}

fn relocate(xml: &str, ordinals: &[usize], inward: bool) -> Result<(String, Vec<usize>), String> {
    transfer(xml, ordinals, inward, None)
}

fn transfer(
    xml: &str,
    ordinals: &[usize],
    inward: bool,
    drop: Option<(usize, Placement)>,
) -> Result<(String, Vec<usize>), String> {
    let doc = Document::parse(xml).map_err(|e| e.to_string())?;
    let selected: Vec<_> = sections(&doc)
        .enumerate()
        .filter_map(|(i, n)| ordinals.binary_search(&i).is_ok().then_some(n))
        .collect();
    let first = *selected.first().ok_or("Выберите секции в дереве")?;
    let parent = first.parent_element().ok_or("Нет родителя")?;
    if selected.len() != ordinals.len()
        || selected.iter().any(|n| n.parent_element() != Some(parent))
    {
        return Err("Выберите секции одного родителя".into());
    }
    let mut sibling_position = None;
    let destination = if let Some((ordinal, placement)) = drop {
        let target = sections(&doc)
            .nth(ordinal)
            .ok_or("Секция назначения не найдена")?;
        if selected
            .iter()
            .any(|n| n.range().contains(&target.range().start))
        {
            return Err("Нельзя переместить секцию в саму себя или её подраздел".into());
        }
        let body = |n: Node| {
            n.ancestors()
                .find(|p| p.has_tag_name("body"))
                .map(|p| p.id())
        };
        if body(target) != body(first) {
            return Err("Перемещение между разными телами книги недоступно".into());
        }
        if placement == Placement::Inside {
            target
        } else {
            sibling_position = Some(if placement == Placement::Before {
                target.range().start
            } else {
                target.range().end
            });
            target.parent_element().ok_or("Нет родителя")?
        }
    } else if inward {
        first
            .prev_sibling_element()
            .filter(|n| n.has_tag_name("section") && !text_container(*n))
            .ok_or("Нет предыдущей секции на этом уровне")?
    } else {
        if !parent.has_tag_name("section") {
            return Err("Секции уже на верхнем уровне".into());
        }
        parent.parent_element().ok_or("Нет внешнего раздела")?
    };
    // Не меняем смысл имён элементов и атрибутов при смене контекста XML.
    if parent
        .namespaces()
        .any(|ns| destination.lookup_namespace_uri(ns.name()) != Some(ns.uri()))
    {
        return Err("У секций разные пространства имён XML".into());
    }
    if parent == destination
        && sibling_position.is_none()
        && selected.last() == parent.last_element_child().as_ref()
        && selected
            .windows(2)
            .all(|p| p[0].next_sibling_element() == Some(p[1]))
    {
        return Err("Секции уже находятся в конце этого раздела".into());
    }
    let mut edits = Vec::new();
    let mut group = String::new();
    let mut starts = Vec::new();
    for n in &selected {
        group.push('\n');
        starts.push(group.len());
        group.push_str(&xml[n.range()]);
        edits.push((n.range(), String::new()));
    }
    if parent != destination
        && parent
            .children()
            .filter(|n| n.has_tag_name("section"))
            .count()
            == selected.len()
    {
        if !parent.has_tag_name("section") {
            return Err("В теле книги должна остаться секция".into());
        }
        let ns = prefix(xml, parent);
        edits[0].1 = format!("<{ns}empty-line/>");
    }
    let insert = if inward {
        let close = destination.range().start
            + xml[destination.range()]
                .rfind("</")
                .ok_or("Не удалось определить конец секции")?;
        let ns = prefix(xml, destination);
        let children: Vec<_> = destination.children().filter(Node::is_element).collect();
        if !children.iter().any(|n| n.has_tag_name("section")) {
            // В FB2 у раздела после заголовка, эпиграфа, иллюстрации и аннотации
            // могут быть либо текстовые блоки, либо дочерние секции.
            let mut body = children
                .iter()
                .skip_while(|n| matches!(n.tag_name().name(), "title" | "epigraph"));
            let mut content = body.next();
            if content.is_some_and(|n| n.has_tag_name("image")) {
                content = body.next();
            }
            if content.is_some_and(|n| n.has_tag_name("annotation")) {
                content = body.next();
            }
            if let Some(n) = content {
                let start = n.range().start;
                edits.push((
                    start..close,
                    format!("<{ns}section>{}</{ns}section>", &xml[start..close]),
                ));
            }
        }
        close
    } else {
        sibling_position.unwrap_or(parent.range().end)
    };
    if sibling_position.is_some()
        && selected
            .windows(2)
            .all(|w| w[0].next_sibling_element() == Some(w[1]))
        && (selected.last().unwrap().range().end == insert
            || first.range().start == insert
            || first
                .prev_sibling_element()
                .is_some_and(|n| n.range().end == insert)
            || selected
                .last()
                .unwrap()
                .next_sibling_element()
                .is_some_and(|n| n.range().start == insert))
    {
        return Err("Секции уже расположены здесь".into());
    }
    edits.push((insert..insert, group));
    edits.sort_by_key(|(range, _)| (range.start, !range.is_empty()));
    let mut result = String::with_capacity(xml.len());
    let mut last = 0;
    let mut offset = 0;
    for (range, value) in edits {
        result.push_str(&xml[last..range.start]);
        if range.is_empty() {
            offset = result.len();
        }
        result.push_str(&value);
        last = range.end;
    }
    result.push_str(&xml[last..]);
    let updated = Document::parse(&result).map_err(|e| e.to_string())?;
    if sections(&updated).any(|n| {
        text_container(n)
            && starts
                .binary_search(&n.range().start.saturating_sub(offset))
                .is_ok()
    }) {
        return Err(
            "Для перемещения безымянной секции на первое место добавьте ей заголовок или ID".into(),
        );
    }
    let moved: Vec<_> = sections(&updated)
        .enumerate()
        .filter_map(|(i, n)| {
            n.range()
                .start
                .checked_sub(offset)
                .filter(|pos| starts.binary_search(pos).is_ok())
                .map(|_| i)
        })
        .collect();
    if moved.len() != selected.len() {
        return Err("Не удалось проверить результат перемещения".into());
    }
    Ok((result, moved))
}

fn reorder(xml: &str, ids: &[usize], down: bool) -> Result<(String, Vec<usize>), String> {
    let doc = Document::parse(xml).map_err(|e| e.to_string())?;
    let all: Vec<_> = sections(&doc).collect();
    let first = ids
        .first()
        .and_then(|i| all.get(*i))
        .ok_or("Выберите секции")?;
    let parent = first.parent_element().ok_or("Нет родителя")?;
    let siblings: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(_, n)| n.parent_element() == Some(parent) && !text_container(**n))
        .collect();
    let mut order: Vec<_> = (0..siblings.len()).collect();
    let chosen = |i: usize| ids.contains(&siblings[i].0);
    if order.iter().filter(|i| chosen(**i)).count() != ids.len() {
        return Err("Выберите секции одного родителя".into());
    }
    if chosen(if down { order.len() - 1 } else { 0 }) {
        return Err("Достигнута граница списка секций".into());
    }
    if down {
        for i in (0..order.len() - 1).rev() {
            if chosen(i) {
                order.swap(i, i + 1);
            }
        }
    } else {
        for i in 1..order.len() {
            if chosen(i) {
                order.swap(i, i - 1);
            }
        }
    }
    let mut out = String::with_capacity(xml.len());
    let mut starts = Vec::new();
    let mut last = 0;
    for ((_, slot), i) in siblings.iter().zip(order) {
        out.push_str(&xml[last..slot.range().start]);
        if chosen(i) {
            starts.push(out.len());
        }
        out.push_str(&xml[siblings[i].1.range()]);
        last = slot.range().end;
    }
    out.push_str(&xml[last..]);
    let updated = Document::parse(&out).map_err(|e| e.to_string())?;
    let mut moved = Vec::new();
    for (i, n) in sections(&updated).enumerate() {
        if text_container(n)
            && n.parent_element()
                .is_some_and(|p| p.range().start == parent.range().start)
            && !parent.children().any(text_container)
        {
            return Err("Добавьте заголовок или ID, чтобы первая секция не объединилась с родительским текстом".into());
        }
        if starts.binary_search(&n.range().start).is_ok() {
            moved.push(i);
        }
    }
    if moved.len() != ids.len() {
        return Err("Не удалось восстановить выделение".into());
    }
    Ok((out, moved))
}
impl Editor {
    pub(super) fn move_sections(&mut self, inward: bool) -> Result<usize, String> {
        self.change_sections(inward, relocate)
    }
    pub(super) fn drop_sections(
        &mut self,
        ordinal: usize,
        placement: Placement,
    ) -> Result<usize, String> {
        self.change_sections(placement == Placement::Inside, |xml, ids, inside| {
            transfer(xml, ids, inside, Some((ordinal, placement)))
        })
    }
    pub(super) fn reorder_sections(&mut self, down: bool) -> Result<usize, String> {
        self.change_sections(down, reorder)
    }
    fn change_sections(
        &mut self,
        direction: bool,
        operation: impl FnOnce(&str, &[usize], bool) -> Result<(String, Vec<usize>), String>,
    ) -> Result<usize, String> {
        if self.code || self.description || self.reparse || self.tree.version != Some(self.version)
        {
            return Err("Для перемещения откройте режим текста".into());
        }
        sync(&mut self.xml, &mut self.blocks);
        let ids: Vec<_> = self
            .tree
            .marked
            .iter()
            .filter_map(|&i| self.tree.nodes[i].section)
            .collect();
        let (xml, moved) = operation(&self.xml, &ids, direction)?;
        self.commit(xml)?;
        let t = &mut self.tree;
        t.build(&self.xml, &self.blocks, self.version);
        t.closed.clear();
        self.tree_filter.clear();
        for (i, n) in t.nodes.iter().enumerate() {
            if n.section.is_some_and(|j| moved.binary_search(&j).is_ok()) {
                t.marked.insert(i);
            }
        }
        let first = *t.marked.first().ok_or("Не найдена перемещённая секция")?;
        t.selected = Some(first);
        t.anchor = Some(first);
        t.reveal = true;
        self.sel.index = t.nodes[first].block;
        self.message = format!("Перемещено секций: {}", t.marked.len());
        Ok(self.sel.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn sample() -> Editor {
        let mut e = Editor::default();
        e.new_book();
        let start = e.xml.find("<body>").unwrap();
        let end = e.xml.find("</body>").unwrap();
        e.xml.replace_range(start..end, r##"<body>
          <section id="a"><title><p>А</p></title><p>Текст</p></section>
          <section id="b"><title><p>Б</p></title><section id="inside"><p><strong>Внутри</strong></p></section></section>
          <section id="c"><p><a l:href="#inside">Ссылка</a></p></section>
          <section id="d"><p>Последняя</p></section>"##);
        e.blocks = parse(&e.xml).unwrap();
        e.tree.loaded = true;
        e.tree.build(&e.xml, &e.blocks, e.version);
        e
    }

    fn pick(e: &mut Editor, ordinal: usize, modifiers: Modifiers) {
        let t = &mut e.tree;
        let row = t
            .nodes
            .iter()
            .position(|n| n.section == Some(ordinal))
            .unwrap();
        t.pick(row, modifiers, &t.rows(&e.blocks, ""));
    }

    #[test]
    fn drag_across_parents() {
        let mut e = sample();
        let original = e.xml.clone();
        pick(&mut e, 1, Modifiers::NONE);
        assert!(e.drop_sections(2, Placement::Inside).is_err());
        assert_eq!(e.xml, original);
        pick(&mut e, 2, Modifiers::NONE);
        e.drop_sections(3, Placement::After).unwrap();
        assert!(e.xml.contains("<title><p>Б</p></title><empty-line/>"));
        assert!(e.xml.find("id=\"inside\"").unwrap() > e.xml.find("id=\"c\"").unwrap());
        check::validate(&e.xml).unwrap();
        e.rollback(false);
        assert_eq!(e.xml, original);
        let mut e = sample();
        pick(&mut e, 3, Modifiers::NONE);
        pick(&mut e, 4, Modifiers::SHIFT);
        e.drop_sections(0, Placement::Inside).unwrap();
        check::validate(&e.xml).unwrap();
        assert_eq!(e.tree.marked.len(), 2);
        e.drop_sections(0, Placement::Before).unwrap();
        check::validate(&e.xml).unwrap();
        assert_eq!(e.tree.marked.len(), 2);
        assert!(e.xml.find("id=\"d\"").unwrap() < e.xml.find("id=\"a\"").unwrap());
    }
    #[test]
    fn reorder_subtrees() {
        let mut e = sample();
        let original = e.xml.clone();
        pick(&mut e, 1, Modifiers::NONE);
        pick(&mut e, 3, Modifiers::SHIFT);
        e.reorder_sections(false).unwrap();
        assert_eq!(e.tree.marked.len(), 2);
        assert!(e.xml.find("id=\"inside\"").unwrap() < e.xml.find("id=\"a\"").unwrap());
        assert!(e.reorder_sections(false).is_err());
        e.reorder_sections(true).unwrap();
        assert_eq!(e.xml, original);
        e.rollback(false);
        assert_ne!(e.xml, original);
        e.rollback(false);
        assert_eq!(e.xml, original);
    }
    #[test]
    fn shift_range_preserves_subtrees_and_undo() {
        let mut e = sample();
        let before = e.xml.clone();
        pick(&mut e, 1, Modifiers::NONE);
        pick(&mut e, 3, Modifiers::SHIFT);
        assert_eq!(e.tree.marked.len(), 2);
        e.move_sections(true).unwrap();
        let nested = e.xml.clone();
        assert_eq!(e.blocks[1].depth, 1);
        assert_eq!(e.blocks[2].depth, 2);
        assert_eq!(
            e.tree.nodes.iter().filter(|n| n.section.is_some()).count(),
            5
        );
        check::validate(&nested).unwrap();
        assert!(nested.contains("<section><p>Текст</p></section>"));
        assert!(nested.contains(r##"<a l:href="#inside">Ссылка</a>"##));
        assert!(nested.contains(r#"<section id="inside"><p><strong>Внутри</strong></p></section>"#));
        assert_eq!(e.tree.marked.len(), 2);
        let doc = Document::parse(&nested).unwrap();
        for id in ["b", "c"] {
            let node = sections(&doc)
                .find(|n| n.attribute("id") == Some(id))
                .unwrap();
            assert_eq!(node.parent_element().unwrap().attribute("id"), Some("a"));
        }
        e.move_sections(false).unwrap();
        check::validate(&e.xml).unwrap();
        let doc = Document::parse(&e.xml).unwrap();
        let top: Vec<_> = sections(&doc)
            .filter(|n| n.parent_element().unwrap().has_tag_name("body"))
            .map(|n| n.attribute("id").unwrap())
            .collect();
        assert_eq!(top, ["a", "b", "c", "d"]);
        e.rollback(false);
        assert_eq!(e.xml, nested);
        e.rollback(false);
        assert_eq!(e.xml, before);
    }

    #[test]
    fn ctrl_selection_and_boundaries() {
        let mut e = sample();
        let old = e.xml.clone();
        pick(&mut e, 0, Modifiers::NONE);
        assert!(e.move_sections(true).is_err());
        assert!(e.move_sections(false).is_err());
        assert_eq!(e.xml, old);
        pick(&mut e, 4, Modifiers::NONE);
        pick(&mut e, 1, Modifiers::CTRL);
        e.blocks[1].rich.insert_text("Новый ", 0);
        e.move_sections(true).unwrap();
        assert!(e.xml.contains("Новый Текст"));
        let doc = Document::parse(&e.xml).unwrap();
        let ids: Vec<_> = sections(&doc).filter_map(|n| n.attribute("id")).collect();
        assert_eq!(ids, ["a", "b", "inside", "d", "c"]);
        check::validate(&e.xml).unwrap();
    }

    #[test]
    fn last_child_outdent_leaves_valid_parent() {
        let mut e = sample();
        pick(&mut e, 2, Modifiers::NONE);
        e.move_sections(false).unwrap();
        assert!(e.xml.contains("<title><p>Б</p></title><empty-line/>"));
        check::validate(&e.xml).unwrap();
    }
}

#[test]
fn tree_pointer_range_and_keyboard_move() {
    let mut e = tests::sample();
    e.tree.hidden = defaults();
    let ctx = Context::default();
    book::fonts(&ctx);
    let frame = |e: &mut Editor, modifiers, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000., 800.))),
                modifiers,
                events,
                ..Default::default()
            },
            |ctx| {
                e.tree_panel(ctx);
            },
        )
    };
    frame(&mut e, Modifiers::NONE, vec![]);
    let output = frame(&mut e, Modifiers::NONE, vec![]);
    let point = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() * 0.5),
                _ => None,
            })
            .unwrap()
    };
    let from = point("c");
    let to = point("Б");
    let click = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let old = e.xml.clone();
    for events in [
        vec![Event::PointerMoved(from), click(from, true)],
        vec![Event::PointerMoved(to)],
        vec![Event::PointerMoved(to)],
        vec![click(to, false)],
    ] {
        frame(&mut e, Modifiers::NONE, events);
    }
    let doc = Document::parse(&e.xml).unwrap();
    assert_eq!(
        sections(&doc)
            .find(|n| n.attribute("id") == Some("c"))
            .unwrap()
            .parent_element()
            .unwrap()
            .attribute("id"),
        Some("b")
    );
    e.rollback(false);
    assert_eq!(e.xml, old);
    frame(&mut e, Modifiers::NONE, vec![]);
    let output = frame(&mut e, Modifiers::NONE, vec![]);
    for (name, modifiers) in [("Б", Modifiers::NONE), ("c", Modifiers::SHIFT)] {
        let pos = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == name => Some(t.pos + t.galley.size() * 0.5),
                _ => None,
            })
            .expect("Не найдена строка дерева");
        for pressed in [true, false] {
            frame(
                &mut e,
                modifiers,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers,
                    },
                ],
            );
        }
    }
    assert_eq!(e.tree.marked.len(), 2);
    let version = e.version;
    for key in [Key::ArrowRight, Key::ArrowLeft] {
        frame(
            &mut e,
            Modifiers::NONE,
            vec![Event::Key {
                key,
                modifiers: Modifiers::NONE,
                pressed: true,
                repeat: false,
                physical_key: None,
            }],
        );
        assert_eq!(e.tree.marked.len(), 2);
    }
    assert_eq!(e.version, version + 2);
}
