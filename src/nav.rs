use super::*;
use book::Selection;
use regex::Regex;
use std::ops::Range;
use std::sync::LazyLock;
use text::{CCursor, CCursorRange};
static WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{L}\p{M}\d_]+(?:[-’'][\p{L}\p{M}\d_]+)*").unwrap());
static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[.!?…]+[»”")]*\s+|\n+"#).unwrap());

pub fn word(s: &str, p: usize) -> Range<usize> {
    WORD.find_iter(s)
        .find(|m| m.start() <= p && m.end() >= p)
        .map(|m| m.range())
        .unwrap_or(p..p)
}
fn sentence(s: &str, p: usize) -> Range<usize> {
    let mut a = 0;
    for m in END.find_iter(s) {
        if p < m.end() {
            return a..s[..m.end()].trim_end().len().max(a);
        }
        a = m.end()
    }
    a..s.len()
}
pub(super) fn chars(s: &str, r: Range<usize>) -> CCursorRange {
    let pos = |n| CCursor::new(s[..s.floor_char_boundary(n)].chars().count());
    CCursorRange::two(pos(r.start), pos(r.end))
}
pub fn capture(ui: &Ui, out: &text_edit::TextEditOutput, s: &str) -> Range<usize> {
    let at = |n: usize| s.char_indices().nth(n).map_or(s.len(), |(i, _)| i);
    if out.response.double_clicked() || out.response.triple_clicked() {
        if let Some(pos) = out.response.interact_pointer_pos() {
            let p = at(out
                .galley
                .cursor_from_pos(pos - out.galley_pos)
                .ccursor
                .index);
            let r = if out.response.triple_clicked() {
                sentence(s, p)
            } else {
                word(s, p)
            };
            let mut state = out.state.clone();
            state.cursor.set_char_range(Some(chars(s, r.clone())));
            state.store(ui.ctx(), out.response.id);
            ui.ctx().request_repaint();
            return r;
        }
    }
    let r = out
        .cursor_range
        .map(|c| c.as_sorted_char_range())
        .unwrap_or_default();
    at(r.start)..at(r.end)
}

pub fn focus(ctx: &Context, id: Id, s: &str, r: Range<usize>) {
    let mut state = text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let target = chars(s, r);
    state.cursor.set_char_range(Some(target));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
    ctx.data_mut(|d| {
        d.insert_temp(
            id.with("scroll"),
            (
                target.primary.index,
                target.primary.index != target.secondary.index,
            ),
        )
    });
}
pub fn scroll(ui: &Ui, out: &text_edit::TextEditOutput, cell: bool) {
    search::paint(ui, out);
    if let Some((at, selection)) = ui
        .ctx()
        .data_mut(|d| d.remove_temp::<(usize, bool)>(out.response.id.with("scroll")))
    {
        // A separate search window may own focus, so cursor_range can be absent.
        let cursor = out.galley.from_ccursor(CCursor::new(at));
        let caret = out
            .galley
            .pos_from_cursor(&cursor)
            .translate(out.galley_pos.to_vec2());
        if cell && selection {
            ui.data_mut(|d| d.insert_temp(Id::new("table-caret"), Some(caret)));
        }
        if selection || !ui.clip_rect().contains_rect(caret) {
            ui.scroll_to_rect_animation(
                caret,
                selection.then_some(Align::Center),
                style::ScrollAnimation::none(),
            );
            ui.ctx().request_repaint();
        }
    } else if out.response.changed() && ui.input(|i| i.key_pressed(Key::Delete)) {
        // Replace TextEdit's automatic scroll target when deleting in place.
        ui.scroll_to_rect_animation(
            Rect::from_center_size(ui.clip_rect().center(), Vec2::ZERO),
            None,
            style::ScrollAnimation::none(),
        );
    }
}

fn locations(xml: &str, n: roxmltree::Node) -> Vec<usize> {
    let mut v = vec![];
    for t in n.descendants().filter(|n| n.is_text()) {
        let mut i = t.range().start;
        let cdata = xml[i..].starts_with("<![CDATA[");
        if cdata {
            i += 9;
        }
        for ch in t.text().unwrap_or("").chars() {
            if i >= xml.len() || !xml.is_char_boundary(i) {
                break;
            }
            v.push(i);
            if !cdata && xml[i..].starts_with('&') {
                i += xml[i..].find(';').unwrap_or(0) + 1;
            } else if xml[i..].starts_with("\r\n") {
                i += 2;
            } else {
                i += ch.len_utf8();
            }
        }
    }
    v.push(n.descendants().filter(|n| n.is_text()).last().map_or_else(
        || n.range().start + xml[n.range()].find('>').unwrap_or(0),
        |t| t.range().end,
    ));
    v
}
pub fn map(
    xml: &str,
    blocks: &[Block],
    sel: &mut Selection,
    source: &mut Range<usize>,
    to_code: bool,
) {
    if blocks.is_empty() {
        return;
    }
    let Ok(doc) = roxmltree::Document::parse(xml) else {
        return;
    };
    if !to_code {
        sel.index = blocks
            .partition_point(|b| b.range.end <= source.start)
            .min(blocks.len() - 1);
        sel.cell = None;
    }
    let Some(b) = blocks.get(sel.index) else {
        return;
    };
    let Some(mut n) = doc
        .descendants()
        .find(|n| n.is_element() && n.range() == b.range)
    else {
        return;
    };
    let mut rich = &b.rich;
    if let Some(t) = &b.table {
        let cells = n
            .children()
            .filter(|n| n.has_tag_name("tr"))
            .enumerate()
            .flat_map(|(y, row)| {
                row.children()
                    .filter(|n| n.is_element())
                    .enumerate()
                    .map(move |(x, n)| ((y, x), n))
            });
        let Some((cell, node)) = cells.min_by_key(|(c, v)| {
            if to_code {
                usize::from(Some(*c) != sel.cell)
            } else {
                source
                    .start
                    .abs_diff(source.start.clamp(v.range().start, v.range().end))
            }
        }) else {
            return;
        };
        sel.cell = Some(cell);
        n = node;
        rich = &t.rows[cell.0].cells[cell.1];
    }
    let v = locations(xml, n);
    let s = &rich.text;
    if to_code {
        let f = |i| {
            v[s[..s.floor_char_boundary(i)]
                .chars()
                .count()
                .min(v.len() - 1)]
        };
        let start = f(sel.range.start);
        let mut end = f(sel.range.end);
        if !sel.range.is_empty() {
            for t in n.descendants().filter(|t| t.is_text()) {
                let stop = t.range().end;
                if stop > start
                    && stop < end
                    && xml[stop..end].starts_with('<')
                    && s[..s.floor_char_boundary(sel.range.end)].chars().count()
                        == v.partition_point(|&p| p < stop)
                {
                    end = stop;
                    break;
                }
            }
        }
        *source = start..end;
    } else {
        let f = |i| {
            s.char_indices()
                .nth(v.partition_point(|&p| p < i))
                .map_or(s.len(), |(p, _)| p)
        };
        sel.range = f(source.start)..f(source.end);
    }
}
pub fn diagnostic(line: &str, xml: &str) -> Option<usize> {
    static POS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+):(\d+)").unwrap());
    let c = POS.captures(line)?;
    let row = c[1].parse::<usize>().ok()?.checked_sub(1)?;
    let col = c[2].parse::<usize>().ok()?.saturating_sub(1);
    let mut start = 0;
    for l in xml.split_inclusive('\n').take(row) {
        start += l.len();
    }
    let mut n = 0;
    for ch in xml[start..].chars() {
        if ch == '\n' || n >= col {
            break;
        }
        n += ch.len_utf16();
        start += ch.len_utf8();
    }
    Some(start)
}

fn code_family(ui: &Ui) -> FontFamily {
    let family = FontFamily::Name("xml".into());
    if ui.fonts(|f| f.families().contains(&family)) {
        family
    } else {
        FontFamily::Monospace
    }
}
fn highlight(ui: &Ui, s: &str, w: f32, size: f32) -> std::sync::Arc<Galley> {
    static TOK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?s)<!--.*?-->|<!\[CDATA\[.*?\]\]>|<\?.*?\?>|</?[\w:.-]+|/?>|&[#\w]+;|"[^"]*"|'[^']*'|[\w:.-]+\s*="#).unwrap()
    });
    let family = code_family(ui);
    let mut job = text::LayoutJob::default();
    job.wrap.max_width = w;
    let dark = ui.visuals().dark_mode;
    let mut put = |s: &str, col: u32| {
        let color = if col == 0 {
            ui.visuals().text_color()
        } else {
            Color32::from_rgb((col >> 16) as u8, (col >> 8) as u8, col as u8)
        };
        job.append(
            s,
            0.,
            TextFormat {
                font_id: FontId::new(size, family.clone()),
                color,
                ..Default::default()
            },
        );
    };
    let mut last = 0;
    let mut tag = false;
    for m in TOK.find_iter(s) {
        let t = m.as_str();
        let col = if t.starts_with("<!") || t.starts_with("<?") {
            if dark {
                0x91a598
            } else {
                0x687a72
            }
        } else if t.starts_with('<') || t.ends_with('>') {
            tag = t.starts_with('<');
            if dark {
                0x7dcaff
            } else {
                0x0757af
            }
        } else if t.starts_with('&') {
            if dark {
                0xf39ec5
            } else {
                0xa22466
            }
        } else if !tag {
            continue;
        } else if t.ends_with('=') {
            if dark {
                0xf8c477
            } else {
                0x9a4500
            }
        } else if dark {
            0x8ddda5
        } else {
            0x087047
        };
        put(&s[last..m.start()], 0);
        put(t, col);
        last = m.end();
    }
    put(&s[last..], 0);
    ui.fonts(|f| f.layout_job(job))
}
impl Editor {
    pub fn navigate(&mut self, ctx: &Context) {
        if !self.go {
            return;
        }
        self.go = false;
        self.span = Default::default();
        if self.code {
            self.folds.expand(&self.xml);
            focus(
                ctx,
                Id::new(("source", self.version)),
                &self.xml,
                self.source.clone(),
            );
        } else {
            let sel = self.sel.clone();
            let id = if let Some((y, x)) = sel.cell {
                Id::new(("cell", self.version, sel.index, y, x))
            } else {
                Id::new(("p", self.version, sel.index))
            };
            if let Some(r) = self.selected() {
                focus(ctx, id, &r.text, sel.range);
            }
        }
    }
    pub fn code_history(&mut self, ctx: &Context, redo: bool) {
        let id = Id::new(("source", self.version));
        let Some(mut state) = text_edit::TextEditState::load(ctx, id) else {
            return;
        };
        let mut undo = state.undoer();
        let now = (chars(&self.xml, self.source.clone()), self.xml.clone());
        let result = if redo {
            undo.redo(&now)
        } else {
            undo.undo(&now)
        };
        if let Some((c, s)) = result {
            self.xml = s.clone();
            let range =
                c.primary.index.min(c.secondary.index)..c.primary.index.max(c.secondary.index);
            let pos = |n| {
                self.xml
                    .char_indices()
                    .nth(n)
                    .map_or(self.xml.len(), |v| v.0)
            };
            self.source = pos(range.start)..pos(range.end);
            state.set_undoer(undo);
            state.store(ctx, id);
            self.dirty = true;
            self.go = true;
            self.reparse = true;
            self.prev_xml = None;
            self.find.reset();
            self.report.clear();
        } else {
            self.message = "Нет доступных действий в истории кода".into();
        }
    }
    pub fn code_ui(&mut self, ui: &mut Ui, scale: f32) {
        let mut layout = |ui: &Ui, s: &str, w: f32| {
            let w = if self.prefs.wrap { w } else { f32::INFINITY };
            let id = Id::new(("source-cache", self.prefs.syntax, &self.prefs.code));
            let cached = ui
                .ctx()
                .data(|d| d.get_temp::<(f32, f32, bool, std::sync::Arc<Galley>)>(id));
            let dark = ui.visuals().dark_mode;
            if let Some((cw, cs, cd, g)) = cached {
                if cw == w && cs == scale && cd == dark && g.text() == s {
                    return g;
                }
            }
            let g = if self.prefs.syntax {
                highlight(ui, s, w, 15. * scale)
            } else {
                let family = code_family(ui);
                ui.fonts(|f| {
                    f.layout(
                        s.into(),
                        FontId::new(15. * scale, family),
                        ui.visuals().text_color(),
                        w,
                    )
                })
            };
            ui.ctx()
                .data_mut(|d| d.insert_temp(id, (w, scale, dark, g.clone())));
            g
        };
        self.folds.prepare(&self.xml);
        let folded = self.folds.active();
        let id = if folded {
            Id::new(("folded", self.version, self.folds.generation))
        } else {
            Id::new(("source", self.version))
        };
        let mut temp = if folded {
            self.folds.view.clone()
        } else {
            String::new()
        };
        let content = if folded { &mut temp } else { &mut self.xml };
        let out = Frame::new()
            .inner_margin(Margin {
                left: if self.prefs.lines { 76 } else { 20 },
                ..Default::default()
            })
            .show(ui, |ui| {
                TextEdit::multiline(content)
                    .id(id)
                    .code_editor()
                    .layouter(&mut layout)
                    .desired_width(f32::INFINITY)
                    .show(ui)
            })
            .inner;
        scroll(ui, &out, false);
        if out.response.has_focus() {
            let range = capture(ui, &out, content);
            if folded {
                if out.response.changed() {
                    self.folded_edit(temp, range);
                    return;
                }
                self.source = self.folds.to_real(range.start)..self.folds.to_real(range.end);
            } else {
                self.source = range;
            }
        }
        let p = &self.prefs;
        if p.lines || p.ends || p.spaces {
            let mut line = 1;
            let mut start = true;
            for row in &out.galley.rows {
                let rect = row.rect.translate(out.galley_pos.to_vec2());
                if rect.top() > ui.clip_rect().bottom() {
                    break;
                }
                if ui.is_rect_visible(rect.expand(2.)) {
                    let color = ui.visuals().weak_text_color();
                    if p.lines && start {
                        ui.painter().text(
                            rect.left_center() - vec2(24., 0.),
                            Align2::RIGHT_CENTER,
                            line.to_string(),
                            FontId::monospace(12.),
                            color,
                        );
                    }
                    if p.ends && row.ends_with_newline {
                        ui.painter().text(
                            rect.right_center(),
                            Align2::LEFT_CENTER,
                            "¶",
                            FontId::monospace(12.),
                            color,
                        );
                    }
                    if p.spaces {
                        for g in row.glyphs.iter().filter(|g| g.chr == ' ') {
                            ui.painter().circle_filled(
                                pos2(
                                    out.galley_pos.x + g.pos.x + g.advance_width * 0.5,
                                    rect.center().y,
                                ),
                                1.,
                                color,
                            );
                        }
                    }
                }
                start = row.ends_with_newline;
                if start {
                    line += 1;
                }
            }
        }
        if !folded && p.pair && self.xml.len() < 4_000_000 {
            if let Some((a, b)) = crate::commands::pair(&self.xml, self.source.start) {
                for at in [a, b] {
                    let start = self.xml[..at].chars().count();
                    let end = start
                        + self.xml[at..]
                            .chars()
                            .take_while(|c| !c.is_whitespace() && *c != '>')
                            .count();
                    let rect = |i| {
                        out.galley
                            .pos_from_cursor(&out.galley.from_ccursor(CCursor::new(i)))
                            .translate(out.galley_pos.to_vec2())
                    };
                    ui.painter().rect_filled(
                        rect(start).union(rect(end)),
                        0.,
                        Color32::from_rgba_unmultiplied(55, 160, 230, 60),
                    );
                }
            }
        }
        if !out.response.changed() {
            self.folds.gutter(ui, &out, &self.xml);
        }
        if !folded && out.response.changed() {
            self.dirty = true;
            self.reparse = true;
            self.prev_xml = None;
            self.find.reset();
            self.report.clear();
            self.message.clear();
        }
    }
}

