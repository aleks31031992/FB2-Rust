use super::*;
pub struct Panel {
    items: Vec<(usize, String, bool)>,
    pos: usize,
    pub to: char,
    pub(super) clear: bool,
    version: usize,
    changed: usize,
    removed: usize,
    skipped: usize,
    preview: String,
}
fn marker(t: &str) -> Option<std::ops::Range<usize>> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let m=RE.get_or_init(||regex::Regex::new(r"^\s*(?:([•●○▪■□◦‣►◆◇✓])\s*|([-–—]|\d+(?:\.\d+)*[.)]|\(\d+\)|[IVXLCDM]+[.)]|\([IVXLCDM]+\)|[A-Za-zА-Яа-яЁё][.)]|\([A-Za-zА-Яа-яЁё]\))\s+)\S").unwrap()).captures(t)?;
    Some(m.get(1).or_else(|| m.get(2))?.range())
}
impl Editor {
    pub fn start_markers(&mut self) {
        sync(&mut self.xml, &mut self.blocks);
        let items: Vec<_> = self
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                b.kind == "Текст"
                    && matches!(b.parent.as_str(), "section" | "body")
                    && b.rich.id_value().is_none()
            })
            .filter_map(|(j, b)| Some((j, b.rich.text[marker(&b.rich.text)?].to_string(), false)))
            .collect();
        if items.is_empty() {
            self.message = "Списки не найдены".into();
            return;
        }
        let mut p = Panel {
            items,
            pos: 0,
            to: '•',
            clear: true,
            version: self.version,
            changed: 0,
            removed: 0,
            skipped: 0,
            preview: String::new(),
        };
        p.jump(self);
        self.markers = Some(p)
    }
    pub fn marker_ui(&mut self, ctx: &Context) {
        let Some(mut p) = self.markers.take() else {
            return;
        };
        if self.version != p.version || self.code || self.description {
            self.message = "Структура изменилась. Откройте маркеры заново.".into();
            return;
        }
        let mut open = true;
        let mut action = None;
        Window::new("Редактор списков • FB2 Rust")
            .open(&mut open)
            .default_width(345.)
            .default_pos(pos2(710., 125.))
            .show(ctx, |ui| {
                ui.label(format!(
                    "{} из {}  •  {}",
                    p.pos + 1,
                    p.items.len(),
                    p.items[p.pos].1
                ));
                ui.label(&p.preview);
                ui.label(format!("Новый маркер: {}", p.to));
                ui.horizontal_wrapped(|ui| {
                    for c in "•●○▪■□–—►◆◇-‣◦✓".chars() {
                        ui.selectable_value(&mut p.to, c, RichText::new(c.to_string()).size(19.));
                    }
                });
                ui.checkbox(&mut p.clear, "Убирать пустые строки перед пунктами");
                ui.horizontal_wrapped(|ui| {
                    for (k, label) in [
                        "Назад",
                        "Вперёд",
                        "Заменить текущий",
                        "Заменить все такие",
                        "Только удалить пустые строки",
                        "Удалить пустые строки перед всеми пунктами",
                        "Пропустить",
                        "Пропустить все такие",
                    ]
                    .iter()
                    .enumerate()
                    {
                        if ui.button(*label).clicked() {
                            action = Some(k);
                        }
                    }
                });
                ui.label(format!(
                    "Заменено {} • удалено строк {} • пропущено {}",
                    p.changed, p.removed, p.skipped
                ));
            });
        if let Some(k) = action {
            if matches!(k, 3 | 5)
                && rfd::MessageDialog::new()
                    .set_title("Маркеры")
                    .set_description("Применить групповую операцию по всей книге?")
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show()
                    != rfd::MessageDialogResult::Yes
            {
                self.markers = Some(p);
                return;
            }
            if let Err(e) = p.act(self, k) {
                self.message = e;
                return;
            }
            p.jump(self);
        }
        if open {
            self.markers = Some(p)
        } else {
            self.message = format!(
                "Заменено {} • удалено строк {} • пропущено {}",
                p.changed, p.removed, p.skipped
            )
        }
    }
}
impl Panel {
    fn jump(&mut self, e: &mut Editor) {
        let j = self.items[self.pos].0;
        if let Some(b) = e.blocks.get(j) {
            self.preview = b.rich.text.chars().take(180).collect();
            e.sel = book::Selection {
                index: j,
                range: marker(&b.rich.text).unwrap_or_default(),
                cell: None,
            };
            e.go = true;
        }
    }
    pub fn act(&mut self, e: &mut Editor, k: usize) -> Result<(), String> {
        if k < 2 {
            self.pos = if k == 0 {
                self.pos.saturating_sub(1)
            } else {
                (self.pos + 1).min(self.items.len() - 1)
            };
            return Ok(());
        }
        sync(&mut e.xml, &mut e.blocks);
        let mut xml = e.xml.clone();
        let key = self.items[self.pos].1.clone();
        let mut deleted = Vec::new();
        let doc = roxmltree::Document::parse(&e.xml).map_err(|e| e.to_string())?;
        let nodes: std::collections::HashMap<_, _> = doc
            .descendants()
            .filter(|n| n.is_element())
            .map(|n| (n.range().start, n))
            .collect();
        for (i, (j, original, done)) in self.items.iter_mut().enumerate().rev() {
            if k != 5
                && if k == 3 || k == 7 {
                    *done || *original != key
                } else {
                    i != self.pos
                }
            {
                continue;
            }
            if k >= 6 {
                if !*done {
                    *done = true;
                    self.skipped += 1
                }
                continue;
            }
            let b = e.blocks.get(*j).ok_or("Список изменился")?;
            let Some(m) = marker(&b.rich.text) else {
                continue;
            };
            if k != 5 {
                *done = true
            }
            if k == 2 || k == 3 {
                let mut r = b.rich.clone();
                if r.text[m.clone()] != self.to.to_string() {
                    let a = r.text[..m.start].chars().count();
                    let z = r.text[..m.end].chars().count();
                    if r.marks.iter().any(|mark| {
                        (m.start < mark.span.start && mark.span.start < m.end)
                            || (m.start < mark.span.end && mark.span.end < m.end)
                    }) {
                        self.skipped += 1;
                        continue;
                    }
                    let separator = if r.text[m.end..].starts_with(char::is_whitespace) {
                        ""
                    } else {
                        " "
                    };
                    let count = r.insert_text(&format!("{}{separator}", self.to), a);
                    r.delete_char_range(a + count..z + count);
                    xml.replace_range(b.range.clone(), &r.xml());
                    self.changed += 1;
                }
            }
            if k >= 4 || self.clear {
                let mut node = nodes.get(&b.range.start).copied().ok_or("Нет абзаца")?;
                for n in (0..*j).rev() {
                    let prev = &e.blocks[n];
                    if !node
                        .prev_siblings()
                        .skip(1)
                        .find(|a| !a.is_text() || !a.text().unwrap_or("").trim().is_empty())
                        .is_some_and(|a| a.range() == prev.range)
                    {
                        break;
                    }
                    if !(prev.kind == "Интервал"
                        || prev.kind == "Текст"
                            && prev.rich.marks.is_empty()
                            && prev
                                .rich
                                .text
                                .trim_matches(|c: char| {
                                    c.is_whitespace() || matches!(c, '\u{200b}' | '\u{feff}')
                                })
                                .is_empty())
                        || prev.rich.id_value().is_some()
                    {
                        break;
                    }
                    node = *nodes.get(&prev.range.start).ok_or("Нет строки")?;
                    xml.replace_range(prev.range.clone(), "");
                    deleted.push(n);
                    self.removed += 1;
                }
            }
        }
        if e.xml != xml {
            e.commit(xml)?;
            self.version = e.version;
            deleted.reverse();
            for item in &mut self.items {
                item.0 -= deleted.partition_point(|&n| n < item.0);
            }
        }
        if k != 5 {
            if let Some(next) = (1..=self.items.len())
                .map(|n| (self.pos + n) % self.items.len())
                .find(|&n| !self.items[n].2)
            {
                self.pos = next
            } else {
                e.message = "Обработка завершена".into();
            }
        }
        Ok(())
    }
}

#[test]
fn replace_attached_marker() {
    let mut e = Editor::default();
    e.new_book();
    e.blocks[1].rich.insert_text("•Первый", 0);
    e.start_markers();
    let mut panel = e.markers.take().unwrap();
    panel.to = '–';
    panel.act(&mut e, 2).unwrap();
    assert!(e.xml.contains("– Первый"));
}
