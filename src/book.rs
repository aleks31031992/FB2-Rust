use super::*;
use eframe::egui::text::LayoutJob;
use std::ops::Range;

#[derive(Default, Clone)]
pub struct Selection {
    pub index: usize,
    pub cell: Option<(usize, usize)>,
    pub range: Range<usize>,
}

#[cfg(test)]
pub fn fonts(ctx: &Context) {
    configure(ctx, &prefs::Prefs::default())
}
pub fn configure(ctx: &Context, p: &prefs::Prefs) {
    let mut fonts = FontDefinitions::default();
    let mut names = fonts.families[&FontFamily::Proportional].clone();
    for path in [
        "C:/Windows/Fonts/arialbd.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf",
    ] {
        if let Ok(data) = std::fs::read(path) {
            fonts
                .font_data
                .insert("bold".into(), FontData::from_owned(data).into());
            names.insert(0, "bold".into());
            break;
        }
    }
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), names);
    for (name, alias, family) in [
        (&p.body, "body", FontFamily::Proportional),
        (&p.code, "xml", FontFamily::Monospace),
    ] {
        let file = match name.as_str() {
            "Arial" => "C:/Windows/Fonts/arial.ttf",
            "Times New Roman" => "C:/Windows/Fonts/times.ttf",
            "Trebuchet MS" => "C:/Windows/Fonts/trebuc.ttf",
            "Lucida Console" => "C:/Windows/Fonts/lucon.ttf",
            "Consolas" => "C:/Windows/Fonts/consola.ttf",
            "Courier New" => "C:/Windows/Fonts/cour.ttf",
            "DejaVu Sans" => "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "DejaVu Sans Mono" => "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            _ => "",
        };
        let mut names = fonts.families[&family].clone();
        if let Ok(data) = std::fs::read(file) {
            fonts
                .font_data
                .insert(alias.into(), FontData::from_owned(data).into());
            names.insert(0, alias.into());
        }
        fonts.families.insert(FontFamily::Name(alias.into()), names);
    }
    ctx.set_fonts(fonts);
}

