use super::*;
mod sections;
use std::collections::{HashMap, HashSet};
const TYPES: &[(&str, &str, usize, bool)] = &[
    ("body", "Части книги", 0, true),
    ("section", "Секции", 0, true),
    ("title", "Заголовки", 27, false),
    ("subtitle", "Подзаголовки", 6, true),
    ("epigraph", "Эпиграфы", 18, true),
    ("annotation", "Аннотации", 12, true),
    ("cite", "Цитаты", 9, true),
    ("poem", "Стихотворения", 3, true),
    ("stanza", "Строфы", 3, true),
    ("v", "Стихи", 6, false),
    ("text-author", "Подписи", 6, false),
    ("p", "Абзацы", 6, false),
    ("empty-line", "Пустые строки", 6, false),
    ("image", "Иллюстрации", 21, true),
    ("table", "Таблицы", 30, true),
    ("tr", "Строки таблиц", 27, false),
    ("th", "Заголовки ячеек", 27, false),
    ("td", "Ячейки", 27, false),
];
#[derive(Default)]
struct Item {
    parent: Option<usize>,
    section: Option<usize>,
    kind: usize,
    block: usize,
    cell: Option<(usize, usize)>,
    label: String,
    dynamic: bool,
}
#[derive(Default)]
pub struct Tree {
    reveal: bool,
    nodes: Vec<Item>,
    version: Option<usize>,
    closed: HashSet<usize>,
    hidden: HashSet<String>,
    loaded: bool,
    selected: Option<usize>,
    marked: std::collections::BTreeSet<usize>,
    anchor: Option<usize>,
    keyboard: bool,
}
fn pref() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|p| std::path::PathBuf::from(p).join(".fb2-rust-tree.json"))
}
fn defaults() -> HashSet<String> {
    TYPES.iter().filter(|t| !t.3).map(|t| t.0.into()).collect()
}
impl Tree {
    pub fn fresh(&mut self) -> Self {
        Self {
            loaded: self.loaded,
            hidden: self.hidden.clone(),
            ..Default::default()
        }
    }
    fn build(&mut self, xml: &str, blocks: &[Block], version: usize) {
        self.nodes.clear();
        self.marked.clear();
        self.anchor = None;
        self.keyboard = false;
        let mut section_index = 0;
        self.version = Some(version);
        self.selected = None;
        let Ok(d) = roxmltree::Document::parse(xml) else {
            return;
        };
        let mut ids = HashMap::new();
        let mut counters = [0usize; 18];
        let mut y = 0;
        let mut x = 0;
        for n in d
            .descendants()
            .filter(|n| n.is_element() && n.ancestors().any(|a| a.has_tag_name("body")))
        {
            let tag = n.tag_name().name();
            let Some(k) = TYPES.iter().position(|t| t.0 == tag) else {
                continue;
            };
            let section = (tag == "section").then(|| {
                section_index += 1;
                section_index - 1
            });
            if section.is_some() && text_container(n) {
                continue;
            }
            let block = blocks.partition_point(|b| b.range.end <= n.range().start);
            let Some(b) = blocks.get(block) else { continue };
            if b.range.start >= n.range().end {
                continue;
            }
            let parent = n
                .ancestors()
                .skip(1)
                .find_map(|a| ids.get(&a.id()).copied());
            counters[k] += 1;
            let mut item = Item {
                parent,
                section,
                kind: k,
                block,
                ..Default::default()
            };
            match tag {
                "body" | "section" | "poem" | "stanza" => {
                    item.dynamic = n.children().any(|c| c.has_tag_name("title")) && b.heading;
                    item.label = n
                        .attribute("name")
                        .or(n.attribute("id"))
                        .map(str::to_owned)
                        .unwrap_or_else(|| {
                            format!(
                                "{} {}",
                                match tag {
                                    "body" => "Текст",
                                    "section" => "Секция",
                                    "poem" => "Стихотворение",
                                    _ => "Строфа",
                                },
                                counters[k]
                            )
                        });
                }
                "table" => {
                    y = 0;
                    item.label = format!(
                        "Таблица {} · {}",
                        counters[k],
                        b.table.as_ref().map_or(0, |t| t.rows.len())
                    );
                }
                "tr" => {
                    item.cell = Some((y, 0));
                    y += 1;
                    x = 0;
                    item.label = format!("Строка {y}");
                }
                "td" | "th" => {
                    item.cell = Some((y.saturating_sub(1), x));
                    x += 1;
                    item.label = format!(
                        "{} {x}",
                        if tag == "th" {
                            "Шапка"
                        } else {
                            "Ячейка"
                        }
                    );
                    item.dynamic = true;
                }
                "image" => {
                    item.label = n
                        .attribute(("http://www.w3.org/1999/xlink", "href"))
                        .unwrap_or("Рисунок")
                        .into()
                }
                "empty-line" => item.label = "¶ Пустая строка".into(),
                "cite" | "epigraph" | "annotation" => {
                    item.label = match tag {
                        "cite" => "Цитата",
                        "epigraph" => "Эпиграф",
                        _ => "Аннотация",
                    }
                    .into()
                }
                _ => {
                    item.dynamic = true;
                    item.label = "¶".into();
                }
            }
            ids.insert(n.id(), self.nodes.len());
            self.nodes.push(item);
        }
    }
    fn caption(&self, i: usize, blocks: &[Block]) -> String {
        let n = &self.nodes[i];
        let b = &blocks[n.block];
        if n.dynamic {
            let value = if let Some((y, x)) = n.cell {
                b.table
                    .as_ref()
                    .and_then(|t| t.rows.get(y)?.cells.get(x))
                    .map_or("", |c| c.text.as_str())
            } else {
                b.rich.text.as_str()
            };
            if !value.trim().is_empty() {
                return value.chars().take(100).collect();
            }
        }
        n.label.clone()
    }
    fn rows(&self, blocks: &[Block], filter: &str) -> Vec<(usize, usize, bool)> {
        let mut parents = vec![None; self.nodes.len()];
        let mut keep = vec![false; self.nodes.len()];
        for (i, n) in self.nodes.iter().enumerate() {
            parents[i] = n.parent.and_then(|p: usize| {
                if self.hidden.contains(TYPES[self.nodes[p].kind].0) {
                    parents[p]
                } else {
                    Some(p)
                }
            });
            keep[i] = !self.hidden.contains(TYPES[n.kind].0)
                && (filter.is_empty()
                    || self.caption(i, blocks).to_lowercase().contains(filter)
                    || TYPES[n.kind].1.to_lowercase().contains(filter));
        }
        let mut branch = vec![false; keep.len()];
        for i in (0..keep.len()).rev() {
            if keep[i] {
                if let Some(p) = parents[i] {
                    branch[p] = true;
                    keep[p] = true;
                }
            }
        }
        let mut depth = vec![0usize; keep.len()];
        let mut rows = vec![];
        for i in 0..keep.len() {
            if !keep[i] {
                continue;
            }
            if let Some(p) = parents[i] {
                if !keep[p] || filter.is_empty() && self.closed.contains(&p) {
                    keep[i] = false;
                    continue;
                }
                depth[i] = depth[p] + 1;
            }
            rows.push((i, depth[i], branch[i]));
        }
        rows
    }
    fn toggle(&mut self, i: usize) {
        if !self.closed.remove(&i) {
            self.closed.insert(i);
        }
    }
}
impl Editor {
    pub fn tree_panel(&mut self, ctx: &Context) -> Option<usize> {
        let mut jump = None;
        let mut movement = None;
        let mut reorder = None;
        struct Drag(usize);
        let mut dropped = None;
        let editable = !self.code && !self.description && !self.reparse;
        SidePanel::left("tree")
            .default_width(255.)
            .resizable(true)
            .show(ctx, |ui| {
                let t = &mut self.tree;
                if ui.input(|i| i.pointer.any_pressed()) {
                    t.keyboard = false;
                    if !ui.rect_contains_pointer(ui.max_rect()) {
                        t.marked.clear();
                        t.anchor = None;
                    }
                }
                if !t.loaded {
                    t.hidden = pref()
                        .and_then(|p| std::fs::read(p).ok())
                        .and_then(|data| serde_json::from_slice(&data).ok())
                        .unwrap_or_else(defaults);
                    t.loaded = true;
                }
                if t.version != Some(self.version) && !self.reparse {
                    t.build(&self.xml, &self.blocks, self.version);
                }
                ui.horizontal(|ui| {
                    ui.strong("Дерево документа");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            self.hidden = true;
                        }
                    });
                });
                let can_move = !self.code && !self.description && !t.marked.is_empty();
                ui.horizontal_wrapped(|ui| {
                    for (inward, label, tip) in [
                        (false, "← Влево", "Вынести после родительской секции"),
                        (true, "Вправо →", "Вложить в предыдущую секцию"),
                    ] {
                        if ui
                            .add_enabled(
                                can_move,
                                Button::new(RichText::new(label).strong()).min_size(vec2(76., 24.)),
                            )
                            .hint_above(tip)
                            .clicked()
                        {
                            movement = Some(inward);
                        }
                    }
                    ui.small(format!("× {}", t.marked.len()))
                        .hint_above("Shift — диапазон, Ctrl — отдельные секции");
                });
                ui.horizontal(|ui| {
                    for (down, label, tip) in
                        [(false, "↑ Выше", "Alt+↑"), (true, "↓ Ниже", "Alt+↓")]
                    {
                        if ui
                            .add_enabled(can_move, Button::new(label).min_size(vec2(76., 23.)))
                            .hint_above(tip)
                            .clicked()
                        {
                            reorder = Some(down);
                        }
                    }
                });
                if can_move && t.keyboard && ui.memory(|m| m.focused().is_none()) {
                    movement = ui.input_mut(|input| {
                        if input.consume_key(Modifiers::ALT, Key::ArrowUp) {
                            reorder = Some(false);
                        }
                        if input.consume_key(Modifiers::ALT, Key::ArrowDown) {
                            reorder = Some(true);
                        }
                        if input.consume_key(Modifiers::NONE, Key::ArrowRight) {
                            Some(true)
                        } else if input.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                            Some(false)
                        } else {
                            movement
                        }
                    });
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("⊞").hint_above("Раскрыть всё").clicked() {
                        t.closed.clear();
                    }
                    if ui.small_button("⊟").hint_above("Свернуть всё").clicked() {
                        t.closed = (0..t.nodes.len()).collect();
                        self.tree_filter.clear();
                    }
                    ui.menu_button("Элементы ▾", |ui| {
                        let old = t.hidden.clone();
                        ui.horizontal(|ui| {
                            if ui.button("Все").clicked() {
                                t.hidden.clear();
                            }
                            if ui.button("По умолчанию").clicked() {
                                t.hidden = defaults();
                            }
                        });
                        ScrollArea::vertical().max_height(430.).show(ui, |ui| {
                            for &(key, title, _, _) in TYPES {
                                let mut on = !t.hidden.contains(key);
                                if ui.checkbox(&mut on, title).changed() {
                                    if on {
                                        t.hidden.remove(key);
                                    } else {
                                        t.hidden.insert(key.into());
                                    }
                                }
                            }
                        });
                        if old != t.hidden && !cfg!(test) {
                            if let Some(p) = pref() {
                                let _ = std::fs::write(p, serde_json::to_vec(&t.hidden).unwrap());
                            }
                        }
                    });
                    if ui.small_button("К курсору").clicked() {
                        self.tree_filter.clear();
                        t.marked.clear();
                        t.anchor = None;
                        t.selected = t.nodes.iter().rposition(|n| {
                            n.block <= self.sel.index
                                && !t.hidden.contains(TYPES[n.kind].0)
                                && n.cell.is_none_or(|c| self.sel.cell == Some(c))
                        });
                        let mut parent = t.selected;
                        while let Some(i) = parent {
                            t.closed.remove(&i);
                            parent = t.nodes[i].parent;
                        }
                        t.reveal = true;
                    }
                });
                if self.reparse {
                    ui.weak("Вернитесь в режим текста для обновления дерева.");
                    return;
                }
                if self.name.is_empty() {
                    return;
                }
                ui.add(
                    TextEdit::singleline(&mut self.tree_filter)
                        .hint_text("Фильтр дерева")
                        .desired_width(f32::INFINITY),
                );
                if ui
                    .selectable_label(self.description, "Описание книги")
                    .clicked()
                {
                    sync(&mut self.xml, &mut self.blocks);
                    self.code = false;
                    self.description = true;
                }
                for (tab, cover) in &self.covers {
                    let label = if *tab == 0 {
                        "Обложка"
                    } else {
                        "Обложка оригинала"
                    };
                    if ui
                        .selectable_label(false, format!("{label}  {cover}"))
                        .clicked()
                    {
                        sync(&mut self.xml, &mut self.blocks);
                        self.code = false;
                        self.meta_tab = *tab;
                        self.description = true;
                    }
                }
                let rows = t.rows(&self.blocks, &self.tree_filter.to_lowercase());
                t.marked
                    .retain(|i| rows.binary_search_by_key(i, |r| r.0).is_ok());
                let mut area = ScrollArea::vertical().id_salt("blocks");
                if t.reveal {
                    if let Some(j) = rows.iter().position(|r| Some(r.0) == t.selected) {
                        area = area.vertical_scroll_offset(
                            (j as f32 * (20. + ui.spacing().item_spacing.y) - 70.).max(0.),
                        );
                    }
                    t.reveal = false;
                }
                let active = t
                    .selected
                    .filter(|&i| {
                        t.nodes[i].block == self.sel.index
                            && t.nodes[i].cell.is_none_or(|c| self.sel.cell == Some(c))
                    })
                    .or_else(|| {
                        rows.iter().rev().map(|r| r.0).find(|&i| {
                            t.nodes[i].block <= self.sel.index
                                && t.nodes[i].cell.is_none_or(|c| self.sel.cell == Some(c))
                        })
                    });
                let mut picked_row = None;
                area.show_rows(ui, 20., rows.len(), |ui, range| {
                    if DragAndDrop::has_payload_of_type::<Drag>(ctx) {
                        let clip = ui.clip_rect();
                        if let Some(pos) = ui
                            .input(|i| i.pointer.interact_pos())
                            .filter(|p| clip.contains(*p))
                        {
                            let direction = if pos.y < clip.top() + 18. {
                                1.
                            } else if pos.y > clip.bottom() - 18. {
                                -1.
                            } else {
                                0.
                            };
                            if direction != 0. {
                                ui.scroll_with_delta(vec2(
                                    0.,
                                    direction * ui.input(|i| i.stable_dt.min(0.05)) * 320.,
                                ));
                                ctx.request_repaint();
                            }
                        }
                    }
                    for &(i, depth, branch) in &rows[range] {
                        ui.push_id(i, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.;
                                ui.add_space(depth.min(12) as f32 * 13.);
                                let open = !self.tree_filter.is_empty() || !t.closed.contains(&i);
                                if branch {
                                    if ui
                                        .add_sized(
                                            [16., 16.],
                                            Button::new(if open { "−" } else { "+" }).small(),
                                        )
                                        .clicked()
                                    {
                                        t.toggle(i);
                                        self.tree_filter.clear();
                                    }
                                } else {
                                    ui.add_space(16.);
                                }
                                let n = &t.nodes[i];
                                let picked = if t.marked.is_empty() {
                                    active == Some(i) && !self.description
                                } else {
                                    t.marked.contains(&i)
                                };
                                let icon = TYPES[n.kind].2
                                    + if picked {
                                        2
                                    } else if branch && open {
                                        1
                                    } else {
                                        0
                                    };
                                let caption = t.caption(i, &self.blocks);
                                let response = ui
                                    .add(
                                        Button::image_and_text(
                                            crate::bar::sprite(ui, 200 + icon, 16.),
                                            &caption,
                                        )
                                        .frame(false)
                                        .sense(if editable && n.section.is_some() {
                                            Sense::click_and_drag()
                                        } else {
                                            Sense::click()
                                        })
                                        .selected(picked)
                                        .truncate(),
                                    )
                                    .hint_above(&caption);
                                if let Some(target) = n.section.filter(|_| editable) {
                                    use sections::Placement;
                                    response.dnd_set_drag_payload(Drag(self.version));
                                    if response.drag_started() && !t.marked.contains(&i) {
                                        picked_row = Some((i, Modifiers::NONE));
                                    }
                                    if response
                                        .dnd_hover_payload::<Drag>()
                                        .is_some_and(|d| d.0 == self.version)
                                        && !t.marked.contains(&i)
                                    {
                                        let r = response.rect;
                                        let y = ui.input(|k| {
                                            k.pointer.interact_pos().unwrap_or(r.center()).y
                                        });
                                        let f = (y - r.top()) / r.height();
                                        let position = if f < 0.25 {
                                            Placement::Before
                                        } else if f > 0.75 {
                                            Placement::After
                                        } else {
                                            Placement::Inside
                                        };
                                        let stroke =
                                            Stroke::new(2_f32, ui.visuals().selection.stroke.color);
                                        match position {
                                            Placement::Inside => {
                                                ui.painter().rect_stroke(
                                                    r,
                                                    3.,
                                                    stroke,
                                                    StrokeKind::Inside,
                                                );
                                            }
                                            _ => {
                                                ui.painter().hline(
                                                    r.x_range(),
                                                    if position == Placement::Before {
                                                        r.top()
                                                    } else {
                                                        r.bottom()
                                                    },
                                                    stroke,
                                                );
                                            }
                                        }
                                        if response.dnd_release_payload::<Drag>().is_some() {
                                            dropped = Some((target, position));
                                        }
                                    }
                                }
                                if response.clicked() {
                                    picked_row = Some((i, ui.input(|input| input.modifiers)));
                                    jump = Some((n.block, n.cell));
                                }
                                if branch && response.double_clicked() {
                                    t.toggle(i);
                                }
                            })
                        });
                    }
                });
                if let Some((row, modifiers)) = picked_row {
                    t.pick(row, modifiers, &rows);
                    t.keyboard = !t.marked.is_empty();
                    if t.keyboard {
                        ctx.memory_mut(|m| {
                            if let Some(id) = m.focused() {
                                m.surrender_focus(id);
                            }
                        });
                    }
                }
            });
        if let Some(result) = dropped
            .map(|(target, position)| self.drop_sections(target, position))
            .or_else(|| reorder.map(|down| self.reorder_sections(down)))
            .or_else(|| movement.map(|inward| self.move_sections(inward)))
        {
            match result {
                Ok(i) => {
                    self.tree.keyboard = true;
                    return Some(i);
                }
                Err(e) => self.message = e,
            }
        }
        if let Some((i, cell)) = jump {
            self.sel = book::Selection {
                index: i,
                cell,
                ..Default::default()
            };
            if self.sel.cell.is_none()
                && self.blocks[i]
                    .table
                    .as_ref()
                    .and_then(|t| t.rows.first())
                    .is_some_and(|r| !r.cells.is_empty())
            {
                self.sel.cell = Some((0, 0));
            }
            self.go = self.sel.cell.is_some() && !self.tree.keyboard;
            self.anchor = None;
            self.description = false;
            self.code = false;
            if !self.tree.keyboard && self.blocks[i].kind == "Интервал" {
                self.go = true;
            }
            Some(i)
        } else {
            None
        }
    }
}

