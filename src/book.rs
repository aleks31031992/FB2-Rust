use super::*;
use eframe::egui::text::LayoutJob;
use std::ops::Range;

#[derive(Default)]
pub struct LayoutCache {
    key: (usize, u32, u32, bool, bool, String),
    heights: Vec<f32>,
}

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

pub(super) fn edit(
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
    let dark = ui.visuals().dark_mode;
    let emphasis = title || kind == "Подзаголовок" || kind == "Шапка";
    let size = scale
        * match kind {
            "Заголовок" | "Заголовок секции" => 23.4,
            "Эпиграф" => 17.1,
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
            } else if !dark && cell.is_none() {
                match kind {
                    "Цитата" => Color32::from_rgb(122, 92, 0),
                    "Эпиграф" => Color32::from_rgb(73, 0, 153),
                    "Автор" => Color32::from_rgb(210, 42, 42),
                    "Стих" => Color32::from_rgb(0, 128, 0),
                    "Аннотация" => Color32::from_gray(122),
                    "История" => Color32::from_rgb(80, 80, 0),
                    "Подзаголовок" => Color32::from_gray(85),
                    _ if title => Color32::WHITE,
                    _ => ui.visuals().text_color(),
                }
            } else if title || kind == "Подзаголовок" {
                ui.visuals().strong_text_color()
            } else {
                ui.visuals().text_color()
            };
            job.append(
                part,
                if start == 0
                    && matches!(kind, "Текст" | "Цитата" | "Стих" | "Аннотация" | "История")
                {
                    (3. * size).min(width * 0.25)
                } else {
                    0.
                },
                TextFormat {
                    font_id: FontId::new(if small { size * 0.72 } else { size }, family),
                    italics: has("emphasis"),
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
    let align = if r.open.contains("align=\"center\"") || title || kind == "Подзаголовок"
    {
        Align::Center
    } else if r.open.contains("align=\"right\"") || matches!(kind, "Автор" | "Эпиграф")
    {
        Align::RIGHT
    } else {
        Align::LEFT
    };
    let out = TextEdit::multiline(r)
        .id(id)
        .margin(if cell.is_some() {
            Margin::symmetric(4, 2)
        } else {
            Margin::ZERO
        })
        .frame(false)
        .desired_rows(1)
        .horizontal_align(align)
        .desired_width(f32::INFINITY)
        .layouter(&mut layout)
        .show(ui);
    nav::scroll(ui, &out, cell.is_some());
    selection::register(ui, &out, r, index, cell);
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
    // TextEdit starts a new selection on any mouse press, including the menu button.
    if sel.index == index
        && sel.cell == cell
        && !sel.range.is_empty()
        && out.response.hovered()
        && ui.input(|i| i.pointer.secondary_down() || i.pointer.secondary_released())
    {
        let mut state = out.state.clone();
        state
            .cursor
            .set_char_range(Some(nav::chars(&r.text, sel.range.clone())));
        state.store(ui.ctx(), id);
    } else if out.response.has_focus() || out.response.clicked() {
        *sel = Selection {
            index,
            cell,
            range: nav::capture(ui, &out, &r.text),
        };
    }
    let spans_here = cell.is_none()
        && ui.data(|d| {
            d.get_temp::<Option<(usize, usize)>>(Id::new("context-span"))
                .flatten()
                .is_some_and(|(a, b)| a <= index && index <= b)
        });
    if index != usize::MAX
        && (spans_here || (sel.index == index && sel.cell == cell && !sel.range.is_empty()))
    {
        out.response.context_menu(|ui| {
            for (label, key) in [
                ("Отменить", "Ctrl+Z"),
                ("Повторить", "Ctrl+Y"),
                ("", ""),
                ("Вырезать", "Ctrl+X"),
                ("Копировать", "Ctrl+C"),
                ("Вставить", "Ctrl+V"),
                ("Удалить", "Del"),
                ("", ""),
                ("Полужирный", "Ctrl+B"),
                ("Курсив", "Ctrl+I"),
                ("Зачёркнутый", ""),
                ("Верхний индекс", ""),
                ("Нижний индекс", ""),
                ("Код", ""),
                ("Снять форматирование", ""),
                ("", ""),
                ("Стихи", "Ctrl+P"),
                ("Цитата", "Alt+C"),
                ("Эпиграф", "Ctrl+N"),
                ("Преобразовать в абзацы", ""),
                ("", ""),
                ("Ссылка…", "Ctrl+L"),
                ("Сноска…", "Ctrl+W"),
                ("Убрать ссылку", "Ctrl+U"),
                ("", ""),
                ("Найти", "Ctrl+F"),
                ("Заменить…", "Ctrl+H"),
            ] {
                if label.is_empty() {
                    ui.separator();
                    continue;
                }
                if ui.add(Button::new(label).shortcut_text(key)).clicked() {
                    ui.data_mut(|d| d.insert_temp(Id::new("book-context"), label.to_owned()));
                    ui.close_menu();
                }
            }
        });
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
    let mut reveal = None;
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
                    if ui.data(|d| d.get_temp::<(usize, bool)>(id.with("scroll")).is_some()) {
                        reveal = Some(rect);
                    } else if !ui.is_rect_visible(rect) && !ui.memory(|m| m.has_focus(id)) {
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
    // Horizontal table scrolling consumes the inner target. Forward its row to the book.
    if let Some(rect) = reveal {
        if let Some(caret) = ui.data_mut(|d| {
            d.remove_temp::<Option<Rect>>(Id::new("table-caret"))
                .flatten()
        }) {
            ui.scroll_to_rect_animation(caret, Some(Align::Center), style::ScrollAnimation::none());
        } else if !ui.clip_rect().contains_rect(rect) {
            ui.scroll_to_rect_animation(rect, None, style::ScrollAnimation::none());
        }
    }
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
        ui.data_mut(|d| {
            d.insert_temp(
                Id::new("context-span"),
                self.span_bounds().map(|(a, b)| (a.0, b.0)),
            )
        });
        let page = ui.input_mut(|input| {
            if input.consume_key(Modifiers::NONE, Key::PageDown) {
                -1.
            } else if input.consume_key(Modifiers::NONE, Key::PageUp) {
                1.
            } else {
                0.
            }
        });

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
        let mut missing = None;
        let key = (
            self.version,
            ui.available_width().to_bits(),
            scale.to_bits(),
            self.prefs.block_labels,
            self.extra.lite,
            self.prefs.body.clone(),
        );
        let cache = &mut self.layout_cache;
        if cache.key != key || cache.heights.len() != self.blocks.len() {
            cache.key = key;
            cache.heights = vec![0.; self.blocks.len()];
        }
        let visible = ui.clip_rect().expand(80.);
        let mut previous_sections: &[usize] = &[];
        let mut previous_group = None;
        for (i, b) in self.blocks.iter_mut().enumerate() {
            let depth = b
                .depth
                .min(12)
                .min((ui.available_width() * 0.25 / (10. * scale)) as usize)
                .min((115. / (10. * scale)) as usize);
            let group = match b.kind.as_str() {
                "Таблица" => Some(6),
                "Рисунок" => Some(7),
                "Стих" => Some(8),
                "Подзаголовок" => Some(5),
                _ => match b.parent.as_str() {
                    "title" => Some(4),
                    "cite" => Some(9),
                    "epigraph" => Some(10),
                    "annotation" => Some(11),
                    _ => None,
                },
            }
            .map(|k| self.prefs.guide(k));
            let height = cache.heights[i];
            let y = ui.cursor().top();
            if height > 0.
                && i != self.sel.index
                && jump != Some(i)
                && (y + height < visible.top() || y > visible.bottom())
            {
                ui.add_space(height);
                previous_sections = &b.sections;
                previous_group = group.map(|color| (b.group_id, color));
                continue;
            }
            let caption = match b.kind.as_str() {
                "Таблица" => Some("таблица"),
                "Рисунок" => Some("рисунок"),
                "Стих" => Some("строфа"),
                "Подзаголовок" => Some("подзаголовок"),
                _ => match b.parent.as_str() {
                    "title" => Some("заголовок"),
                    "cite" => Some("цитата"),
                    "annotation" => Some("аннотация"),
                    "epigraph" => Some("эпиграф"),
                    _ => None,
                },
            };
            let area = Frame::new()
                .inner_margin(Margin {
                    left: (depth as f32 * 10. * scale + 12.) as i8,
                    ..Default::default()
                })
                .show(ui, |ui| {
                    if self.prefs.block_labels
                        && previous_group != group.map(|color| (b.group_id, color))
                    {
                        if let Some(label) = caption {
                            let (rect, _) = ui.allocate_exact_size(vec2(1., 10.), Sense::hover());
                            if ui.is_rect_visible(rect) {
                                ui.painter().text(
                                    rect.left_top(),
                                    Align2::LEFT_TOP,
                                    label,
                                    FontId::proportional(10.),
                                    ui.visuals().weak_text_color(),
                                );
                            }
                        }
                    }
                    for (image, img) in b.images.iter().enumerate() {
                        let response = self.extra.picture(ui, &self.xml, img);
                        if response.double_clicked() {
                            missing = Some((i, image));
                        }
                        if response.clicked() || response.double_clicked() {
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
                        let kind = if b.kind == "Интервал"
                            || b.parent == "annotation" && b.kind == "Текст"
                        {
                            b.paragraph_kind()
                        } else {
                            &b.kind
                        };
                        // Пропорции поля книги из runtime/HTML/CSS/main.css FBE Next.
                        let em = 18. * scale;
                        let dark = ui.visuals().dark_mode;
                        let (left, right, padding, fill) = match kind {
                            "Заголовок" | "Заголовок секции" => (
                                0.3,
                                0.3,
                                0.3,
                                Color32::from_gray(if dark { 60 } else { 107 }),
                            ),
                            "Подзаголовок" => {
                                (0., 0., 0.2, Color32::from_gray(if dark { 47 } else { 238 }))
                            }
                            "Цитата" => (5., 1., 0., Color32::from_rgb(255, 252, 245)),
                            "Эпиграф" => (10., 2., 0., Color32::from_rgb(248, 243, 255)),
                            "Автор" => (0., 3., 0., Color32::TRANSPARENT),
                            "Стих" => (10., 0., 0., Color32::from_rgb(214, 251, 228)),
                            "Аннотация" => (0.5, 0., 0., Color32::from_rgb(248, 248, 248)),
                            _ => (0., 0., 0., Color32::TRANSPARENT),
                        };
                        let width = ui.available_width();
                        let inset = |n: f32| (em * n).min(width * 0.32) as i8;
                        let pad = (padding * em) as i8;
                        let r = Frame::new()
                            .fill(
                                if dark
                                    && matches!(
                                        kind,
                                        "Цитата" | "Эпиграф" | "Стих" | "Аннотация" | "История"
                                    )
                                {
                                    Color32::from_gray(37)
                                } else {
                                    fill
                                },
                            )
                            .inner_margin(Margin {
                                left: inset(left),
                                right: inset(right),
                                top: pad,
                                bottom: pad,
                            })
                            .show(ui, |ui| {
                                edit(
                                    ui,
                                    &mut b.rich,
                                    Id::new(("p", self.version, i)),
                                    kind,
                                    scale,
                                    &mut self.sel,
                                    i,
                                    None,
                                )
                            })
                            .inner;
                        if r.changed() {
                            if b.rich.text.is_empty()
                                && b.rich.marks.is_empty()
                                && b.rich.open == format!("<{}p>", b.rich.prefix)
                                && matches!(
                                    b.parent.as_str(),
                                    "section" | "cite" | "epigraph" | "title" | "annotation"
                                )
                            {
                                b.rich.rename("empty-line");
                            }
                            b.refresh_line();
                            modified = true;
                        }
                        if jump == Some(i) {
                            r.scroll_to_me(Some(Align::TOP));
                        }
                    }
                })
                .response
                .rect;
            cache.heights[i] = ui.cursor().top() - y;
            let guide = |level: usize, color: Color32, starts: bool| {
                let x = area.left() + 3. + 10. * scale * level as f32;
                let top = if starts {
                    area.top()
                } else {
                    area.top() - ui.spacing().item_spacing.y
                };
                let stroke = Stroke::new(self.prefs.thickness as f32, color);
                ui.painter()
                    .line_segment([pos2(x, top), pos2(x, area.bottom())], stroke);
                if starts {
                    ui.painter()
                        .line_segment([pos2(x, top), pos2(x + 5., top)], stroke);
                }
            };
            if ui.is_rect_visible(area) {
                if (b.table.is_some() || b.kind == "Рисунок")
                    && ui.data(|d| {
                        d.get_temp::<Option<(usize, usize)>>(Id::new("context-span"))
                            .flatten()
                            .is_some_and(|(a, z)| a < i && i < z)
                    })
                {
                    ui.painter().rect_filled(
                        area,
                        1.,
                        Color32::from_rgba_unmultiplied(52, 137, 231, 60),
                    );
                }
                for (k, section) in b.sections.iter().take(depth).enumerate() {
                    guide(
                        k,
                        self.prefs.guide(k % 4),
                        previous_sections.get(k) != Some(section),
                    );
                }
                if let Some(color) = group {
                    guide(depth, color, previous_group != Some((b.group_id, color)));
                }
            }
            previous_sections = &b.sections;
            previous_group = group.map(|color| (b.group_id, color));
        }

        self.finish_span(ui);
        if page != 0. {
            ui.scroll_with_delta(vec2(0., page * ui.clip_rect().height() * 0.9));
        }
        if let Some(action) = ui.data_mut(|d| d.remove_temp::<String>(Id::new("book-context"))) {
            match action.as_str() {
                "Стихи" | "Цитата" | "Эпиграф" | "Преобразовать в абзацы" => {
                    self.message = self.command(&action).err().unwrap_or_default()
                }
                "Ссылка…" => self.start_link(),
                "Сноска…" => {
                    self.start_link();
                    self.note = true;
                }
                "Убрать ссылку" => {
                    self.message = self.set_link("").err().unwrap_or_default()
                }
                "Найти" => self.find.show(0),
                "Заменить…" => self.find.show(1),
                "Полужирный" => self.apply("strong"),
                "Курсив" => self.apply("emphasis"),
                "Отменить" => self.rollback(false),
                "Повторить" => self.rollback(true),
                "Зачёркнутый" => self.apply("strikethrough"),
                "Верхний индекс" => self.apply("sup"),
                "Нижний индекс" => self.apply("sub"),
                "Код" => self.apply("code"),
                "Снять форматирование" => self.apply("clear"),
                "Копировать" | "Вырезать" | "Удалить" if self.span_bounds().is_some() =>
                {
                    if let Some(text) = self.span_text().filter(|_| action != "Удалить") {
                        ui.ctx().copy_text(text);
                    }
                    if action != "Копировать" {
                        self.message = self.replace_span("").err().unwrap_or_default();
                    }
                }
                "Вставить" => {
                    self.go = self.span_bounds().is_none();
                    ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
                }
                _ => {
                    let sel = self.sel.clone();
                    if let Some(r) = self.selected() {
                        if let Some(text) = r.text.get(sel.range.clone()) {
                            if action != "Удалить" {
                                ui.ctx().copy_text(text.to_owned());
                            }
                            if action != "Копировать" {
                                let from = r.text[..sel.range.start].chars().count();
                                let to = from + text.chars().count();
                                let old = r.clone();
                                r.delete_char_range(from..to);
                                self.remember(Change::Text(sel.clone(), old));
                                if let Some(t) = &mut self.blocks[sel.index].table {
                                    t.changed = true;
                                }
                                self.sel.range = sel.range.start..sel.range.start;
                                self.go = true;
                                self.dirty = true;
                                self.find.reset();
                            }
                        }
                    }
                }
            }
            ui.ctx().request_repaint();
        }
        if let Some((index, image)) = missing {
            self.choose_picture(index, image);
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
        if b.table.is_some() || b.kind == "Рисунок" {
            None
        } else {
            Some(&mut b.rich)
        }
    }
    pub fn apply(&mut self, tag: &str) {
        if self.span_bounds().is_some() {
            self.format_span(tag);
            return;
        }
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
        if cmd == "Стихи"
            || cmd == "Цитата"
                && (self.span_bounds().is_some()
                    || self.blocks.get(self.sel.index).is_some_and(|b| {
                        matches!(b.parent.as_str(), "section" | "annotation")
                            && matches!(b.kind.as_str(), "Текст" | "Интервал" | "Аннотация")
                    }))
        {
            return self.wrap_lines(cmd == "Стихи");
        }
        if cmd == "Разрезать" {
            return self.split_container();
        }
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
            "Разбить" if b.kind == "Интервал" => {
                target += 1;
                format!("{}\n<{p}empty-line/>", &xml[range.clone()])
            }
            "Разбить"
                if matches!(
                    b.parent.as_str(),
                    "section" | "title" | "cite" | "epigraph" | "annotation"
                ) && r.close == format!("</{p}p>") =>
            {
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
                for part in [&mut r, &mut right] {
                    if part.text.is_empty()
                        && part.marks.is_empty()
                        && part.open == format!("<{p}p>")
                    {
                        part.rename("empty-line");
                    }
                }
                format!("{}\n{}", r.xml(), right.xml())
            }
            "Удалить интервал"
                if b.kind == "Интервал"
                    || (b.kind == "Текст"
                        && b.rich.text.is_empty()
                        && b.rich.marks.is_empty()
                        && b.rich.open == format!("<{}p>", b.rich.prefix)) =>
            {
                String::new()
            }
            "Склеить строки" => {
                let next = self.blocks.get(index + 1).ok_or("Нет следующего абзаца")?;
                if !matches!(
                    b.kind.as_str(),
                    "Текст"
                        | "Заголовок"
                        | "Заголовок секции"
                        | "Цитата"
                        | "Эпиграф"
                        | "Стих"
                ) || b.kind != next.kind
                    || r.close != next.rich.close
                    || !xml[range.end..next.range.start].trim().is_empty()
                {
                    return Err("Строки принадлежат разным блокам".into());
                }
                let tag = r.close.trim_start_matches("</");
                if next.rich.open != format!("<{tag}") {
                    return Err("У второй строки есть атрибуты. Объединение отменено".into());
                }
                range.end = next.range.end;
                r.append_inline(next.rich.clone());
                r.xml()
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
            } else if j != i && self.blocks[j].kind != "Рисунок" {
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
    // Обработка клавиш может завершиться досрочно, но панель нужна в каждом кадре.
    fn navigation_keys(&mut self, ui: &mut Ui) -> Option<&'static str> {
        let i = self.sel.index;
        let focused = ui.memory(|m| m.has_focus(Id::new(("p", self.version, i))));
        let active = ui.memory(|m| m.focused());
        if active.is_none()
            || focused
            || self
                .sel
                .cell
                .is_some_and(|(y, x)| active == Some(Id::new(("cell", self.version, i, y, x))))
        {
            let end = ui.input_mut(|input| {
                if input.consume_key(Modifiers::CTRL, Key::Home) {
                    Some(false)
                } else if input.consume_key(Modifiers::CTRL, Key::End) {
                    Some(true)
                } else {
                    None
                }
            });
            if let Some(end) = end {
                let mut blocks = self
                    .blocks
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.kind != "Рисунок");
                if let Some((index, b)) = if end {
                    blocks.next_back()
                } else {
                    blocks.next()
                } {
                    let cell = b.table.as_ref().and_then(|t| {
                        let y = if end { t.rows.len().checked_sub(1)? } else { 0 };
                        Some((
                            y,
                            if end {
                                t.rows.get(y)?.cells.len().checked_sub(1)?
                            } else {
                                0
                            },
                        ))
                    });
                    self.sel = Selection {
                        index,
                        cell,
                        ..Default::default()
                    };
                    let at = if end {
                        self.selected().map_or(0, |r| r.text.len())
                    } else {
                        0
                    };
                    self.sel.range = at..at;
                    self.go = true;
                }
                return None;
            }
        }
        if focused && ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Enter)) {
            self.message = self.structural("Разрезать").err().unwrap_or_default();
            self.go = true;
            return None;
        }
        if self.move_vertical(ui) {
            return None;
        }
        if focused && self.sel.range.is_empty() && self.sel.cell.is_none() {
            let at = self.sel.range.start;
            let end = self.blocks.get(i).is_some_and(|b| at == b.rich.text.len());
            let left = at == 0 && i > 0;
            let right = end && i + 1 < self.blocks.len();
            let movement = ui.input_mut(|input| {
                if left && input.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                    Some(i - 1)
                } else if right && input.consume_key(Modifiers::NONE, Key::ArrowRight) {
                    Some(i + 1)
                } else {
                    None
                }
            });
            if let Some(j) = movement {
                let target = &self.blocks[j];
                if target.table.is_none() && target.kind != "Рисунок" {
                    let pos = if j < i { target.rich.text.len() } else { 0 };
                    self.sel.index = j;
                    self.sel.range = pos..pos;
                    self.go = true;
                }
                return None;
            }
            if self.blocks.get(i).is_some_and(|b| b.kind != "Интервал") {
                let pair = ui.input_mut(|input| {
                    if left && input.consume_key(Modifiers::NONE, Key::Backspace) {
                        Some(i - 1)
                    } else if right && input.consume_key(Modifiers::NONE, Key::Delete) {
                        Some(i)
                    } else {
                        None
                    }
                });
                if let Some(first) = pair {
                    let original = self.sel.clone();
                    let pos = self.blocks[first].rich.text.len();
                    let interval = (first..=first + 1).find(|&j| self.blocks[j].kind == "Интервал");
                    self.sel.index = interval.unwrap_or(first);
                    let cmd = if interval.is_some() {
                        "Удалить интервал"
                    } else {
                        "Склеить строки"
                    };
                    match self.structural(cmd) {
                        Ok(()) => {
                            self.sel.index = first;
                            self.sel.range = pos..pos;
                            self.message.clear();
                        }
                        Err(err) => {
                            self.sel = original;
                            self.message = err;
                        }
                    }
                    self.go = true;
                    return None;
                }
            }
        }
        let idle = ui.memory(|m| m.focused().is_none());
        if (focused || idle)
            && self.blocks.get(i).is_some_and(|b| {
                b.kind == "Интервал"
                    || (focused
                        && b.kind == "Текст"
                        && b.rich.text.is_empty()
                        && b.rich.marks.is_empty()
                        && b.rich.open == format!("<{}p>", b.rich.prefix))
            })
            && ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Delete)
                    || input.consume_key(Modifiers::NONE, Key::Backspace)
            })
        {
            return Some("Удалить интервал");
        }
        if focused
            && self.blocks.get(i).is_some_and(|b| {
                matches!(
                    b.parent.as_str(),
                    "section" | "title" | "cite" | "epigraph" | "annotation"
                ) && (b.kind == "Интервал" || b.rich.close == format!("</{}p>", b.rich.prefix))
                    && b.rich.marks.iter().all(|m| !m.span.is_empty())
            })
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter))
        {
            return Some("Разбить");
        }
        None
    }

    pub fn tools(&mut self, ui: &mut Ui) {
        let mut action = if self.span_keys(ui) {
            None
        } else {
            self.navigation_keys(ui)
        };
        let mut style = None;
        let i = self.sel.index;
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
            if ui.button("Tx").hint_above("Снять форматирование").clicked() {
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
            if ui
                .add_enabled(
                    self.blocks.get(i).is_some_and(|b| b.heading),
                    Button::new("Соединить заголовки"),
                )
                .clicked()
            {
                action = Some("Заголовки");
            }
            if ui
                .button("¶ +")
                .hint_above("Добавить абзац после блока")
                .clicked()
            {
                action = Some("Абзац");
            }
        });
        if !self.extra.hide {
            ui.horizontal_wrapped(|ui| {
                ui.menu_button("Свойства ▾", |ui| {
                    ui.set_width(300.);
                    ScrollArea::vertical()
                        .max_height(380.)
                        .show(ui, |ui| self.properties(ui));
                });
                ui.label(&kind);
                let images = self
                    .blocks
                    .get(i)
                    .map(|b| b.images.clone())
                    .unwrap_or_default();
                for (image, href) in images.iter().enumerate() {
                    if ui
                        .add_sized(
                            [174., 22.],
                            Button::new(if href.is_empty() {
                                "Выбрать рисунок…"
                            } else {
                                href
                            })
                            .truncate(),
                        )
                        .clicked()
                    {
                        self.choose_picture(i, image);
                    }
                }
                if self.panels[2] || kind == "Рисунок" {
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
                    .hint_above("Изменить ID абзаца или ячейки")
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
                    .hint_above(href.as_deref().unwrap_or("Ctrl+K"))
                    .clicked()
                {
                    self.start_link();
                }
            });
        }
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
                        .hint_above("Протяните мышью или Shift + щелчок")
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
            if self.message.is_empty()
                && matches!(
                    cmd,
                    "Абзац" | "Разбить" | "Пустая строка" | "Удалить интервал"
                )
            {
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
                self.extra.cache.clear();
                self.extra.image_info.clear();
                self.anchor = None;
                self.sel = Default::default();
                Change::Document(std::mem::replace(&mut self.xml, xml))
            }
            Change::Text(sel, mut prev) => {
                self.sel = sel.clone();
                let Some(r) = self.selected() else { return };
                prev.changed = true;
                let old = std::mem::replace(r, prev);
                if sel.cell.is_none() {
                    self.blocks[sel.index].refresh_line();
                }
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
fn scrolling_cost() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace(
        "<p></p>",
        &"<p>Строка для замера прокрутки. <strong>Выделение</strong> и обычный текст.</p>"
            .repeat(3000),
    );
    e.blocks = parse(&e.xml).unwrap();
    let ctx = Context::default();
    fonts(&ctx);
    let mut elapsed = 0;
    for i in 0..11 {
        let now = std::time::Instant::now();
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920., 680.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ScrollArea::vertical()
                        .vertical_scroll_offset(i as f32 * 180.)
                        .show(ui, |ui| e.body(ui, 1., None));
                });
            },
        );
        if i > 0 {
            elapsed += now.elapsed().as_micros();
        }
    }
    println!("3000 paragraphs, mean {} us", elapsed / 10);
}