fn edit(
    ui: &mut Ui,
    r: &mut Rich,
    id: Id,
    kind: &str,
    scale: f32,
    sel: &mut Selection,
    index: usize,
    cell: Option<(usize, usize)>,
) -> Response {
    let title = kind.starts_with("Заголовок");
    let quote = matches!(kind, "Цитата" | "Эпиграф" | "Автор");
    let emphasis = title || kind == "Подзаголовок" || kind == "Шапка";
    let size = scale
        * match kind {
            "Заголовок" => 29.,
            "Заголовок секции" => 24.,
            "Подзаголовок" => 21.,
            "Ячейка" | "Шапка" => 16.,
            _ => 18.,
        };
    let marks = r.marks.clone();
    let cuts = r.cuts();
    let mut layout = |ui: &Ui, s: &str, width: f32| {
        let mut job = LayoutJob::default();
        job.wrap.max_width = width;
        let mut run = |part: &str, start: usize| {
            let has = |tag: &str| {
                marks
                    .iter()
                    .any(|m| m.tag == tag && m.span.contains(&start))
            };
            let small = has("sup") || has("sub");
            let family = if has("code") {
                FontFamily::Monospace
            } else if emphasis || has("strong") {
                FontFamily::Name("bold".into())
            } else {
                if ui.fonts(|f| f.families().contains(&FontFamily::Name("body".into()))) {
                    FontFamily::Name("body".into())
                } else {
                    FontFamily::Proportional
                }
            };
            let color = if has("a") {
                ui.visuals().hyperlink_color
            } else if title || kind == "Подзаголовок" {
                ui.visuals().strong_text_color()
            } else {
                ui.visuals().text_color()
            };
            job.append(
                part,
                0.,
                TextFormat {
                    font_id: FontId::new(if small { size * 0.72 } else { size }, family),
                    italics: quote || has("emphasis"),
                    color,
                    underline: if has("a") {
                        Stroke::new(1_f32, color)
                    } else {
                        Stroke::NONE
                    },
                    strikethrough: if has("strikethrough") {
                        Stroke::new(1_f32, color)
                    } else {
                        Stroke::NONE
                    },
                    valign: if has("sup") {
                        Align::TOP
                    } else {
                        Align::BOTTOM
                    },
                    ..Default::default()
                },
            );
        };
        if s.is_empty()
            || cuts.last() != Some(&s.len())
            || cuts.iter().any(|&i| !s.is_char_boundary(i))
        {
            run(s, 0);
        } else {
            for w in cuts.windows(2) {
                run(&s[w[0]..w[1]], w[0]);
            }
        }
        ui.fonts(|f| f.layout_job(job))
    };
    let align = if r.open.contains("align=\"center\"") || title {
        Align::Center
    } else if r.open.contains("align=\"right\"") || kind == "Автор" {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    let out = TextEdit::multiline(r)
        .id(id)
        .hint_text("¶  Пустой абзац")
        .frame(false)
        .desired_rows(1)
        .horizontal_align(align)
        .desired_width(f32::INFINITY)
        .layouter(&mut layout)
        .show(ui);
    nav::scroll(ui, &out);
    if let Some(c) = out.cursor_range {
        let row = c.primary.rcursor.row;
        ui.data_mut(|d| {
            d.insert_temp(
                id.with("edge"),
                (
                    row == 0,
                    row + 1 == out.galley.rows.len(),
                    c.primary.rcursor.column,
                ),
            )
        });
    }
    let first = out
        .galley
        .rows
        .first()
        .map_or(0, |x| x.char_count_excluding_newline());
    let last = out
        .galley
        .rows
        .last()
        .map_or(0, |x| x.char_count_excluding_newline());
    ui.data_mut(|d| d.insert_temp(id.with("lines"), (first, last)));
    if out.response.has_focus() || out.response.clicked() {
        *sel = Selection {
            index,
            cell,
            range: nav::capture(ui, &out, &r.text),
        };
    }
    out.response
}

fn table(
    ui: &mut Ui,
    t: &mut Table,
    version: usize,
    i: usize,
    scale: f32,
    sel: &mut Selection,
    anchor: &mut Option<(usize, usize, usize)>,
) -> bool {
    let mut changed = false;
    let mut target = None;
    let positions = t.positions();
    let cols = positions
        .iter()
        .zip(&t.rows)
        .map(|(xs, row)| {
            xs.last()
                .zip(row.cells.last())
                .map_or(0, |(x, c)| x + c.span("colspan"))
        })
        .max()
        .unwrap_or(1)
        .max(1);
    let width = ((ui.available_width() - 2.) / cols as f32).clamp(128. * scale, 320. * scale);
    let mut heights = vec![22. * scale + 16.; t.rows.len()];
    for (y, row) in t.rows.iter().enumerate() {
        for c in &row.cells {
            let w = width * c.span("colspan") as f32 - 22.;
            let h = c.span("rowspan").min(t.rows.len() - y);
            let font = FontId::new(16. * scale, FontFamily::Name("bold".into()));
            let needed = ui
                .fonts(|f| f.layout(c.text.clone(), font, Color32::WHITE, w))
                .size()
                .y
                + 18.;
            let extra = (needed - heights[y..y + h].iter().sum::<f32>()).max(0.);
            heights[y + h - 1] += extra;
        }
    }
    let mut ys = vec![0.];
    for h in heights {
        ys.push(ys.last().unwrap() + h);
    }
    ScrollArea::horizontal()
        .id_salt(("table", i))
        .show(ui, |ui| {
            let (_, area) = ui.allocate_space(vec2(width * cols as f32, *ys.last().unwrap()));
            for (y, row) in t.rows.iter_mut().enumerate() {
                for (j, c) in row.cells.iter_mut().enumerate() {
                    let x = positions[y][j];
                    let end = (y + c.span("rowspan")).min(ys.len() - 1);
                    let top = area.min + vec2(width * x as f32, ys[y]);
                    let rect = Rect::from_min_size(
                        top,
                        vec2(width * c.span("colspan") as f32, ys[end] - ys[y]),
                    );
                    let id = Id::new(("cell", version, i, y, j));
                    if !ui.is_rect_visible(rect) && !ui.memory(|m| m.has_focus(id)) {
                        continue;
                    }
                    let head = c.close.ends_with("th>");
                    let inside = ui.input(|inp| {
                        inp.pointer
                            .interact_pos()
                            .is_some_and(|p| rect.contains(p) && ui.clip_rect().contains(p))
                    });
                    if inside && ui.input(|inp| inp.pointer.primary_pressed()) {
                        if !ui.input(|inp| inp.modifiers.shift) || anchor.is_none_or(|a| a.0 != i) {
                            *anchor = Some((i, y, j));
                        }
                    }
                    if inside
                        && ui.input(|inp| {
                            inp.pointer.primary_down() || inp.pointer.primary_released()
                        })
                        && anchor.is_some_and(|a| a.0 == i)
                    {
                        target = Some((y, j));
                    }
                    let selected = sel.index == i
                        && sel.cell.is_some_and(|(sy, sx)| {
                            let (_, ay, ax) = anchor.filter(|a| a.0 == i).unwrap_or((i, sy, sx));
                            let col = |r, k| {
                                positions
                                    .get(r)
                                    .and_then(|v: &Vec<usize>| v.get(k))
                                    .copied()
                                    .unwrap_or(k)
                            };
                            let (a, b) = (col(ay, ax), col(sy, sx));
                            (ay.min(sy)..=ay.max(sy)).contains(&y)
                                && (a.min(b)..=a.max(b)).contains(&x)
                        });
                    let fill = if selected {
                        ui.visuals().selection.bg_fill.gamma_multiply(0.45)
                    } else if head {
                        ui.visuals().widgets.inactive.bg_fill
                    } else {
                        ui.visuals().extreme_bg_color
                    };
                    let stroke = if selected {
                        Stroke::new(2_f32, ui.visuals().hyperlink_color)
                    } else {
                        Stroke::new(1_f32, ui.visuals().weak_text_color().gamma_multiply(0.65))
                    };
                    ui.painter()
                        .rect(rect, 0., fill, stroke, StrokeKind::Inside);
                    let mut inner = rect.shrink(5.);
                    if c.open.contains("valign=\"middle\"") || c.open.contains("valign=\"bottom\"")
                    {
                        let height = ui
                            .fonts(|f| {
                                f.layout(
                                    c.text.clone(),
                                    FontId::proportional(16. * scale),
                                    Color32::WHITE,
                                    inner.width(),
                                )
                            })
                            .size()
                            .y;
                        inner.min.y += (inner.height() - height).max(0.)
                            * if c.open.contains("valign=\"bottom\"") {
                                1.
                            } else {
                                0.5
                            };
                    }
                    let mut child = ui.new_child(
                        UiBuilder::new()
                            .id_salt((i, y, j))
                            .max_rect(inner)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    child.set_clip_rect(rect.shrink(2.).intersect(ui.clip_rect()));
                    if child.input(|inp| {
                        inp.pointer.primary_clicked()
                            && inp
                                .pointer
                                .interact_pos()
                                .is_some_and(|p| child.clip_rect().contains(p))
                    }) {
                        child.memory_mut(|m| m.request_focus(id));
                    }
                    let response = edit(
                        &mut child,
                        c,
                        id,
                        if head { "Шапка" } else { "Ячейка" },
                        scale,
                        sel,
                        i,
                        Some((y, j)),
                    );
                    changed |= response.changed();
                }
            }
        });
    if let Some((y, j)) = target {
        if anchor.is_some_and(|a| a != (i, y, j)) {
            ui.memory_mut(|m| m.request_focus(Id::new(("cell", version, i, y, j))));
            *sel = Selection {
                index: i,
                cell: Some((y, j)),
                range: 0..0,
            };
        }
    }
    t.changed |= changed;
    changed
}
impl Editor {
    pub fn body(&mut self, ui: &mut Ui, scale: f32, jump: Option<usize>) {
        let mut previous = None;
        let editing = ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Text(_)
                        | Event::Paste(_)
                        | Event::Cut
                        | Event::Key { pressed: true, .. }
                        | Event::Ime(_)
                )
            })
        });
        if editing {
            let sel = self.sel.clone();
            previous = self.selected().map(|r| (sel, r.clone()));
        }
        let mut modified = false;
        for (i, b) in self.blocks.iter_mut().enumerate() {
            let depth = b.depth.min(12);
            let area =
                Frame::new()
                    .inner_margin(Margin {
                        left: (depth * 6 + 5) as i8,
                        ..Default::default()
                    })
                    .show(ui, |ui| {
                        for img in &b.images {
                            let response = self.extra.picture(ui, &self.xml, img);
                            if response.clone().interact(Sense::click()).clicked() {
                                self.sel = Selection {
                                    index: i,
                                    ..Default::default()
                                };
                                self.anchor = None;
                            }
                            if jump == Some(i) {
                                response.scroll_to_me(Some(Align::TOP));
                            }
                        }
                        if b.kind == "Рисунок" {
                            return;
                        }
                        if b.kind == "Интервал" {
                            let line = ui.horizontal(|ui| {
                                ui.selectable_label(self.sel.index == i, "¶   Пустая строка")
                                    .on_hover_text("Delete или Backspace");
                                ui.separator();
                            });
                            if jump == Some(i) {
                                line.response.scroll_to_me(Some(Align::Center));
                            }
                            if line.response.rect.contains(
                                ui.input(|i| i.pointer.interact_pos().unwrap_or(Pos2::ZERO)),
                            ) && ui.input(|i| i.pointer.primary_clicked())
                            {
                                self.sel = Selection {
                                    index: i,
                                    ..Default::default()
                                };
                                ui.memory_mut(|m| m.request_focus(Id::new("interval")));
                            }
                            return;
                        }
                        if b.kind != "Текст" {
                            ui.add_space(5.);
                            let color = if ui.visuals().dark_mode {
                                Color32::from_rgb(116, 187, 209)
                            } else {
                                Color32::from_rgb(24, 98, 126)
                            };
                            ui.label(RichText::new(&b.kind).size(11.).color(color));
                        }
                        if let Some(t) = &mut b.table {
                            if jump == Some(i) {
                                ui.scroll_to_cursor(Some(Align::TOP));
                            }
                            modified |= table(
                                ui,
                                t,
                                self.version,
                                i,
                                scale,
                                &mut self.sel,
                                &mut self.anchor,
                            );
                        } else {
                            let margin = if matches!(b.kind.as_str(), "Цитата" | "Эпиграф" | "Стих")
                            {
                                32
                            } else {
                                4
                            };
                            let r = Frame::new()
                                .inner_margin(Margin::symmetric(margin, 0))
                                .show(ui, |ui| {
                                    edit(
                                        ui,
                                        &mut b.rich,
                                        Id::new(("p", self.version, i)),
                                        &b.kind,
                                        scale,
                                        &mut self.sel,
                                        i,
                                        None,
                                    )
                                })
                                .inner;
                            modified |= r.changed();
                            if jump == Some(i) {
                                r.scroll_to_me(Some(Align::TOP));
                            }
                        }
                    })
                    .response
                    .rect;
            for (k, &section) in b.sections.iter().take(depth).enumerate() {
                let x = area.left() + 3. + 6. * k as f32;
                let color = [
                    Color32::from_rgb(60, 144, 191),
                    Color32::from_rgb(56, 167, 122),
                    Color32::from_rgb(183, 125, 66),
                    Color32::from_rgb(150, 110, 192),
                ][section % 4];
                let y = area.top() - ui.spacing().item_spacing.y;
                ui.painter().line_segment(
                    [pos2(x, y), pos2(x, area.bottom())],
                    Stroke::new(if self.sel.index == i { 3. } else { 1.5_f32 }, color),
                );
                if b.table.is_some() || b.heading {
                    ui.painter()
                        .line_segment([pos2(x, y), pos2(x + 5., y)], Stroke::new(1.5_f32, color));
                }
            }
        }

        if modified {
            self.find.reset();
            self.dirty = true;
            self.report.clear();
            self.message.clear();
            if let Some((sel, rich)) = previous {
                self.remember(Change::Text(sel, rich));
            }
        }
    }
    pub fn selected(&mut self) -> Option<&mut Rich> {
        let b = self.blocks.get_mut(self.sel.index)?;
        if let Some((y, x)) = self.sel.cell {
            return b.table.as_mut()?.rows.get_mut(y)?.cells.get_mut(x);
        }
        if b.table.is_some() || matches!(b.kind.as_str(), "Интервал" | "Рисунок") {
            None
        } else {
            Some(&mut b.rich)
        }
    }
    pub fn apply(&mut self, tag: &str) {
        let mut s = self.sel.clone();
        let Some(r) = self.selected() else { return };
        if s.range.is_empty() {
            s.range = nav::word(&r.text, s.range.start);
        }
        if s.range.is_empty()
            || !r.text.is_char_boundary(s.range.start)
            || !r.text.is_char_boundary(s.range.end)
        {
            self.message = "Сначала выделите текст в абзаце или ячейке".into();
            return;
        }
        let old = r.clone();
        r.format(s.range.clone(), tag);
        self.remember(Change::Text(s.clone(), old));
        if let Some(t) = &mut self.blocks[s.index].table {
            t.changed = true;
        }
        self.message.clear();
        self.dirty = true;
    }
    pub fn structural(&mut self, cmd: &str) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let mut xml = self.xml.clone();
        let index = self.sel.index;
        let b = self.blocks.get(index).ok_or("Выберите абзац или ячейку")?;
        let mut range = b.range.clone();
        let mut target = index;
        let old_cell = self.sel.cell;
        let mut r = b.rich.clone();
        let p = r.prefix.clone();
        let replacement = match cmd {
            "Таблица" | "Абзац" | "Пустая строка" => {
                let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
                let anchor = doc
                    .descendants()
                    .find(|n| n.is_element() && n.range() == range)
                    .ok_or("Не найден абзац")?;
                let section = anchor
                    .ancestors()
                    .find(|n| n.has_tag_name("section"))
                    .ok_or("Выберите абзац внутри секции")?;
                let child = anchor
                    .ancestors()
                    .find(|n| n.parent() == Some(section))
                    .unwrap();
                range = child.range().end..child.range().end;
                target = self.blocks.partition_point(|b| b.range.end <= range.start);
                let prefix = section
                    .lookup_prefix("http://www.gribuser.ru/xml/fictionbook/2.0")
                    .map(|s| format!("{s}:"))
                    .unwrap_or_default();
                if cmd == "Пустая строка" {
                    format!("\n<{prefix}empty-line/>")
                } else if cmd == "Абзац" {
                    format!("\n<{prefix}p></{prefix}p>")
                } else {
                    let mut t = Table {
                        open: format!("<{prefix}table>"),
                        close: format!("</{prefix}table>"),
                        ..Default::default()
                    };
                    let mut row = t.row(2);
                    for (i, c) in row.cells.iter_mut().enumerate() {
                        c.rename("th");
                        c.text = format!("Столбец {}", i + 1);
                    }
                    t.rows = vec![row, t.row(2)];
                    format!("\n{}", t.xml())
                }
            }
            "Разрезать" if b.parent == "section" && b.kind == "Текст" => {
                let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
                let n = doc
                    .descendants()
                    .find(|n| n.is_element() && n.range() == range)
                    .ok_or("Нет абзаца")?;
                let sec = n.parent_element().unwrap();
                let q = xml[sec.range()]
                    .split(|c: char| c.is_whitespace() || c == '>')
                    .next()
                    .unwrap()
                    .trim_start_matches('<');
                let start = &xml[sec.range().start..sec.first_child().unwrap().range().start];
                let mut attrs = start.to_owned();
                if let Some(a) = sec.attribute_node("id") {
                    attrs.replace_range(
                        a.range().start - sec.range().start..a.range().end - sec.range().start,
                        "",
                    );
                }
                let cut = format!(
                    "</{q}>
{attrs}"
                );
                let at = self.sel.range.start;
                if !r.text.is_char_boundary(at) || !self.sel.range.is_empty() {
                    return Err("Поставьте курсор без выделения".into());
                }
                if at == 0 {
                    if !n.prev_siblings().skip(1).any(|a| {
                        a.is_element()
                            && !matches!(
                                a.tag_name().name(),
                                "title" | "annotation" | "epigraph" | "image"
                            )
                    }) {
                        return Err("Это уже начало секции".into());
                    }
                    format!("{cut}{}", &xml[range.clone()])
                } else {
                    if r.marks
                        .iter()
                        .any(|m| m.span.is_empty() || m.open.contains("id="))
                    {
                        return Err(
                            "В абзаце есть вложенный объект или ID. Разрежьте перед абзацем."
                                .into(),
                        );
                    }
                    let mut right = r.clone();
                    let pos = r.text[..at].chars().count();
                    r.delete_char_range(pos..r.text.chars().count());
                    right.delete_char_range(0..pos);
                    right.set("id", "");
                    target = index + 1;
                    format!("{}{cut}{}", r.xml(), right.xml())
                }
            }
            "Разбить" if b.parent == "section" && b.kind == "Текст" => {
                let mut right = r.clone();
                let range = self.sel.range.clone();
                if !r.text.is_char_boundary(range.end) {
                    return Err("Установите курсор в абзаце".into());
                }
                let left = r.text[..range.start].chars().count();
                let end = r.text[..range.end].chars().count();
                let count = r.text.chars().count();
                r.delete_char_range(left..count);
                right.delete_char_range(0..end);
                right.set("id", "");
                target = index + 1;
                format!("{}\n{}", r.xml(), right.xml())
            }
            "Удалить интервал"
                if b.kind == "Интервал"
                    || (b.kind == "Текст"
                        && b.rich.text.is_empty()
                        && b.rich.marks.is_empty()
                        && !b.rich.open.contains("id=")) =>
            {
                String::new()
            }
            "Заголовки" => {
                let next = self
                    .blocks
                    .get(index + 1)
                    .filter(|n| n.heading)
                    .ok_or("Выберите первую из двух соседних строк заголовка")?;
                let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
                let first = doc
                    .descendants()
                    .find(|n| n.range() == b.range)
                    .ok_or("Нет заголовка")?;
                let second = doc
                    .descendants()
                    .find(|n| n.range() == next.range)
                    .ok_or("Нет заголовка")?;
                let gap = &xml[b.range.end..next.range.start];
                if !gap.trim().is_empty() {
                    let clean = regex::Regex::new(
                        r"^\s*</title>\s*(?:</section>\s*<section>\s*)?<title>\s*$",
                    )
                    .unwrap();
                    if !clean.is_match(gap) {
                        return Err(
                            "Между заголовками есть данные или атрибуты. Объединение отменено"
                                .into(),
                        );
                    }
                }
                if second.attributes().len() != 0 || first.parent_element().is_none() {
                    return Err("У второй строки есть атрибуты".into());
                }
                range.end = next.range.end;
                r.join(next.rich.clone());
                r.xml()
            }
            "Удалить таблицу" if b.table.is_some() => String::new(),
            _ if b.table.is_some() => {
                let mut t = b.table.clone().unwrap();
                let (y, x) = self.sel.cell.ok_or("Выберите ячейку")?;
                if matches!(cmd, "Объединить" | "Разделить") {
                    let (_, ay, ax) = self
                        .anchor
                        .filter(|a| a.0 == index)
                        .unwrap_or((index, y, x));
                    t.group((ay, ax), (y, x), cmd == "Разделить")?;
                } else {
                    if matches!(
                        cmd,
                        "Слева"
                            | "Справа"
                            | "По центру"
                            | "Шапка"
                            | "Сверху"
                            | "Посередине"
                            | "Снизу"
                    ) {
                        let (_, ay, ax) = self
                            .anchor
                            .filter(|a| a.0 == index)
                            .unwrap_or((index, y, x));
                        t.style_range((ay, ax), (y, x), cmd)?;
                    } else {
                        t.action(y, x, cmd)?;
                    }
                }
                t.xml()
            }
            "Стихи" if b.parent == "section" && b.kind == "Текст" => {
                r.rename("v");
                format!("<{p}poem><{p}stanza>{}</{p}stanza></{p}poem>", r.xml())
            }
            "Эпиграф" | "Аннотация" | "Текст" | "Цитата" | "Подзаголовок" | "Заголовок секции"
                if !matches!(b.kind.as_str(), "Интервал" | "Рисунок") =>
            {
                if b.parent != "section" {
                    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
                    let group = doc
                        .descendants()
                        .find(|n| n.is_element() && n.range() == range)
                        .and_then(|n| n.parent_element())
                        .ok_or("Нет секции")?;
                    if !matches!(b.parent.as_str(), "title" | "cite")
                        || !group
                            .parent_element()
                            .is_some_and(|a| a.has_tag_name("section"))
                        || group.attributes().len() != 0
                        || group.children().any(|n| {
                            n.range() != range
                                && (!n.is_text() || !n.text().unwrap_or("").trim().is_empty())
                        })
                    {
                        return Err("Для смены типа выберите отдельный абзац секции".into());
                    }
                    range = group.range();
                }
                r.rename(if cmd == "Подзаголовок" {
                    "subtitle"
                } else {
                    "p"
                });
                let tag = match cmd {
                    "Цитата" => "cite",
                    "Эпиграф" => "epigraph",
                    "Аннотация" => "annotation",
                    "Заголовок секции" => "title",
                    _ => "",
                };
                if tag == "title" {
                    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
                    let child = doc
                        .descendants()
                        .find(|n| n.is_element() && n.range() == range)
                        .ok_or("Нет секции")?;
                    if child
                        .prev_siblings()
                        .skip(1)
                        .any(|n| n.is_element() && !n.has_tag_name("image"))
                    {
                        return Err("Заголовок секции должен быть в её начале. В середине используйте подзаголовок.".into());
                    }
                }
                if tag.is_empty() {
                    r.xml()
                } else {
                    format!("<{p}{tag}>{}</{p}{tag}>", r.xml())
                }
            }
            _ => return Err("Выберите подходящий абзац или ячейку".into()),
        };
        xml.replace_range(range, &replacement);
        let blocks = parse(&xml)?;
        self.remember(Change::Document(self.xml.clone()));
        let chosen = if cmd == "Объединить" {
            self.anchor
                .zip(old_cell)
                .map(|((_, ay, ax), (y, x))| (ay.min(y), ax.min(x)))
        } else {
            old_cell
        };
        if !matches!(
            cmd,
            "Слева" | "Справа" | "По центру" | "Шапка" | "Сверху" | "Посередине" | "Снизу"
        ) {
            self.anchor = None;
        }
        self.find.reset();
        self.xml = xml;
        self.blocks = blocks;
        self.dirty = true;
        self.version += 1;
        self.sel = Selection {
            index: target.min(self.blocks.len().saturating_sub(1)),
            ..Default::default()
        };
        if let Some(t) = self
            .blocks
            .get(self.sel.index)
            .and_then(|b| b.table.as_ref())
        {
            let (y, x) = chosen.unwrap_or_default();
            let y = y.min(t.rows.len().saturating_sub(1));
            if let Some(row) = t.rows.get(y).filter(|r| !r.cells.is_empty()) {
                self.sel.cell = Some((y, x.min(row.cells.len() - 1)));
            }
        }
        Ok(())
    }
}