#[test]
fn nested_tree() {
    let xml = include_str!("../Макет-0.5.fb2");
    let blocks = parse(xml).unwrap();
    let mut t = Tree {
        hidden: defaults(),
        ..Default::default()
    };
    t.build(xml, &blocks, 1);
    let rows = t.rows(&blocks, "");
    let section = rows
        .iter()
        .find(|row| TYPES[t.nodes[row.0].kind].0 == "section")
        .unwrap()
        .0;
    assert_eq!(t.caption(section, &blocks), "У реки");
    assert!(!rows.iter().any(|r| TYPES[t.nodes[r.0].kind].0 == "p"));
    t.toggle(section);
    assert!(t.rows(&blocks, "").len() < rows.len());
    t.closed.clear();
    t.hidden.clear();
    let cells = t.rows(&blocks, "луговая");
    assert_eq!(cells.len(), 5);
    assert_eq!(t.nodes[cells.last().unwrap().0].cell, Some((1, 0)));
    t.hidden.insert("tr".into());
    assert_eq!(t.rows(&blocks, "луговая").len(), 4);
}
#[test]
fn toolbar_tree_frames() {
    let ctx = Context::default();
    book::fonts(&ctx);
    let mut ed = Editor::default();
    ed.new_book();
    check::validate(&ed.xml).unwrap();
    let xml = include_str!("../Макет-0.5.fb2").to_owned();
    ed.commit(xml).unwrap();
    ed.tree.loaded = true;
    ed.sel.index = ed.blocks.iter().position(|b| b.table.is_some()).unwrap();
    ed.sel.cell = Some((1, 1));
    for size in [vec2(1260., 820.), vec2(880., 640.)] {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            let (mut view, mut open, mut save, mut check) = (1, false, false, false);
            ed.top(ctx, 1, &mut view, &mut open, &mut save, &mut check);
            ed.extras(ctx);
            ed.tree_panel(ctx);
            CentralPanel::default().show(ctx, |ui| {
                assert!(
                    ui.available_width() > 250.,
                    "{:?}",
                    ui.available_rect_before_wrap()
                );
                ed.body(ui, 1., None)
            });
        });
        assert!(output.shapes.len() > 45);
    }
}