#[test]
fn blank_line_input_and_history() {
    let mut e = Editor::default();
    e.new_book();
    e.sel.index = 1;
    e.structural("Пустая строка").unwrap();
    let ctx = Context::default();
    fonts(&ctx);
    let id = Id::new(("p", e.version, 2usize));
    e.sel.index = 1;
    let _ = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| e.body(ui, 1., None));
    });
    let pos = ctx.read_response(id).unwrap().rect.center();
    let click = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for events in [
        vec![Event::PointerMoved(pos), click(true)],
        vec![click(false)],
        vec![Event::Text("Привет".into())],
    ] {
        let _ = ctx.run(
            RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                e.navigate(ctx);
                CentralPanel::default().show(ctx, |ui| e.body(ui, 1., None));
            },
        );
    }
    sync(&mut e.xml, &mut e.blocks);
    assert!(e.xml.contains("<p>Привет</p>"));
    e.rollback(false);
    sync(&mut e.xml, &mut e.blocks);
    assert!(e.xml.contains("<empty-line/>"));
    assert_eq!(e.blocks[2].kind, "Интервал");
    e.rollback(true);
    sync(&mut e.xml, &mut e.blocks);
    assert!(e.xml.contains("<p>Привет</p>"));
    e.sel.range = 12..12;
    e.structural("Разбить").unwrap();
    assert_eq!(e.blocks[3].kind, "Интервал");
    e.structural("Разбить").unwrap();
    assert_eq!(e.xml.matches("<empty-line/>").count(), 2);
}