impl Editor {
    fn move_vertical(&mut self, ui: &Ui) -> bool {
        let i = self.sel.index;
        let id = |j: usize, c: Option<(usize, usize)>| {
            if let Some((y, x)) = c {
                Id::new(("cell", self.version, j, y, x))
            } else {
                Id::new(("p", self.version, j))
            }
        };
        let current = id(i, self.sel.cell);
        if !ui.memory(|m| m.has_focus(current)) || !self.sel.range.is_empty() {
            return false;
        }
        let Some((top, bottom, col)) =
            ui.data(|d| d.get_temp::<(bool, bool, usize)>(current.with("edge")))
        else {
            return false;
        };
        let up = if top && ui.input_mut(|v| v.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            true
        } else if bottom && ui.input_mut(|v| v.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            false
        } else {
            return false;
        };
        let mut j = i;
        let mut row = self.sel.cell.map(|(y, _)| y);
        loop {
            if let Some(t) = self.blocks[j].table.as_ref() {
                let next = match row {
                    Some(y) => {
                        if up {
                            y.checked_sub(1)
                        } else {
                            Some(y + 1)
                        }
                    }
                    None => {
                        if up {
                            t.rows.len().checked_sub(1)
                        } else {
                            Some(0)
                        }
                    }
                };
                if let Some(y) = next.filter(|&y| y < t.rows.len()) {
                    row = Some(y);
                    let cells = &t.rows[y].cells;
                    if cells.is_empty() {
                        continue;
                    }
                    let x = self.sel.cell.map_or(0, |c| c.1).min(cells.len() - 1);
                    self.sel.cell = Some((y, x));
                    break;
                }
            } else if j != i && !matches!(self.blocks[j].kind.as_str(), "Рисунок" | "Интервал")
            {
                self.sel.cell = None;
                break;
            }
            row = None;
            let Some(next) = (if up { j.checked_sub(1) } else { Some(j + 1) })
                .filter(|&k| k < self.blocks.len())
            else {
                return false;
            };
            j = next;
        }
        self.sel.index = j;
        let target = id(j, self.sel.cell);
        let (first, last) = ui
            .data(|d| d.get_temp::<(usize, usize)>(target.with("lines")))
            .unwrap_or_default();
        if let Some(r) = self.selected() {
            let pos = if up {
                r.text.chars().count().saturating_sub(last) + col.min(last)
            } else {
                col.min(first)
            };
            let at = r.byte_index_from_char_index(pos);
            self.sel.range = at..at;
        }
        self.anchor = None;
        self.go = true;
        true
    }
    pub fn tools(&mut self, ui: &mut Ui) {
        let mut style = None;
        let mut action = None;
        let i = self.sel.index;
        let focused = ui.memory(|m| m.has_focus(Id::new(("p", self.version, i))));
        if focused && ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Enter)) {
            self.message = self.structural("Разрезать").err().unwrap_or_default();
            self.go = true;
            return;
        }
        if self.move_vertical(ui) {
            return;
        }
        if focused && self.sel.range.is_empty() && self.sel.cell.is_none() {
            let at = self.sel.range.start;
            let before = at == 0 && i > 0 && self.blocks[i - 1].kind == "Интервал";
            let after = self.blocks.get(i).is_some_and(|b| at == b.rich.text.len())
                && self.blocks.get(i + 1).is_some_and(|b| b.kind == "Интервал");
            let neighbor = ui.input_mut(|input| {
                if before && input.consume_key(Modifiers::NONE, Key::Backspace) {
                    Some(i - 1)
                } else if after && input.consume_key(Modifiers::NONE, Key::Delete) {
                    Some(i + 1)
                } else {
                    None
                }
            });
            if let Some(j) = neighbor {
                let mut sel = self.sel.clone();
                self.sel.index = j;
                let result = self.structural("Удалить интервал");
                if result.is_ok() && j < i {
                    sel.index -= 1;
                }
                self.sel = sel;
                self.go = true;
                self.message = result.err().unwrap_or_default();
                return;
            }
        }
        let idle = ui.memory(|m| m.focused().is_none() || m.has_focus(Id::new("interval")));
        if (focused || idle)
            && self.blocks.get(i).is_some_and(|b| {
                b.kind == "Интервал"
                    || (focused
                        && b.kind == "Текст"
                        && b.rich.text.is_empty()
                        && b.rich.marks.is_empty()
                        && !b.rich.open.contains("id="))
            })
            && ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Delete)
                    || input.consume_key(Modifiers::NONE, Key::Backspace)
            })
        {
            action = Some("Удалить интервал");
        }
        if focused
            && self.blocks.get(i).is_some_and(|b| {
                b.kind == "Текст"
                    && b.parent == "section"
                    && b.rich.marks.iter().all(|m| !m.span.is_empty())
            })
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter))
        {
            action = Some("Разбить");
        }
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::CTRL, Key::B) {
                style = Some("strong");
            }
            if i.consume_key(Modifiers::CTRL, Key::I) {
                style = Some("emphasis");
            }
        });
        let kind = self
            .blocks
            .get(self.sel.index)
            .map(|b| b.kind.clone())
            .unwrap_or_default();
        let selection = self.sel.range.clone();
        let active = self
            .selected()
            .map(|r| {
                r.marks
                    .iter()
                    .filter(|m| m.span.start <= selection.start && m.span.end >= selection.end)
                    .map(|m| m.tag.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ComboBox::from_id_salt("style")
                .selected_text(&kind)
                .width(150.)
                .show_ui(ui, |ui| {
                    for label in ["Текст", "Заголовок секции", "Подзаголовок", "Цитата"]
                    {
                        if ui.selectable_label(kind == label, label).clicked() {
                            action = Some(label);
                        }
                    }
                });
            ui.separator();
            for (icon, tag, tip) in [
                (17, "strong", "Полужирный  Ctrl+B"),
                (18, "emphasis", "Курсив  Ctrl+I"),
                (19, "sup", "Верхний индекс"),
                (20, "sub", "Нижний индекс"),
                (21, "strikethrough", "Зачёркнутый"),
                (22, "code", "Код"),
            ] {
                if bar::tool(ui, icon, tip, active.iter().any(|a| a == tag), true) {
                    style = Some(tag);
                }
            }
            if ui
                .button("Tx")
                .on_hover_text("Снять форматирование")
                .clicked()
            {
                style = Some("clear");
            }
            ui.separator();
            for (n, title) in [
                (27, "Текст"),
                (28, "Подзаголовок"),
                (132, "Цитата"),
                (133, "Таблица"),
            ] {
                if bar::tool(ui, n, title, kind == title, true) {
                    action = Some(title);
                }
            }
            if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
                self.start_link();
            }
            if self.blocks.get(i).is_some_and(|b| b.heading)
                && ui.button("Соединить заголовки").clicked()
            {
                action = Some("Заголовки");
            }
            if ui
                .button("¶ +")
                .on_hover_text("Добавить абзац после блока")
                .clicked()
            {
                action = Some("Абзац");
            }
            if self.panels[2] {
                return;
            }
            let sel = self.sel.range.clone();
            let (id, href) = self
                .selected()
                .map(|r| (r.id_value(), r.href(sel)))
                .unwrap_or_default();
            ui.separator();
            ui.label("ID");
            if ui
                .add_sized(
                    [108., 21.],
                    Button::new(id.as_deref().unwrap_or("—")).truncate(),
                )
                .on_hover_text("Изменить ID абзаца или ячейки")
                .clicked()
                && self.selected().is_some()
            {
                self.id_edit = Some(id.unwrap_or_default());
            }
            ui.label("Ссылка");
            if ui
                .add_sized(
                    [160., 21.],
                    Button::new(href.as_deref().unwrap_or("Добавить…")).truncate(),
                )
                .on_hover_text(href.as_deref().unwrap_or("Ctrl+K"))
                .clicked()
            {
                self.start_link();
            }
        });
        if !self.panels[3] && self.sel.cell.is_some() {
            ui.horizontal_wrapped(|ui| {
                for (n, title) in [
                    (300, "Строка выше"),
                    (301, "+ Строка"),
                    (302, "− Строка"),
                    (303, "Столбец слева"),
                    (304, "+ Столбец"),
                    (305, "− Столбец"),
                    (306, "Удалить таблицу"),
                    (307, "Шапка"),
                ] {
                    if bar::tool(ui, n, title, false, true) {
                        action = Some(title);
                    }
                }
                for cmd in ["Слева", "По центру", "Справа"] {
                    if ui.button(cmd).clicked() {
                        action = Some(cmd);
                    }
                }
                for label in ["Объединить", "Разделить"] {
                    if ui
                        .button(label)
                        .on_hover_text("Протяните мышью или Shift + щелчок")
                        .clicked()
                    {
                        action = Some(label);
                    }
                }
                ui.menu_button("Ячейки", |ui| {
                    for cmd in ["Вправо", "Вниз", "Удалить таблицу"] {
                        let label = if matches!(cmd, "Вправо" | "Вниз") {
                            format!("Объединить {}", cmd.to_lowercase())
                        } else {
                            cmd.into()
                        };
                        if ui.button(label).clicked() {
                            action = Some(cmd);
                            ui.close_menu();
                        }
                    }
                });
            });
        }
        if let Some(tag) = style {
            self.apply(tag);
        }
        if let Some(cmd) = action {
            if (cmd.starts_with('−') || cmd == "Удалить таблицу")
                && rfd::MessageDialog::new()
                    .set_title("Удаление")
                    .set_description("Удалить вместе с содержимым?")
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show()
                    != rfd::MessageDialogResult::Yes
            {
                return;
            }
            self.message = self.structural(cmd).err().unwrap_or_default();
            if self.message.is_empty() && matches!(cmd, "Абзац" | "Разбить") {
                let id = Id::new(("p", self.version, self.sel.index));
                let mut state = text_edit::TextEditState::default();
                state
                    .cursor
                    .set_char_range(Some(text::CCursorRange::one(text::CCursor::new(0))));
                state.store(ui.ctx(), id);
                ui.memory_mut(|m| m.request_focus(id));
            }
        }
    }
}

