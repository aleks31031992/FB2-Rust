use super::*;
use std::ops::Range;
use std::sync::Arc;
type Point = (usize, usize);

#[derive(Clone)]
struct Line {
    i: usize,
    pos: Pos2,
    rect: Rect,
    galley: Arc<Galley>,
    cursor: Option<(usize, usize)>,
}
impl Line {
    fn hit(&self, p: Pos2) -> Point {
        let c = self.galley.cursor_from_pos(p - self.pos).ccursor.index;
        (
            self.i,
            self.galley
                .text()
                .char_indices()
                .nth(c)
                .map_or(self.galley.text().len(), |(i, _)| i),
        )
    }
}
#[derive(Default)]
pub struct Span {
    version: usize,
    drag: Option<Point>,
    ends: Option<(Point, Point)>,
    lines: Vec<Line>,
}
pub fn register(
    ui: &Ui,
    out: &text_edit::TextEditOutput,
    r: &Rich,
    i: usize,
    cell: Option<(usize, usize)>,
) {
    if i == usize::MAX {
        return;
    }
    if out.response.hovered() && ui.input(|k| k.modifiers.ctrl) {
        if let Some(p) = ui.input(|k| k.pointer.hover_pos()) {
            let c = out.galley.cursor_from_pos(p - out.galley_pos).ccursor.index;
            let at = r.byte_index_from_char_index(c);
            if let Some(link) = r.href(at..at) {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                if out.response.clicked() {
                    ui.data_mut(|d| d.insert_temp(Id::new("ctrl-link"), (i, cell, at, link)));
                }
            }
        }
    }
    if cell.is_some() {
        return;
    }
    let line = Line {
        i,
        pos: out.galley_pos,
        rect: out.response.rect,
        galley: out.galley.clone(),
        cursor: out
            .cursor_range
            .map(|c| (c.primary.ccursor.index, c.secondary.ccursor.index)),
    };
    ui.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Line>>(Id::new("selection-lines"))
            .push(line)
    });
}