#[test]
fn join_preserves_inline_and_protects_id() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace(
        "<p></p>",
        r#"<p>А</p><p><strong>Б</strong></p><p id="c">В</p>"#,
    );
    e.blocks = parse(&e.xml).unwrap();
    e.sel.index = 1;
    e.structural("Склеить строки").unwrap();
    assert!(e.xml.contains("<p>А<strong>Б</strong></p>"));
    assert!(e.structural("Склеить строки").is_err());
    e.rollback(false);
    assert_eq!(e.blocks[2].rich.text, "Б");
}

#[test]
fn selected_paragraph_becomes_section_title() {
    let mut e = Editor::default();
    e.new_book();
    let paragraph = r#"<p id="heading"><strong>Новая</strong> глава</p>"#;
    e.xml = e
        .xml
        .replace("<section>", r#"<section id="first" xml:lang="ru">"#)
        .replace("<p></p>", &format!("<p>Начало</p>{paragraph}<p>Дальше</p>"));
    let old = e.xml.clone();
    e.blocks = parse(&e.xml).unwrap();
    e.sel.index = 2;
    e.sel.range = 0..2;
    e.structural("Разрезать").unwrap();
    assert!(e.xml.contains("<strong>Н</strong>"));
    e.rollback(false);
    e.sel.index = 2;
    assert_eq!(e.xml, old);
    e.sel.range = 0..e.blocks[2].rich.text.len();
    let ctx = Context::default();
    fonts(&ctx);
    e.go = true;
    let modifiers = Modifiers::SHIFT;
    let enter = Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    for events in [vec![], vec![enter]] {
        let _ = ctx.run(
            RawInput {
                events,
                modifiers,
                ..Default::default()
            },
            |ctx| {
                TopBottomPanel::top("bar").show(ctx, |ui| e.tools(ui));
                e.navigate(ctx);
                CentralPanel::default().show(ctx, |ui| e.body(ui, 1., None));
            },
        );
    }
    assert!(e
        .xml
        .contains(&format!("<title>{paragraph}</title><p>Дальше</p>")));
    assert_eq!(e.xml.matches("id=\"first\"").count(), 1);
    assert_eq!(e.xml.matches("xml:lang=\"ru\"").count(), 2);
    assert!(e.blocks[e.sel.index].heading);
    check::validate(&e.xml).unwrap();
    e.rollback(false);
    assert_eq!(e.xml, old);
}

#[test]
fn visible_caret_does_not_scroll_on_arrows_or_delete() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace("<p></p>", &"<p>Строка</p>".repeat(80));
    e.blocks = parse(&e.xml).unwrap();
    let ctx = Context::default();
    fonts(&ctx);
    e.sel.index = 13;
    e.go = true;
    let mut offset = 0.;
    for key in [
        None,
        None,
        Some(Key::ArrowDown),
        None,
        Some(Key::Backspace),
        None,
        Some(Key::ArrowUp),
        None,
        Some(Key::End),
        Some(Key::Delete),
        None,
        None,
    ] {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(700., 500.))),
            events: key
                .into_iter()
                .map(|key| Event::Key {
                    key,
                    modifiers: Modifiers::NONE,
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
            CentralPanel::default().show(ctx, |ui| {
                offset = ScrollArea::vertical()
                    .show(ui, |ui| e.body(ui, 1., None))
                    .state
                    .offset
                    .y;
            });
        });
        assert_eq!(offset, 0., "{key:?}");
    }
    assert_eq!(e.blocks.len(), 79);
}