pub enum Change {
    Text(Selection, Rich),
    Document(String),
}
impl Editor {
    pub fn remember(&mut self, c: Change) {
        self.report.clear();
        self.redo.clear();
        self.undo.push(c);
        while self.undo.len() > 1
            && (self.undo.len() > 150
                || self
                    .undo
                    .iter()
                    .map(|c| match c {
                        Change::Document(x) => x.len(),
                        Change::Text(_, r) => r.text.len(),
                    })
                    .sum::<usize>()
                    > 64 * 1024 * 1024)
        {
            self.undo.remove(0);
        }
    }
    pub fn rollback(&mut self, redo: bool) {
        let Some(change) = (if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        }) else {
            return;
        };
        let inverse = match change {
            Change::Document(xml) => {
                sync(&mut self.xml, &mut self.blocks);
                let Ok(blocks) = parse(&xml) else { return };
                self.blocks = blocks;
                self.info = description(&xml);
                self.covers = extras::covers(&xml);
                self.anchor = None;
                self.sel = Default::default();
                Change::Document(std::mem::replace(&mut self.xml, xml))
            }
            Change::Text(sel, mut prev) => {
                self.sel = sel.clone();
                let Some(r) = self.selected() else { return };
                prev.changed = true;
                let old = std::mem::replace(r, prev);
                if let Some(t) = &mut self.blocks[sel.index].table {
                    t.changed = true;
                }
                Change::Text(sel, old)
            }
        };
        if redo {
            self.undo.push(inverse)
        } else {
            self.redo.push(inverse)
        }
        self.find.reset();
        self.dirty = true;
        self.version += 1;
        self.report.clear();
        self.message.clear();
    }
}