impl Editor {
    pub fn span_bounds(&self) -> Option<(Point, Point)> {
        let (a, b) = self.span.ends?;
        (self.span.version == self.version && !self.code && !self.description && a != b)
            .then_some((a.min(b), a.max(b)))
    }
    pub fn span_ranges(&self) -> Option<Vec<(usize, Range<usize>)>> {
        let ((i, a), (j, b)) = self.span_bounds()?;
        Some(
            (i..=j)
                .map(|k| {
                    (
                        k,
                        (if k == i { a } else { 0 })..(if k == j {
                            b
                        } else {
                            self.blocks[k].rich.text.len()
                        }),
                    )
                })
                .collect(),
        )
    }
    pub fn span_text(&self) -> Option<String> {
        Some(
            self.span_ranges()?
                .into_iter()
                .map(|(i, r)| {
                    let block = &self.blocks[i];
                    if let Some(t) = &block.table {
                        return t
                            .rows
                            .iter()
                            .map(|row| {
                                row.cells
                                    .iter()
                                    .map(|c| c.text.as_str())
                                    .collect::<Vec<_>>()
                                    .join("\t")
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                    }
                    block.rich.text.get(r).unwrap_or_default().to_owned()
                })
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
    pub fn span_keys(&mut self, ui: &Ui) -> bool {
        if self.span.version != self.version || self.go {
            self.span = Span {
                version: self.version,
                ..Default::default()
            };
        }
        let i = self.sel.index;
        let id = Id::new(("p", self.version, i));
        if self.span.ends.is_some()
            && self.span.drag.is_none()
            && ui.memory(|m| m.focused().is_some_and(|x| x != id))
        {
            self.span.ends = None;
        }
        if self.span.ends.is_none() && ui.memory(|m| m.has_focus(id)) && self.can_paste_lines() {
            let paste = ui.input_mut(|input| {
                let k = input
                    .events
                    .iter()
                    .position(|v| matches!(v,Event::Paste(s) if s.contains(['\n','\r'])))?;
                if let Event::Paste(s) = input.events.remove(k) {
                    Some(s)
                } else {
                    None
                }
            });
            if let Some(value) = paste {
                self.message = self.replace_span(&value).err().unwrap_or_default();
                return true;
            }
        }
        if self.span.ends.is_some() {
            let mut replace = None;
            let mut copy = false;
            ui.input_mut(|input| {
                input.events.retain(|e| {
                    match e {
                        Event::Copy => copy = true,
                        Event::Cut => {
                            copy = true;
                            replace = Some(String::new());
                        }
                        Event::Text(s) | Event::Paste(s) => replace = Some(s.clone()),
                        Event::Key {
                            key: Key::Enter,
                            pressed: true,
                            modifiers,
                            ..
                        } if modifiers.is_none() => replace = Some("\n".into()),
                        Event::Key {
                            key: Key::Delete | Key::Backspace,
                            pressed: true,
                            ..
                        } => replace = Some(String::new()),
                        Event::Key {
                            key:
                                Key::ArrowLeft
                                | Key::ArrowRight
                                | Key::ArrowDown
                                | Key::ArrowUp
                                | Key::Escape
                                | Key::Home
                                | Key::End
                                | Key::Enter,
                            pressed: true,
                            modifiers,
                            ..
                        } if !modifiers.shift => {
                            self.span.ends = None;
                            return true;
                        }
                        _ => return true,
                    }
                    false
                })
            });
            if copy {
                if let Some(s) = self.span_text() {
                    ui.ctx().copy_text(s);
                }
            }
            if let Some(value) = replace {
                self.message = self.replace_span(&value).err().unwrap_or_default();
                return true;
            }
        }
        if self.sel.cell.is_some() || !ui.memory(|m| m.has_focus(id)) {
            return false;
        }
        let Some(line) = self.span.lines.iter().find(|l| l.i == i) else {
            return false;
        };
        let up = if ui.input_mut(|k| k.consume_key(Modifiers::SHIFT, Key::ArrowUp)) {
            true
        } else if ui.input_mut(|k| k.consume_key(Modifiers::SHIFT, Key::ArrowDown)) {
            false
        } else {
            return false;
        };
        let r = &self.blocks[i].rich;
        let (primary, secondary) = line.cursor.unwrap_or((
            r.text[..self.sel.range.end].chars().count(),
            r.text[..self.sel.range.start].chars().count(),
        ));
        let origin = self
            .span
            .ends
            .map_or((i, r.byte_index_from_char_index(secondary)), |v| v.0);
        let cursor = line.galley.from_ccursor(text::CCursor::new(primary));
        let mut j = i;
        let pos = if (up && cursor.rcursor.row > 0)
            || (!up && cursor.rcursor.row + 1 < line.galley.rows.len())
        {
            let c = if up {
                line.galley.cursor_up_one_row(&cursor)
            } else {
                line.galley.cursor_down_one_row(&cursor)
            };
            r.byte_index_from_char_index(c.ccursor.index)
        } else {
            let next =
                |j: &usize| self.blocks[*j].table.is_none() && self.blocks[*j].kind != "Рисунок";
            let adjacent = if up {
                (0..i).rev().find(next)
            } else {
                (i + 1..self.blocks.len()).find(next)
            };
            if let Some(k) = adjacent {
                j = k;
                let other = &self.blocks[j].rich;
                let (first, last) = ui
                    .data(|d| {
                        d.get_temp::<(usize, usize)>(Id::new(("p", self.version, j)).with("lines"))
                    })
                    .unwrap_or((usize::MAX, usize::MAX));
                let col = cursor.rcursor.column;
                let at = if up {
                    other.text.chars().count().saturating_sub(last) + col.min(last)
                } else {
                    col.min(first)
                };
                other.byte_index_from_char_index(at)
            } else if up {
                0
            } else {
                r.text.len()
            }
        };
        self.span.version = self.version;
        self.span.ends = (origin != (j, pos)).then_some((origin, (j, pos)));
        self.sel = book::Selection {
            index: j,
            range: pos..pos,
            cell: None,
        };
        nav::focus(
            ui.ctx(),
            Id::new(("p", self.version, j)),
            &self.blocks[j].rich.text,
            pos..pos,
        );
        true
    }
    pub fn finish_span(&mut self, ui: &Ui) {
        if self.span.version != self.version {
            self.span = Span {
                version: self.version,
                ..Default::default()
            };
        }
        let lines = ui
            .data_mut(|d| d.remove_temp::<Vec<Line>>(Id::new("selection-lines")))
            .unwrap_or_default();
        let (press, down, release, p) = ui.input(|k| {
            (
                k.pointer.primary_pressed(),
                k.pointer.primary_down(),
                k.pointer.primary_released(),
                k.pointer.interact_pos(),
            )
        });
        if press {
            self.span.drag = None;
            if let Some(p) = p.filter(|p| ui.clip_rect().contains(*p)) {
                self.span.ends = None;
                self.span.version = self.version;
                self.span.drag = lines.iter().find(|l| l.rect.contains(p)).map(|l| l.hit(p));
            }
        }
        if let (Some(a), Some(p)) = (self.span.drag, p) {
            if down || release {
                if let Some(l) = lines.iter().min_by(|x, y| {
                    let dist = |l: &Line| (p.y - p.y.clamp(l.rect.top(), l.rect.bottom())).abs();
                    dist(x).total_cmp(&dist(y))
                }) {
                    let b = l.hit(p);
                    self.span.ends = (b.0 != a.0).then_some((a, b));
                    if down && a.0 != b.0 {
                        let clip = ui.clip_rect();
                        ui.scroll_to_rect(Rect::from_center_size(clip.center(), Vec2::ZERO), None);
                        if p.y < clip.top() + 14. || p.y > clip.bottom() - 14. {
                            ui.scroll_with_delta(vec2(
                                0.,
                                if p.y < clip.center().y { 18. } else { -18. },
                            ));
                            ui.ctx().request_repaint();
                        }
                    }
                    if release && self.span.ends.is_some() {
                        self.sel = book::Selection {
                            index: b.0,
                            cell: None,
                            range: b.1..b.1,
                        };
                        nav::focus(
                            ui.ctx(),
                            Id::new(("p", self.version, b.0)),
                            &self.blocks[b.0].rich.text,
                            b.1..b.1,
                        );
                    }
                }
            }
        }
        if !down {
            self.span.drag = None;
        }
        if let Some(((start, a), (end, b))) = self.span_bounds() {
            for l in lines.iter().filter(|l| l.i >= start && l.i <= end) {
                let s = l.galley.text();
                let from = if l.i == start {
                    s[..s.floor_char_boundary(a)].chars().count()
                } else {
                    0
                };
                let to = if l.i == end {
                    s[..s.floor_char_boundary(b)].chars().count()
                } else {
                    usize::MAX
                };
                let mut n = 0;
                for row in &l.galley.rows {
                    let len = row.char_count_excluding_newline();
                    if n <= to && n + len >= from {
                        let mut rect = row.rect.translate(l.pos.to_vec2());
                        rect.min.x = l.pos.x + row.x_offset(from.saturating_sub(n).min(len));
                        rect.max.x = (l.pos.x + row.x_offset(to.saturating_sub(n).min(len)))
                            .max(rect.min.x + 2.);
                        ui.painter().rect_filled(
                            rect,
                            1.,
                            Color32::from_rgba_unmultiplied(52, 137, 231, 86),
                        );
                    }
                    n += len + usize::from(row.ends_with_newline);
                }
            }
        }
        self.span.lines = lines;
        if let Some((index, cell, at, url)) = ui.data_mut(|d| {
            d.remove_temp::<(usize, Option<(usize, usize)>, usize, String)>(Id::new("ctrl-link"))
        }) {
            self.sel = book::Selection {
                index,
                cell,
                range: at..at,
            };
            if url.starts_with('#') {
                self.message = self.command("Переход").err().unwrap_or_default();
            } else if url.starts_with("https://") || url.starts_with("http://") {
                ui.ctx().open_url(OpenUrl::new_tab(url));
            } else {
                self.message = "Неподдерживаемый тип ссылки".into();
            }
            ui.ctx().request_repaint();
        }
    }
}

impl Editor {
    pub fn can_paste_lines(&self) -> bool {
        !self.code
            && !self.description
            && self.sel.cell.is_none()
            && self.blocks.get(self.sel.index).is_some_and(|v| {
                matches!(
                    v.parent.as_str(),
                    "section" | "cite" | "epigraph" | "annotation" | "title" | "stanza"
                ) && (v.kind == "Интервал"
                    || v.rich.close == format!("</{}p>", v.rich.prefix)
                    || v.rich.close == format!("</{}v>", v.rich.prefix))
            })
    }
    pub fn replace_span(&mut self, value: &str) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let ((i, a), (j, b)) = self.span_bounds().unwrap_or((
            (self.sel.index, self.sel.range.start),
            (self.sel.index, self.sel.range.end),
        ));
        let blocks = self.blocks.get(i..=j).ok_or("Нет выделения")?;
        let first = &blocks[0];
        let last = blocks.last().unwrap();
        let stanza = first.parent == "stanza";
        let tag = if stanza { "v" } else { "p" };
        let separate = blocks.windows(2).any(|p| {
            p[0].range.end > p[1].range.start
                || !self.xml[p[0].range.end..p[1].range.start].trim().is_empty()
        });
        if !self.can_paste_lines()
            || blocks.iter().any(|v| {
                let line = match v.parent.as_str() {
                    "section" | "cite" | "epigraph" | "annotation" | "title" => "p",
                    "stanza" => "v",
                    _ => return true,
                };
                (v.kind != "Интервал" && v.rich.close != format!("</{}{line}>", v.rich.prefix))
                    || v.table.is_some()
                    || !v.images.is_empty()
                    || v.rich.marks.iter().any(|m| m.span.is_empty())
            })
            || blocks.windows(2).any(|p| p[0].range.end > p[1].range.start)
        {
            return Err("Выберите текстовые абзацы без рисунков и таблиц".into());
        }
        let doc = roxmltree::Document::parse(&self.xml).map_err(|e| e.to_string())?;
        if separate
            && !doc.descendants().any(|n| {
                n.has_tag_name("body")
                    && n.range().start < first.range.start
                    && n.range().end > last.range.end
            })
        {
            return Err("Выберите текст внутри одного body".into());
        }
        if doc.descendants().any(|n| {
            if n.range().start <= first.range.start
                || n.range().end > last.range.end
                || n.attribute("id").is_none()
            {
                return false;
            }
            if !separate {
                return true;
            }
            // Paragraph and container IDs survive when their boundaries are retained.
            let k = blocks.partition_point(|v| v.range.start < n.range().start);
            k > 0 && blocks[k - 1].range.end > n.range().start
        }) {
            return Err("В выделении есть вложенный или промежуточный ID".into());
        }
        let mut left = first.rich.clone();
        let mut right = last.rich.clone();
        if first.kind == "Интервал" {
            left.rename(tag);
        }
        if last.kind == "Интервал" {
            right.rename(tag);
        }
        let start = left
            .text
            .get(..a)
            .ok_or("Изменилось выделение")?
            .chars()
            .count();
        let end = right
            .text
            .get(..b)
            .ok_or("Изменилось выделение")?
            .chars()
            .count();
        left.delete_char_range(start..left.text.chars().count());
        right.delete_char_range(0..end);
        let mut xml = self.xml.clone();
        if separate {
            // Keep each container and its own trailing text in place.
            for v in blocks[1..].iter().rev() {
                let mut r = v.rich.clone();
                let count = if v.range == last.range {
                    end
                } else {
                    r.text.chars().count()
                };
                if count > 0 {
                    r.delete_char_range(0..count);
                    xml.replace_range(v.range.clone(), &r.xml());
                }
            }
            right = Rich {
                prefix: first.rich.prefix.clone(),
                open: format!("<{}{tag}>", first.rich.prefix),
                close: format!("</{}{tag}>", first.rich.prefix),
                ..Default::default()
            };
        } else {
            right.set("id", "");
        }
        let value = value.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines = value.split('\n');
        left.insert_text(lines.next().unwrap(), start);
        let mut result = String::new();
        let mut target = i;
        let serialize = |mut r: Rich| {
            if !stanza
                && r.text.is_empty()
                && r.marks.is_empty()
                && r.open == format!("<{}p>", r.prefix)
            {
                r.rename("empty-line");
            }
            r.xml()
        };
        let at = if let Some(tail) = lines.next_back() {
            result.push_str(&serialize(left));
            target += 1;
            for line in lines {
                let mut middle = Rich {
                    prefix: first.rich.prefix.clone(),
                    open: format!("<{}{tag}>", first.rich.prefix),
                    close: format!("</{}{tag}>", first.rich.prefix),
                    ..Default::default()
                };
                middle.text = line.to_owned();
                result.push_str(&serialize(middle));
                target += 1;
            }
            right.insert_text(tail, 0);
            result.push_str(&serialize(right));
            tail.len()
        } else {
            let at = left.text.len();
            left.append_inline(right);
            result = serialize(left);
            at
        };
        let stop = if separate {
            first.range.end
        } else {
            last.range.end
        };
        xml.replace_range(first.range.start..stop, &result);
        if xml == self.xml {
            return Ok(());
        }
        self.commit(xml)?;
        self.sel = book::Selection {
            index: target,
            cell: None,
            range: at..at,
        };
        self.go = true;
        Ok(())
    }
    pub fn format_span(&mut self, tag: &str) {
        let Some(ranges) = self.span_ranges() else {
            return;
        };
        sync(&mut self.xml, &mut self.blocks);
        let mut xml = self.xml.clone();
        for (i, range) in ranges.into_iter().rev() {
            if range.is_empty() {
                continue;
            }
            let b = &self.blocks[i];
            let mut r = b.rich.clone();
            r.format(range, tag);
            xml.replace_range(b.range.clone(), &r.xml());
        }
        let sel = self.sel.clone();
        if xml != self.xml {
            if let Err(e) = self.commit(xml) {
                self.message = e;
                return;
            }
            self.sel = sel;
            self.span.version = self.version;
        }
    }

    pub fn insert_heading_block(&mut self, tag: &str) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let mut ranges = self
            .span_ranges()
            .unwrap_or_else(|| vec![(self.sel.index, self.sel.range.clone())]);
        let d = roxmltree::Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let first = self.blocks.get(ranges[0].0).ok_or("Выберите абзац")?;
        let node = d
            .descendants()
            .find(|n| n.is_element() && n.range() == first.range)
            .ok_or("Не найден блок")?;
        let mut parent = node.parent_element().ok_or("Нет контейнера")?;
        if parent.has_tag_name("title") && tag != "title" {
            parent = parent.parent_element().ok_or("Нет контейнера")?;
        }
        let kind = parent.tag_name().name();
        let allowed = match tag {
            "title" => matches!(kind, "section" | "body" | "poem" | "stanza"),
            "epigraph" => matches!(kind, "section" | "body" | "poem"),
            "annotation" => kind == "section",
            _ => false,
        };
        if !allowed {
            return Err("Команда недоступна в этом блоке".into());
        }
        if tag != "epigraph" && parent.children().any(|n| n.has_tag_name(tag)) {
            return Err(if tag == "title" {
                "Заголовок уже есть"
            } else {
                "Аннотация секции уже есть"
            }
            .into());
        }
        let prefix = parent
            .lookup_prefix("http://www.gribuser.ru/xml/fictionbook/2.0")
            .map_or(String::new(), |p| format!("{p}:"));
        let position = parent
            .children()
            .filter(|n| n.is_element())
            .find(|n| {
                let name = n.tag_name().name();
                match tag {
                    "annotation" => !matches!(name, "title" | "epigraph" | "image"),
                    "epigraph" => {
                        !(matches!(name, "title" | "epigraph") || kind == "body" && name == "image")
                    }
                    _ => !(kind == "body" && name == "image"),
                }
            })
            .map(|n| n.range().start)
            .or_else(|| parent.last_child().map(|n| n.range().end))
            .ok_or("Нет места для вставки")?;
        if tag == "annotation" || (tag == "title" && kind == "body") {
            ranges.clear();
        }
        let index = self.blocks.partition_point(|b| b.range.start < position);
        let mut parts = String::new();
        let mut xml = self.xml.clone();
        let mut changes = Vec::new();
        let last_index = ranges.last().map(|r| r.0);
        let mut siblings = node.next_siblings().filter(|n| n.is_element());
        for (i, range) in ranges {
            let block = &self.blocks[i];
            if !parent.range().contains(&block.range.start) || block.sections != first.sections {
                return Err("Выделение выходит за границы блока".into());
            }
            if tag == "epigraph" && node.parent() == Some(parent) {
                let current = siblings
                    .next()
                    .filter(|n| n.range() == block.range)
                    .ok_or("Выберите соседние абзацы одной секции")?;
                if !matches!(current.tag_name().name(), "p" | "empty-line") {
                    return Err("Для эпиграфа выберите обычные абзацы".into());
                }
                let interior = block.range != first.range && Some(i) != last_index;
                if range.start == 0
                    && range.end == block.rich.text.len()
                    && (!range.is_empty() || interior)
                {
                    parts.push_str(&self.xml[block.range.clone()]);
                    changes.push((block.range.clone(), String::new()));
                    continue;
                }
                if !range.is_empty()
                    && current
                        .descendants()
                        .skip(1)
                        .any(|c| c.attribute("id").is_some() || c.is_comment() || c.is_pi())
                {
                    return Err("Выделите весь абзац, чтобы сохранить разметку".into());
                }
            }
            if range.is_empty() {
                continue;
            }
            if block.parent != kind
                || !matches!(block.kind.as_str(), "Текст" | "Стих")
                || !block.images.is_empty()
            {
                return Err("Выберите обычный текст одной секции".into());
            }
            let mut part = block.rich.clone();
            if !part.marks.iter().all(|m| !m.span.is_empty())
                || part.text.get(range.clone()).is_none()
            {
                return Err("Проверьте выделение и вложенные элементы".into());
            }
            if kind == "stanza" {
                part.rename("p");
            }
            let start = part.text[..range.start].chars().count();
            let end = part.text[..range.end].chars().count();
            part.delete_char_range(end..part.text.chars().count());
            part.delete_char_range(0..start);
            let mut rest = block.rich.clone();
            rest.delete_char_range(start..end);
            let replacement = if rest.text.is_empty() && rest.marks.is_empty() {
                String::new()
            } else {
                part.set("id", "");
                rest.xml()
            };
            parts.push_str(&part.xml());
            changes.push((block.range.clone(), replacement));
        }
        if parts.is_empty() {
            parts = format!("<{prefix}p></{prefix}p>");
        }
        let content = format!("<{prefix}{tag}>{parts}</{prefix}{tag}>");
        // Keep the last required paragraph or verse if all text moved into the heading.
        let has_body = parent.children().any(|n| {
            n.is_element()
                && !matches!(
                    n.tag_name().name(),
                    "title" | "epigraph" | "annotation" | "image"
                )
                && !changes.iter().any(|(r, s)| *r == n.range() && s.is_empty())
        });
        if !has_body {
            if let Some((_, replacement)) = changes.last_mut() {
                let name = if kind == "stanza" { "v" } else { "p" };
                *replacement = format!("<{prefix}{name}/>");
            }
        }
        for (range, replacement) in changes.into_iter().rev() {
            xml.replace_range(range, &replacement);
        }
        xml.insert_str(position, &content);
        self.commit(xml)?;
        self.sel.index = index;
        self.go = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Editor {
        let mut e = Editor::default();
        e.new_book();
        e.xml = e
            .xml
            .replace("<p></p>", "<p>АБВГ</p><p>ДЕЖЗ</p><p>ИКЛМ</p>");
        e.blocks = parse(&e.xml).unwrap();
        e.sel = book::Selection {
            index: 1,
            range: 2..2,
            cell: None,
        };
        e.go = true;
        e
    }
    fn frame(e: &mut Editor, ctx: &Context, events: Vec<Event>) {
        let modifiers = events
            .iter()
            .find_map(|e| {
                if let Event::PointerButton { modifiers, .. } = e {
                    Some(*modifiers)
                } else {
                    None
                }
            })
            .unwrap_or_default();
        let mut raw = RawInput {
            modifiers,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920., 610.))),
            events,
            ..Default::default()
        };
        eframe::App::raw_input_hook(e, ctx, &mut raw);
        let _ = ctx.run(raw, |ctx| {
            e.restore_arrows(ctx);
            TopBottomPanel::top("bar").show(ctx, |ui| e.tools(ui));
            e.navigate(ctx);
            CentralPanel::default().show(ctx, |ui| e.body(ui, 1., None));
        });
    }
    #[test]
    fn shift_enter_across_paragraphs() {
        let mut e = sample();
        let original = e.xml.clone();
        let ctx = Context::default();
        book::fonts(&ctx);
        frame(&mut e, &ctx, vec![]);
        for key in [Key::ArrowDown, Key::Enter] {
            frame(
                &mut e,
                &ctx,
                vec![Event::Key {
                    key,
                    modifiers: Modifiers::SHIFT,
                    pressed: true,
                    repeat: false,
                    physical_key: None,
                }],
            );
        }
        assert!(e.xml.contains("<p>А</p></section>"));
        assert!(e
            .xml
            .contains("<section><title><p>БВГ</p><p>Д</p></title><p>ЕЖЗ</p>"));
        check::validate(&e.xml).unwrap();
        e.rollback(false);
        assert_eq!(e.xml, original);
    }
    #[test]
    fn paste_lines_and_replace_cite() {
        let mut e = sample();
        let old = e.xml.clone();
        let ctx = Context::default();
        book::fonts(&ctx);
        frame(&mut e, &ctx, vec![]);
        frame(&mut e, &ctx, vec![Event::Paste("я\r\n\r\nты".into())]);
        assert!(e.xml.contains("<p>Ая</p><empty-line/><p>тыБВГ</p>"));
        assert_eq!((e.sel.index, e.sel.range.start), (3, 4));
        check::validate(&e.xml).unwrap();
        e.rollback(false);
        assert_eq!(e.xml, old);
        e.commit(old.replace(
            "<p>АБВГ</p><p>ДЕЖЗ</p>",
            "<cite><p id='left'><strong>АБВГ</strong></p><p><emphasis>ДЕЖЗ</emphasis></p></cite>",
        ))
        .unwrap();
        e.sel.index = 2;
        e.span = Span {
            version: e.version,
            ends: Some(((1, 2), (2, 6))),
            ..Default::default()
        };
        e.replace_span("\n").unwrap();
        assert!(e
            .xml
            .contains("<p id='left'><strong>А</strong></p><p><emphasis>З</emphasis></p>"));
        check::validate(&e.xml).unwrap();
    }
    #[test]
    fn replace_across_citation() {
        let mut e = sample();
        let old = e.xml.replace(
            "<p>ДЕЖЗ</p>",
            "<cite id='q'><p id='p'><emphasis>ДЕЖЗ</emphasis></p></cite>",
        );
        e.commit(old.clone()).unwrap();
        e.sel.index = 1;
        e.span = Span {
            version: e.version,
            ends: Some(((2, 6), (1, 2))),
            ..Default::default()
        };
        e.replace_span("X\nY").unwrap();
        assert!(e
            .xml
            .contains("<p>АX</p><p>Y</p><cite id='q'><p id='p'><emphasis>З</emphasis></p></cite>"));
        check::validate(&e.xml).unwrap();
        e.rollback(false);
        assert_eq!(e.xml, old);
        e.sel.index = 1;
        e.span = Span {
            version: e.version,
            ends: Some(((1, 2), (3, 2))),
            ..Default::default()
        };
        e.replace_span("").unwrap();
        assert!(e
            .xml
            .contains("<p>А</p><cite id='q'><p id='p'></p></cite><p>КЛМ</p>"));
        check::validate(&e.xml).unwrap();
    }
    #[test]
    fn selected_verse_and_citation() {
        let mut e = sample();
        let old = e.xml.replace(
            "<p>АБВГ</p><p>ДЕЖЗ</p>",
            r##"<p id="a"><strong>АБВГ</strong></p><empty-line/><p><a l:href="#a">ДЕЖЗ</a></p>"##,
        );
        for cmd in ["Стихи", "Цитата", "Эпиграф"] {
            e.commit(old.clone()).unwrap();
            e.sel.index = 1;
            e.span = Span {
                version: e.version,
                ends: Some(((3, 8), (1, 0))),
                ..Default::default()
            };
            e.command(cmd).unwrap();
            if cmd == "Стихи" {
                assert!(e.xml.contains(r##"<poem><stanza><v id="a"><strong>АБВГ</strong></v></stanza><stanza><v><a l:href="#a">ДЕЖЗ</a></v></stanza></poem>"##));
            } else {
                let tag = if cmd == "Цитата" {
                    "cite"
                } else {
                    "epigraph"
                };
                assert!(e.xml.contains(&format!("<{tag}><p id=\"a\">")));
                assert!(e.xml.contains("</p><empty-line/><p>"));
            }
            check::validate(&e.xml).unwrap();
            e.rollback(false);
            assert_eq!(e.xml, old);
        }
    }
    #[test]
    fn partial_poem() {
        let mut e = sample();
        e.span = Span {
            version: e.version,
            ends: Some(((1, 2), (2, 6))),
            ..Default::default()
        };
        e.command("Стихи").unwrap();
        assert!(e
            .xml
            .contains("<p>А</p><poem><stanza><v>БВГ</v><v>ДЕЖ</v></stanza></poem><p>З</p>"));
        check::validate(&e.xml).unwrap();
    }
    #[test]
    fn shift_and_drag() {
        let mut e = sample();
        let ctx = Context::default();
        book::fonts(&ctx);
        frame(&mut e, &ctx, vec![]);
        let key = |key| {
            vec![Event::Key {
                key,
                modifiers: Modifiers::SHIFT,
                physical_key: None,
                pressed: true,
                repeat: false,
            }]
        };
        frame(&mut e, &ctx, key(Key::ArrowDown));
        assert_eq!(e.span_text().as_deref(), Some("БВГ\nД"));
        frame(&mut e, &ctx, key(Key::ArrowDown));
        assert_eq!(e.span_text().as_deref(), Some("БВГ\nДЕЖЗ\nИ"));
        frame(&mut e, &ctx, key(Key::ArrowUp));
        assert_eq!(e.span_text().as_deref(), Some("БВГ\nД"));
        let point = |l: &Line, n| l.pos + vec2(l.galley.rows[0].x_offset(n), 8.);
        let a = point(&e.span.lines[1], 1);
        let b = point(&e.span.lines[3], 2);
        let mouse = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(&mut e, &ctx, vec![Event::PointerMoved(a), mouse(a, true)]);
        frame(&mut e, &ctx, vec![Event::PointerMoved(b)]);
        frame(&mut e, &ctx, vec![mouse(b, false)]);
        assert_eq!(e.span_text().as_deref(), Some("БВГ\nДЕЖЗ\nИК"));
        let old = e.xml.clone();
        e.replace_span(" ").unwrap();
        assert_eq!(e.blocks[1].rich.text, "А ЛМ");
        e.rollback(false);
        assert_eq!(e.xml, old);
    }
    #[test]
    fn ctrl_click_and_ctrl_t() {
        let mut e = sample();
        e.xml = e
            .xml
            .replace("<title><p>Глава 1</p></title>", "<p>Введение</p>")
            .replace("<p>АБВГ</p>", r##"<p><a l:href="#note">АБВГ</a></p>"##)
            .replace("<p>ИКЛМ</p>", "<p id='note'>ИКЛМ</p>");
        e.blocks = parse(&e.xml).unwrap();
        let ctx = Context::default();
        book::fonts(&ctx);
        frame(&mut e, &ctx, vec![]);
        let line = &e.span.lines[1];
        let pos = line.pos + vec2(line.galley.rows[0].x_offset(1), 8.);
        for pressed in [true, false] {
            frame(
                &mut e,
                &ctx,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::CTRL,
                    },
                ],
            );
        }
        assert_eq!(e.sel.index, 3);
        assert!(e.go);
        e.sel.range = 0.."ИК".len();
        let input = RawInput {
            events: vec![Event::Key {
                key: Key::T,
                modifiers: Modifiers::CTRL,
                physical_key: None,
                pressed: true,
                repeat: false,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            e.top(ctx, 1, &mut 1, &mut false, &mut false, &mut false);
        });
        assert!(e.xml.contains("ИК</p></title>"));
        assert_eq!(e.xml.matches("id='note'").count(), 1);
    }
    #[test]
    fn create_title() {
        let mut e = sample();
        e.sel.range = 2..6;
        let before = e.xml.clone();
        assert!(e.command("Добавить заголовок").is_err());
        assert_eq!(e.xml, before);
        assert!(e.undo.is_empty());
        let mut e = sample();
        e.xml = e.xml.replace("<title><p>Глава 1</p></title>", "");
        e.blocks = parse(&e.xml).unwrap();
        e.sel.index = 0;
        e.sel.range = 0..8;
        e.command("Добавить заголовок").unwrap();
        assert!(e
            .xml
            .contains("<section><title><p>АБВГ</p></title><p>ДЕЖЗ</p>"));
    }
}