#[test]
fn words_and_sentences() {
    let s = "Первая фраза! Вторая фраза. Третья.";
    let p = s.find("торая").unwrap();
    assert_eq!(&s[word(s, p)], "Вторая");
    assert_eq!(&s[sentence(s, p)], "Вторая фраза.");
    assert_eq!(diagnostic("2:3  Тест", "А\nДва"), Some(7));
}
#[test]
fn sync_text() {
    let xml = include_str!("../Макет.fb2").replace("Берег", "Луг &amp; берег");
    let blocks = parse(&xml).unwrap();
    for target in ["реки", "пуст", "08:20"] {
        let at = xml.rfind(target).unwrap();
        let mut src = at..at + target.len();
        let mut sel = Selection::default();
        map(&xml, &blocks, &mut sel, &mut src, false);
        let b = &blocks[sel.index];
        let r = if let Some((y, x)) = sel.cell {
            &b.table.as_ref().unwrap().rows[y].cells[x]
        } else {
            &b.rich
        };
        assert_eq!(&r.text[sel.range.clone()], target);
        map(&xml, &blocks, &mut sel, &mut src, true);
        assert_eq!(src, at..at + target.len());
    }
}
#[test]
fn code_render() {
    let ctx = Context::default();
    let mut ed = Editor {
        xml: include_str!("../Макет.fb2").into(),
        code: true,
        source: 4..8,
        go: true,
        ..Default::default()
    };
    for _ in 0..2 {
        let _ = ctx.run(RawInput::default(), |ctx| {
            ed.navigate(ctx);
            CentralPanel::default().show(ctx, |ui| ed.code_ui(ui, 1.));
        });
        assert_eq!(ed.source, 4..8);
    }
}