#[test]
fn edit_table_and_undo() {
    let xml = include_str!("../Пример.fb2").to_owned();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    ed.sel.index = 1;
    ed.structural("Таблица").unwrap();
    ed.sel.index = 2;
    ed.sel.cell = Some((0, 0));
    ed.structural("+ Столбец").unwrap();
    ed.structural("+ Строка").unwrap();
    ed.structural("Вправо").unwrap();
    check::validate(&ed.xml).unwrap();
    ed.structural("Разделить").unwrap();
    ed.structural("Вниз").unwrap();
    ed.structural("Разделить").unwrap();
    ed.structural("Удалить таблицу").unwrap();
    assert!(ed.blocks[2].table.is_none());
    ed.rollback(false);
    assert_eq!(ed.blocks[2].table.as_ref().unwrap().rows.len(), 3);
    check::validate(&ed.xml).unwrap();
    ed.rollback(true);
    assert!(ed.blocks[2].table.is_none());
}

#[test]
fn visual_demo() {
    let xml = include_str!("../Макет.fb2").to_owned();
    check::validate(&xml).unwrap();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    let ctx = Context::default();
    fonts(&ctx);
    let output = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            ed.tools(ui);
            ed.body(ui, 1., None);
        });
    });
    assert!(output.shapes.len() > 10);
}