#[test]
fn scrolled_page_stays_put_during_repeated_keys() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace(
        "<p></p>",
        &"<p>Один</p><p><strong>Два</strong></p>".repeat(70),
    );
    e.blocks = parse(&e.xml).unwrap();
    let ctx = Context::default();
    fonts(&ctx);
    let mut baseline = None;
    e.sel.index = 35;
    e.go = true;
    for (frame, key) in [
        None,
        None,
        None,
        Some(Key::ArrowDown),
        Some(Key::ArrowDown),
        Some(Key::ArrowUp),
        Some(Key::ArrowUp),
        Some(Key::End),
        Some(Key::Delete),
        Some(Key::Delete),
        None,
        None,
    ]
    .into_iter()
    .enumerate()
    {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(850., 660.))),
            events: key
                .into_iter()
                .map(|key| Event::Key {
                    key,
                    modifiers: Modifiers::NONE,
                    pressed: true,
                    repeat: frame == 4 || frame == 9,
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
            CentralPanel::default().show(ctx, |ui| {
                let mut scroll = ScrollArea::vertical();
                if frame == 0 {
                    scroll = scroll.vertical_scroll_offset(640.);
                }
                let area = scroll.show(ui, |ui| e.body(ui, 1., None));
                if frame >= 2 {
                    let pos = (area.inner_rect.top(), area.state.offset.y);
                    assert!(pos.1 > 0.);
                    assert_eq!(*baseline.get_or_insert(pos), pos, "frame {frame}: {key:?}");
                }
            });
        });
    }
    assert_eq!(e.blocks.len(), 140);
    assert_eq!(e.blocks[35].rich.text, "Одинва");
}

#[test]
fn secondary_click_keeps_selection() {
    let mut e = Editor::default();
    e.new_book();
    let r = &mut e.blocks[1].rich;
    r.insert_text("Выделенный текст", 0);
    let ctx = Context::default();
    fonts(&ctx);
    let id = Id::new("context-check");
    let mut sel = Selection {
        index: 1,
        cell: None,
        range: 0..r.text.len(),
    };
    let mut pos = Pos2::ZERO;
    let mut opened = false;
    for frame in 0..5 {
        let mut raw = RawInput::default();
        if frame == 1 {
            nav::focus(&ctx, id, &r.text, sel.range.clone());
        }
        if frame == 2 || frame == 3 {
            raw.events.push(Event::PointerMoved(pos));
            raw.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: frame == 2,
                modifiers: Modifiers::NONE,
            });
        }
        let _ = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let resp = edit(ui, r, id, "Текст", 1., &mut sel, 1, None);
                pos = resp.rect.left_center() + vec2(12., 0.);
                opened |= resp.context_menu_opened();
            });
        });
        assert_eq!(sel.range, 0..r.text.len(), "frame {frame}");
    }
    assert!(opened);
}