#[test]
fn paragraphs() {
    let xml = include_str!("../Пример.fb2").to_owned();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    ed.sel.index = 1;
    ed.structural("Цитата").unwrap();
    assert_eq!(ed.blocks[1].kind, "Цитата");
    ed.structural("Подзаголовок").unwrap();
    ed.structural("Текст").unwrap();
    ed.sel.range = 2..2;
    ed.structural("Разбить").unwrap();
    assert_eq!(ed.blocks[1].rich.text, "С");
    assert_eq!(ed.blocks[2].rich.text.chars().next(), Some(' '));
    check::validate(&ed.xml).unwrap();
}

#[test]
fn headings_and_format() {
    let xml = include_str!("../Пример.fb2").replace("У реки</p>", "У реки</p><p>Часть 1</p>");
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    ed.structural("Заголовки").unwrap();
    assert_eq!(ed.blocks[0].rich.text, "У реки Часть 1");
    ed.sel.range = 5..5;
    ed.apply("strong");
    sync(&mut ed.xml, &mut ed.blocks);
    assert!(ed.xml.contains("<strong>реки</strong>"));
    check::validate(&ed.xml).unwrap();
}
#[test]
fn grid_merge() {
    let xml = include_str!("../Макет.fb2").to_owned();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    let i = ed.blocks.iter().position(|b| b.table.is_some()).unwrap();
    ed.sel.index = i;
    ed.sel.cell = Some((2, 1));
    ed.anchor = Some((i, 1, 0));
    ed.structural("Объединить").unwrap();
    assert!(ed.xml.contains("colspan=\"2\""));
    assert!(ed.xml.contains("rowspan=\"2\""));
    check::validate(&ed.xml).unwrap();
    ed.structural("Разделить").unwrap();
    assert!(ed.blocks[i].table.as_ref().unwrap().rectangular());
}

#[test]
fn shift_cells() {
    let ctx = Context::default();
    fonts(&ctx);
    let mut t = parse(include_str!("../Макет.fb2"))
        .unwrap()
        .into_iter()
        .find_map(|b| b.table)
        .unwrap();
    let mut sel = Selection::default();
    let mut anchor = None;
    let mut frame = |point: Pos2, pressed: bool, shift: bool| {
        let modifiers = Modifiers {
            shift,
            ..Default::default()
        };
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(740., 400.))),
            modifiers,
            events: vec![
                Event::PointerMoved(point),
                Event::PointerButton {
                    pos: point,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers,
                },
            ],
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                table(ui, &mut t, 1, 0, 1., &mut sel, &mut anchor);
            });
        });
    };
    for (point, shift) in [(pos2(45., 26.), false), (pos2(320., 69.), true)] {
        frame(point, true, shift);
        frame(point, false, shift);
    }
    assert_eq!(anchor, Some((0, 0, 0)));
    assert_eq!(sel.cell, Some((1, 1)));
}

#[test]
fn interval_keyboard() {
    for key in [Key::Backspace, Key::Delete] {
        let xml = include_str!("../Макет-0.4.fb2").to_owned();
        let mut ed = Editor {
            blocks: parse(&xml).unwrap(),
            xml,
            ..Default::default()
        };
        let ctx = Context::default();
        fonts(&ctx);
        ed.sel.index = ed.blocks.iter().position(|b| b.kind == "Интервал").unwrap();
        let input = RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| ed.tools(ui));
        });
        assert!(!ed.xml.contains("empty-line"));
        ed.rollback(false);
        assert!(ed.xml.contains("empty-line"));
    }
}

#[test]
fn keyboard_across_paragraphs() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace("<p></p>", "<p>Один</p><p>Два</p>");
    e.blocks = parse(&e.xml).unwrap();
    e.sel.index = 2;
    e.sel.range = 2..2;
    e.go = true;
    let ctx = Context::default();
    fonts(&ctx);
    for (key, modifiers, index) in [
        (None, Modifiers::NONE, 2),
        (Some(Key::ArrowUp), Modifiers::NONE, 1),
        (Some(Key::ArrowDown), Modifiers::NONE, 2),
        (Some(Key::Enter), Modifiers::SHIFT, 3),
    ] {
        let mut raw = RawInput {
            modifiers,
            events: key
                .into_iter()
                .map(|key| Event::Key {
                    key,
                    modifiers,
                    pressed: true,
                    repeat: false,
                    physical_key: None,
                })
                .collect(),
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut e, &ctx, &mut raw);
        let _ = ctx.run(raw, |ctx| {
            e.restore_arrows(ctx);
            TopBottomPanel::top("bar").show(ctx, |ui| e.tools(ui));
            e.navigate(ctx);
            CentralPanel::default().show(ctx, |ui| e.body(ui, 1., None));
        });
        assert_eq!(e.sel.index, index, "{key:?}");
    }
    assert_eq!(e.xml.matches("<section>").count(), 2);
}

#[test]
fn scrolling_cost(){
let mut e=Editor::default();e.new_book();
e.xml=e.xml.replace("<p></p>",&"<p>Строка для замера прокрутки. <strong>Выделение</strong> и обычный текст.</p>".repeat(3000));e.blocks=parse(&e.xml).unwrap();
let ctx=Context::default();fonts(&ctx);
let mut elapsed=0;
for i in 0..11{
let now=std::time::Instant::now();
let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(920.,680.))),..Default::default()},|ctx|{CentralPanel::default().show(ctx,|ui|{
ScrollArea::vertical().vertical_scroll_offset(i as f32 *180.).show(ui,|ui|e.body(ui,1.,None));});});
if i>0{elapsed+=now.elapsed().as_micros();}
}
println!("3000 paragraphs, mean {} us",elapsed/10);
}
