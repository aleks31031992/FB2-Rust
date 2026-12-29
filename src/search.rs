use super::*;
use book::Selection;
use fancy_regex::{Regex, RegexBuilder};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Search {
    pub visible: bool,
    bring: bool,
    request: bool,
    query: String,
    replace: String,
    regex: bool,
    extended: bool,
    case: bool,
    whole: bool,
    multi: bool,
    status: String,
    history: [Vec<String>; 2],
    loaded: bool,
    tab: usize,
    no_wrap: bool,
    scope: Option<Vec<Selection>>,
    format: &'static str,
    results: Vec<(Selection, String)>,
    marked: bool,
    marks: Highlights,
    folder: String,
    recursive: bool,
    files: Vec<(PathBuf, usize, usize, String)>,
    masks: String,
    backward: bool,
    mode: bool,
}
fn history_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|d| PathBuf::from(d).join(".fb2-rust-history.json"))
}
fn push(list: &mut Vec<String>, s: &str) {
    if s.len() > 4096 {
        return;
    }
    list.retain(|v| v != s);
    list.insert(0, s.into());
    list.truncate(50);
}
fn escapes(s: &str, groups: bool) -> String {
    let mut it = s.chars().peekable();
    let mut result = String::new();
    while let Some(c) = it.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        match it.next() {
            Some('\\') => result.push('\\'),
            Some('n') => result.push('\n'),
            Some('r') => result.push('\r'),
            Some('t') => result.push('\t'),
            Some('0') if !groups => result.push('\0'),
            Some(d) if groups && d.is_ascii_digit() => {
                let mut n = d.to_string();
                while it.peek().is_some_and(|c| c.is_ascii_digit()) {
                    n.push(it.next().unwrap());
                }
                result.push('$');
                result.push('{');
                result.push_str(&n);
                result.push('}');
            }
            Some('x') => {
                let hex = it.clone().take(2).collect::<String>();
                if let Ok(v) = u8::from_str_radix(&hex, 16) {
                    it.next();
                    it.next();
                    result.push(v as char)
                } else {
                    result.push_str("\\x")
                }
            }
            Some(c) => {
                result.push('\\');
                result.push(c);
            }
            None => result.push('\\'),
        }
    }
    result
}
impl Search {
    pub fn show(&mut self, tab: usize) {
        self.visible = true;
        self.tab = tab;
        self.bring = true;
    }
    pub fn next(&mut self) {
        self.visible = true;
        self.request = true;
    }
    pub fn fresh(&mut self) -> Self {
        self.reset();
        self.status.clear();
        std::mem::take(self)
    }
    pub fn reset(&mut self) {
        self.scope = None;
        self.results.clear();
        self.marked = false;
        self.marks = Default::default();
    }
    fn load(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Some(h) = history_path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|v| serde_json::from_slice(&v).ok())
        {
            self.history = h;
        }
    }
    fn persist(&self) {
        if !cfg!(test) {
            if let Some(p) = history_path() {
                let _ = std::fs::write(p, serde_json::to_vec(&self.history).unwrap());
            }
        }
    }
    fn record(&mut self, cmd: &str) {
        self.load();
        push(&mut self.history[0], &self.query);
        if cmd.starts_with("Заменить") {
            push(&mut self.history[1], &self.replace);
        }
        self.persist();
    }
    fn pattern(&self) -> Result<Regex, String> {
        if self.query.is_empty() {
            return Err("Введите запрос".into());
        }
        let mut p = if self.regex {
            self.query.clone()
        } else if self.extended {
            regex::escape(&escapes(&self.query, false))
        } else {
            regex::escape(&self.query)
        };
        if self.whole {
            p = format!(r"\b(?:{p})\b");
        }
        let flags = if self.multi && self.regex {
            "(?ms)"
        } else {
            "(?m)"
        };
        RegexBuilder::new(&format!("{flags}{p}"))
            .case_insensitive(!self.case)
            .backtrack_limit(500000)
            .build()
            .map_err(|e| e.to_string())
    }
    fn replacement(&self) -> String {
        if self.extended || self.regex {
            escapes(&self.replace, self.regex)
        } else {
            self.replace.clone()
        }
    }
    fn file_ops(&mut self, cmd: &str) -> Result<String, String> {
        let dir = PathBuf::from(&self.folder);
        if self.folder.is_empty() || !dir.is_dir() {
            return Err("Выберите папку".into());
        }
        let re = self.pattern()?;
        let replace = self.replacement();
        let mask = self
            .masks
            .split(';')
            .map(|s| {
                regex::escape(s.trim())
                    .replace(r"\*", ".*")
                    .replace(r"\?", ".")
            })
            .collect::<Vec<_>>()
            .join("|");
        let mask = regex::Regex::new(&format!("(?i)^(?:{mask})$")).map_err(|e| e.to_string())?;
        let mut paths = vec![];
        collect(&dir, self.recursive, &mask, &mut paths)?;
        let dest = if cmd.starts_with("Заменить") {
            let Some(d) = rfd::FileDialog::new()
                .set_title("Отдельная папка для изменённых копий")
                .pick_folder()
            else {
                return Ok("Отменено".into());
            };
            if d == dir {
                return Err("Выберите другую папку".into());
            }
            Some(d)
        } else {
            None
        };
        let (mut total, mut written, mut skipped) = (0, 0, 0);
        self.files.clear();
        for path in paths {
            let Ok(s) = std::fs::read_to_string(&path) else {
                skipped += 1;
                continue;
            };
            let mut last = 0;
            let mut output = String::new();
            let mut found = false;
            for cap in re.captures_iter(&s) {
                let cap = cap.map_err(|e| e.to_string())?;
                let m = cap.get(0).unwrap();
                total += 1;
                found = true;
                if self.files.len() < 2000 {
                    self.files
                        .push((path.clone(), m.start(), m.end(), excerpt(&s, m.start())))
                }
                if dest.is_some() {
                    output.push_str(&s[last..m.start()]);
                    if self.regex {
                        cap.expand(&replace, &mut output)
                    } else {
                        output.push_str(&replace)
                    }
                    last = m.end();
                }
            }
            if let Some(folder) = &dest {
                if !found {
                    continue;
                }
                output.push_str(&s[last..]);
                if check::validate(&output).is_err() {
                    skipped += 1;
                    continue;
                }
                let out = folder.join(path.strip_prefix(&dir).unwrap());
                std::fs::create_dir_all(out.parent().unwrap()).map_err(|e| e.to_string())?;
                match std::fs::File::create_new(out) {
                    Ok(mut file) => {
                        file.write_all(output.as_bytes())
                            .map_err(|e| e.to_string())?;
                        written += 1
                    }
                    Err(_) => skipped += 1,
                }
            }
        }
        Ok(format!(
            "Найдено: {total} • копий: {written} • пропущено: {skipped} • показано: {}",
            self.files.len()
        ))
    }
}
fn collect(
    dir: &Path,
    deep: bool,
    mask: &regex::Regex,
    paths: &mut Vec<PathBuf>,
) -> Result<(), String> {
    for item in dir.read_dir().map_err(|e| e.to_string())? {
        let p = item.map_err(|e| e.to_string())?.path();
        if p.is_symlink() {
            continue;
        }
        if deep && p.is_dir() {
            collect(&p, deep, mask, paths)?
        } else if p.is_file()
            && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("fb2"))
            && mask.is_match(&p.file_name().unwrap().to_string_lossy())
        {
            paths.push(p);
        }
    }
    Ok(())
}
fn excerpt(s: &str, i: usize) -> String {
    let a = s.ceil_char_boundary(i.saturating_sub(40));
    let b = s.floor_char_boundary(i.saturating_add(100));
    s[a..b].replace(['\r', '\n'], " ")
}
fn history(ui: &mut Ui, v: &mut String, h: &[String], label: &str) -> Response {
    let mut r = ui.add(
        TextEdit::singleline(v)
            .hint_text(label)
            .desired_width((ui.available_width() - 34.).clamp(100., 390.)),
    );
    if r.hovered() && !h.is_empty() {
        let delta = ui.input_mut(|input| {
            if !input.modifiers.is_none() {
                return 0.;
            }
            // Используем только исходное событие, без повторов на кадрах инерции.
            input.smooth_scroll_delta.y = 0.;
            std::mem::take(&mut input.raw_scroll_delta.y)
        });
        if delta != 0. {
            let at = h.iter().position(|item| item == v);
            let next = match (at, delta > 0.) {
                (Some(i), true) => (i + 1) % h.len(),
                (Some(i), false) => (i + h.len() - 1) % h.len(),
                (None, true) => 0,
                (None, false) => h.len() - 1,
            };
            v.clone_from(&h[next]);
            r.mark_changed();
            ui.ctx().request_repaint();
        }
    }
    ui.push_id(label, |ui| {
        ui.menu_button("▾", |ui| {
            if h.is_empty() {
                ui.weak("История пуста");
            }
            ScrollArea::vertical().max_height(240.).show(ui, |ui| {
                for item in h {
                    if ui
                        .button(if item.is_empty() {
                            "(пусто)"
                        } else {
                            item.as_str()
                        })
                        .clicked()
                    {
                        v.clone_from(item);
                        ui.close_menu();
                    }
                }
            });
        })
    });
    r
}
const FORMATS: &[(&str, &str)] = &[
    ("", "Любое"),
    ("strong", "Полужирный"),
    ("emphasis", "Курсив"),
    ("strikethrough", "Зачёркнутый"),
    ("sup", "Верхний индекс"),
    ("sub", "Нижний индекс"),
    ("code", "Код"),
    ("a", "Ссылка"),
    ("plain", "Без оформления"),
];

fn formatted(r: &Rich, tag: &str) -> Vec<std::ops::Range<usize>> {
    let mut spans: Vec<_> = r
        .marks
        .iter()
        .filter(|m| {
            !m.span.is_empty()
                && (m.tag == tag
                    || tag == "plain"
                        && (STYLES.contains(&m.tag.as_str())
                            || matches!(m.tag.as_str(), "a" | "style")))
        })
        .map(|m| m.span.clone())
        .collect();
    spans.sort_unstable_by_key(|s| s.start);
    let mut merged: Vec<std::ops::Range<usize>> = Vec::new();
    for span in spans {
        if let Some(prev) = merged.last_mut().filter(|p| p.end >= span.start) {
            prev.end = prev.end.max(span.end);
        } else {
            merged.push(span);
        }
    }
    if tag != "plain" {
        return merged;
    }
    let mut plain = vec![];
    let mut start = 0;
    for s in merged {
        if start < s.start {
            plain.push(start..s.start);
        }
        start = s.end;
    }
    if start < r.text.len() {
        plain.push(start..r.text.len());
    }
    plain
}

// Replace a match without extending formatting or links from adjacent text.
fn replace_match(r: &mut Rich, range: std::ops::Range<usize>, value: &str) {
    if range.is_empty() {
        r.insert_text(value, r.text[..range.start].chars().count());
    } else {
        let shift = |pos: usize| pos - range.len() + value.len();
        r.marks.retain_mut(|m| {
            if m.span.end <= range.start {
                return true;
            }
            if m.span.start >= range.end {
                m.span = shift(m.span.start)..shift(m.span.end);
            } else if m.span.is_empty() {
                m.span = range.start..range.start;
            } else {
                m.span.start = m.span.start.min(range.start);
                m.span.end = shift(m.span.end.max(range.end));
                if m.span.is_empty() {
                    return false;
                }
            }
            true
        });
        r.text.replace_range(range, value);
        r.changed = true;
    }
    r.pending.clear();
}
fn key(s: &Selection) -> (usize, Option<(usize, usize)>, usize, usize) {
    (s.index, s.cell, s.range.start, s.range.end)
}
impl Editor {
    fn run_find(&mut self, cmd: &str) -> Result<String, String> {
        if matches!(cmd, "Файлы" | "Заменить в копиях") {
            self.find.pattern()?;
            self.find.record(cmd);
            return self.find.file_ops(cmd);
        }
        let tag = if self.code { "" } else { self.find.format };
        let only_style = !tag.is_empty() && self.find.query.is_empty();
        if only_style && cmd.starts_with("Заменить") {
            return Err("Для замены введите текст или регулярное выражение".into());
        }
        let re = if only_style {
            None
        } else {
            Some(self.find.pattern()?)
        };
        if !only_style {
            self.find.record(cmd);
        }
        let f = &self.find;
        let replacement = f.replacement();
        let mut hits = vec![];
        let mut scan = |s: &str, rich: Option<&Rich>, index, cell| -> Result<(), String> {
            let bounds = if let Some(scope) = &f.scope {
                let Ok(i) = scope.binary_search_by_key(&(index, cell), |v| (v.index, v.cell))
                else {
                    return Ok(());
                };
                scope[i].range.clone()
            } else {
                0..s.len()
            };
            let spans = match rich {
                Some(r) if !tag.is_empty() => formatted(r, tag),
                _ => vec![0..s.len()],
            };
            if spans.is_empty() {
                return Ok(());
            }
            let mut add =
                |range: std::ops::Range<usize>, mut value: String| -> Result<(), String> {
                    if hits.len() >= 100000 {
                        return Err("Больше 100 000 результатов. Уточните запрос.".into());
                    }
                    if matches!(cmd, "Найти все" | "Пометить все") {
                        value = excerpt(s, range.start);
                    }
                    hits.push((Selection { index, cell, range }, value));
                    Ok(())
                };
            let Some(re) = &re else {
                for span in spans {
                    let inside = span.start.max(bounds.start)..span.end.min(bounds.end);
                    if !inside.is_empty() {
                        add(inside, String::new())?;
                    }
                }
                return Ok(());
            };
            for cap in re.captures_iter(s) {
                let cap = cap.map_err(|e| e.to_string())?;
                let hit = cap.get(0).unwrap().range();
                if hit.start < bounds.start || hit.end > bounds.end {
                    continue;
                }
                if !tag.is_empty() {
                    let k = spans.partition_point(|v| v.end <= hit.start);
                    if !spans
                        .get(k)
                        .is_some_and(|v| v.start <= hit.start && hit.end <= v.end)
                    {
                        continue;
                    }
                }
                let mut value = String::new();
                if cmd.starts_with("Заменить") {
                    if f.regex {
                        cap.expand(&replacement, &mut value);
                    } else {
                        value.clone_from(&replacement);
                    }
                }
                add(hit, value)?;
            }
            Ok(())
        };
        if self.code {
            scan(&self.xml, None, 0, None)?
        } else {
            for (i, b) in self.blocks.iter().enumerate() {
                if let Some(t) = &b.table {
                    for (y, row) in t.rows.iter().enumerate() {
                        for (x, c) in row.cells.iter().enumerate() {
                            scan(&c.text, Some(c), i, Some((y, x)))?
                        }
                    }
                } else if !matches!(b.kind.as_str(), "Интервал" | "Рисунок") {
                    scan(&b.rich.text, Some(&b.rich), i, None)?
                }
            }
        }
        let count = hits.len();
        if matches!(cmd, "Найти все" | "Пометить все") {
            self.find.marked = cmd == "Пометить все";
            let mut marks = std::collections::HashMap::<Id, Vec<std::ops::Range<usize>>>::new();
            if self.find.marked {
                for (s, _) in &hits {
                    let id = if self.code {
                        Id::new(("source", self.version))
                    } else if let Some((y, x)) = s.cell {
                        Id::new(("cell", self.version, s.index, y, x))
                    } else {
                        Id::new(("p", self.version, s.index))
                    };
                    marks.entry(id).or_default().push(s.range.clone());
                }
            }
            self.find.marks = std::sync::Arc::new(marks);
            self.find.results = hits;
            return Ok(format!("Совпадений: {count}"));
        }
        if cmd == "Считать" {
            return Ok(format!("Совпадений: {count}"));
        }
        if count == 0 {
            return Ok("Совпадений нет".into());
        }
        let at = if self.code {
            (0, None, self.source.start, self.source.end)
        } else {
            key(&self.sel)
        };
        let mut j = if cmd == "Назад"
            || (cmd == "Заменить" && f.backward && !hits.iter().any(|(s, _)| key(s) == at))
        {
            hits.iter()
                .rposition(|(s, _)| key(s) < at)
                .or_else(|| (!f.no_wrap).then_some(count - 1))
                .ok_or("Начало документа")?
        } else {
            hits.iter()
                .position(|(s, _)| key(s) > at || key(s) == at && cmd == "Заменить")
                .or_else(|| (!f.no_wrap || cmd == "Заменить все").then_some(0))
                .ok_or("Конец документа")?
        };
        if cmd == "Заменить все" || cmd == "Заменить" && key(&hits[j].0) == at {
            if cmd == "Заменить все" {
                if count > 1
                    && rfd::MessageDialog::new()
                        .set_title("Замена")
                        .set_description(format!("Заменить {count} совпадений?"))
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        != rfd::MessageDialogResult::Yes
                {
                    return Ok("Отменено".into());
                }
            } else {
                hits = vec![hits.swap_remove(j)];
            }
            if !self.code {
                sync(&mut self.xml, &mut self.blocks);
                self.remember(Change::Document(self.xml.clone()));
            } else {
                self.prev_xml = Some(self.xml.clone());
            }
            let mut scope = self.find.scope.take();
            for (s, value) in hits.iter_mut().rev() {
                if let Some(parts) = &mut scope {
                    if let Ok(i) =
                        parts.binary_search_by_key(&(s.index, s.cell), |v| (v.index, v.cell))
                    {
                        parts[i].range.end = parts[i].range.end - s.range.len() + value.len();
                    }
                }
                if self.code {
                    self.xml.replace_range(s.range.clone(), value);
                    self.reparse = true;
                } else {
                    self.sel = s.clone();
                    if let Some(r) = self.selected() {
                        replace_match(r, s.range.clone(), value);
                    }
                    if let Some(t) = &mut self.blocks[s.index].table {
                        t.changed = true
                    }
                }
                s.range.end = s.range.start + value.len();
            }
            self.find.reset();
            self.find.scope = scope;
            self.dirty = true;
            self.version += 1;
            self.report.clear();
            j = 0;
        }
        let s = hits[j].0.clone();
        if !self.find.marked {
            let id = if self.code {
                Id::new(("source", self.version))
            } else if let Some((y, x)) = s.cell {
                Id::new(("cell", self.version, s.index, y, x))
            } else {
                Id::new(("p", self.version, s.index))
            };
            self.find.marks = std::sync::Arc::new(std::collections::HashMap::from([(
                id,
                vec![s.range.clone()],
            )]));
        }
        if self.code {
            self.source = s.range;
        } else {
            self.sel = s;
        }
        self.go = true;
        Ok(if cmd == "Заменить все" {
            format!("Заменено: {count}")
        } else {
            format!("{} из {count}", j + 1)
        })
    }
    fn search_selection(&mut self) {
        if let Some(s) = self.span_text() {
            self.find.query = s;
            self.find.reset();
            return;
        }
        let selection = if self.code {
            self.xml.get(self.source.clone())
        } else {
            let range = self.sel.range.clone();
            self.selected().and_then(|r| r.text.get(range))
        };
        if let Some(text) = selection.filter(|s| !s.is_empty()).map(str::to_owned) {
            self.find.query = text;
            self.find.reset();
        }
    }

    pub fn search_bar(&mut self, ctx: &Context) {
        let mut cmd = if std::mem::take(&mut self.find.request) {
            "Далее"
        } else {
            ""
        };
        let mut open_file = None;
        let shortcut = ctx.input_mut(|i| {
            if i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::F) {
                Some(2)
            } else if i.consume_key(Modifiers::CTRL, Key::H) {
                Some(1)
            } else if i.consume_key(Modifiers::CTRL, Key::F) {
                Some(0)
            } else if i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::M) {
                Some(3)
            } else {
                None
            }
        });
        if let Some(tab) = shortcut {
            self.find.visible = true;
            self.find.tab = tab;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F3)) {
            self.find.visible = true;
            cmd = "Назад";
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F3)) {
            self.find.visible = true;
            cmd = "Далее";
        }
        if self.find.mode != self.code {
            self.find.reset();
            self.find.mode = self.code;
        }
        if !self.find.visible {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.find.visible = false;
            return;
        }
        self.find.load();

        let selection = if self.code {
            Selection {
                range: self.source.clone(),
                ..Default::default()
            }
        } else {
            self.sel.clone()
        };
        let selected_parts = self.span_ranges();
        let mut jump = None;
        let mut shown = true;
        let mut focus = std::mem::take(&mut self.find.bring) || shortcut.is_some();
        if focus && self.find.tab <= 1 {
            self.search_selection();
        }
        let id = ViewportId::from_hash_of("fb2-search");
        ctx.show_viewport_immediate(
            id,
            ViewportBuilder::default()
                .with_title("Поиск и замена — FB2 Rust")
                .with_inner_size([705., 365.])
                .with_min_inner_size([465., 280.])
                .with_resizable(true),
            |ctx, class| {
                if class != ViewportClass::Embedded {
                    if ctx.input_mut(|i| {
                        i.viewport().close_requested()
                            || i.consume_key(Modifiers::NONE, Key::Escape)
                    }) {
                        shown = false;
                        ctx.request_repaint_of(ViewportId::ROOT);
                        return;
                    }
                    if focus {
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                    ctx.input_mut(|i| {
                        if i.consume_key(Modifiers::SHIFT, Key::F3) {
                            cmd = "Назад"
                        } else if i.consume_key(Modifiers::NONE, Key::F3) {
                            cmd = "Далее"
                        }
                        for (m, k, j) in [
                            (Modifiers::CTRL | Modifiers::SHIFT, Key::F, 2),
                            (Modifiers::CTRL, Key::F, 0),
                            (Modifiers::CTRL, Key::H, 1),
                            (Modifiers::CTRL | Modifiers::SHIFT, Key::M, 3),
                        ] {
                            if i.consume_key(m, k) {
                                self.find.tab = j;
                                if j == 1 {
                                    self.search_selection();
                                }
                                focus = true;
                            }
                        }
                    });
                }
                let mut contents = |ui: &mut Ui| {
                    ScrollArea::vertical()
                        .id_salt("search-scroll")
                        .show(ui, |ui| {
                            let f = &mut self.find;
                            ui.horizontal_wrapped(|ui| {
                                for (j, name) in ["Найти", "Заменить", "Найти в файлах", "Пометки"]
                                    .iter()
                                    .enumerate()
                                {
                                    ui.selectable_value(&mut f.tab, j, *name);
                                }
                                ui.separator();
                                if ui.small_button("Очистить историю").clicked() {
                                    f.history = Default::default();
                                    f.persist();
                                }
                            });
                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                    ui.set_width((ui.available_width()-156.).max(260.));
                    ui.horizontal(|ui|{
                    ui.add_sized([92.,26.],Label::new("Найти"));
                    let field = history(ui, &mut f.query, &f.history[0], "Найти");
                    if focus {
                        field.request_focus();
                    }
                    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        cmd = if f.tab == 2 {
                            "Файлы"
                        } else if f.backward {
                            "Назад"
                        } else {
                            "Далее"
                        };
                    }
                    });
                    if matches!(f.tab,1|2) {
                        ui.horizontal(|ui|{
                            ui.add_sized([92.,26.],Label::new("Заменить на"));
                            history(ui,&mut f.replace,&f.history[1],"Заменить на");
                        });
                    }
                    ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    if f.tab != 2 {
                        if f.tab == 3 && f.marked && ui.button("Копировать помеченное").clicked()
                        {
                            let values = f
                                .results
                                .iter()
                                .filter_map(|(s, _)| {
                                    let txt = if self.code {
                                        &self.xml
                                    } else {
                                        let block = self.blocks.get(s.index)?;
                                        if let Some((y, x)) = s.cell {
                                            &block.table.as_ref()?.rows.get(y)?.cells.get(x)?.text
                                        } else {
                                            &block.rich.text
                                        }
                                    };
                                    txt.get(s.range.clone())
                                })
                                .collect::<Vec<_>>()
                                .join("\n");
                            ctx.copy_text(values);
                        }
                        if f.tab == 3 {
                            if ui.button("Пометить все").clicked() {
                                cmd = "Пометить все";
                            }
                            if ui.button("Снять пометки").clicked() {
                                f.reset();
                            }
                        }
                    }
                });
                if f.tab == 2 {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Папка…").clicked() {
                            if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                f.folder = p.display().to_string();
                            }
                        }
                        ui.text_edit_singleline(&mut f.folder);
                        if f.masks.is_empty() && !ui.memory(|m| m.has_focus(Id::new("mask"))) {
                            f.masks = "*.fb2".into();
                        }
                        ui.add(
                            TextEdit::singleline(&mut f.masks)
                                .id(Id::new("mask"))
                                .desired_width(95.),
                        );
                        ui.checkbox(&mut f.recursive, "Подпапки");
                        if ui.button("Найти в FB2").clicked() {
                            cmd = "Файлы";
                        }
                        if ui.button("Заменить в копиях…").clicked() {
                            cmd = "Заменить в копиях";
                        }
                    });
                    ui.weak("Поиск по XML файлов FB2 в UTF-8. Оригиналы не перезаписываются.");
                }
                if !self.code && f.tab!=2{
                    ui.horizontal_wrapped(|ui|{
                        ui.label("Оформление");
                        let old=f.format;
                        ComboBox::from_id_salt("format-filter").selected_text(FORMATS.iter().find(|(t,_)|*t==f.format).unwrap().1).show_ui(ui,|ui|{
                            for &(tag,label) in FORMATS{ui.selectable_value(&mut f.format,tag,label);}
                        });
                        if old!=f.format{f.results.clear();f.marked=false;f.marks=Default::default();f.status.clear();}
                        if !f.format.is_empty(){ui.weak("Пустой запрос — все фрагменты");}
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    let mut mode = if f.regex {
                        2
                    } else if f.extended {
                        1
                    } else {
                        0
                    };
                    ui.radio_value(&mut mode, 0, "Обычный");
                    ui.radio_value(&mut mode, 1, "Расширенный")
                        .on_hover_text(r"\n  \t  \r  \xHH");
                    ui.radio_value(&mut mode, 2, "Регулярное выражение")
                        .on_hover_text(r"Группы замены: \1, \2 или $1, $2");
                    f.regex = mode == 2;
                    f.extended = mode == 1;
                    ui.checkbox(&mut f.case, "Регистр");
                    ui.checkbox(&mut f.whole, "Слово целиком");
                    if f.regex {
                        ui.checkbox(&mut f.multi, "Точка включает перенос");
                    }
                    if f.tab != 2 {
                        let mut wrap = !f.no_wrap;
                        ui.checkbox(&mut wrap, "По кругу");
                        f.no_wrap = !wrap;
                        ui.checkbox(&mut f.backward, "Вверх");
                        let mut scope = f.scope.is_some();
                        if ui
                            .add_enabled(
                                scope || selected_parts.is_some() || !selection.range.is_empty(),
                                Checkbox::new(&mut scope, "В выделении"),
                            )
                            .changed()
                        {
                            f.scope = scope.then(||selected_parts.as_ref().map(|parts|parts.iter().map(|(index,range)|Selection{index:*index,cell:None,range:range.clone()}).collect()).unwrap_or_else(||vec![selection.clone()]));
                        }
                    }
                    if self.code
                        && self.prev_xml.is_some()
                        && ui.button("Отменить замену XML").clicked()
                    {
                        self.xml = self.prev_xml.take().unwrap();
                        self.reparse = true;
                        self.dirty = true;
                        self.report.clear();
                        self.version += 1;
                        self.source = 0..0;
                        f.reset();
                    }
                });
                });
                                if f.tab != 2 {
                                    ui.vertical(|ui| {
                                        let next = if f.backward {
                                            "Назад"
                                        } else {
                                            "Далее"
                                        };
                                        let mut buttons = vec![("Найти далее", next)];
                                        if f.tab == 1 {
                                            buttons.extend([
                                                ("Заменить", "Заменить"),
                                                ("Заменить все", "Заменить все"),
                                            ]);
                                        } else {
                                            buttons.push(("Найти все", "Найти все"));
                                        }
                                        buttons.push(("Отмена", ""));
                                        if f.tab == 1 {
                                            buttons.push(("Найти все", "Найти все"));
                                        }
                                        buttons.extend([
                                            ("Найти назад", "Назад"),
                                            ("Считать", "Считать"),
                                        ]);
                                        for (label, action) in buttons {
                                            if ui
                                                .add_sized([140., 27.], Button::new(label))
                                                .clicked()
                                            {
                                                if action.is_empty() {
                                                    f.visible = false;
                                                } else {
                                                    cmd = action;
                                                }
                                            }
                                        }
                                    });
                                }
                            });
                            if !f.status.is_empty() {
                                ui.label(&f.status);
                            }
                            if f.tab == 2 && !f.files.is_empty() {
                                ScrollArea::vertical()
                                    .id_salt("file_hits")
                                    .max_height(105.)
                                    .show_rows(ui, 20., f.files.len(), |ui, range| {
                                        for j in range {
                                            let (p, a, b, s) = &f.files[j];
                                            if ui
                                                .selectable_label(
                                                    false,
                                                    format!(
                                                        "{}  •  {}",
                                                        p.file_name().unwrap().to_string_lossy(),
                                                        s
                                                    ),
                                                )
                                                .on_hover_text(p.display().to_string())
                                                .clicked()
                                            {
                                                open_file = Some((p.clone(), *a..*b));
                                            }
                                        }
                                    });
                            } else if f.tab != 2 && !f.results.is_empty() {
                                ScrollArea::vertical()
                                    .id_salt("hits")
                                    .max_height(100.)
                                    .show_rows(ui, 20., f.results.len(), |ui, range| {
                                        for j in range {
                                            let (s, label) = &f.results[j];
                                            if ui
                                                .add(
                                                    Button::new(format!("{}    {}", j + 1, label))
                                                        .truncate()
                                                        .frame(false),
                                                )
                                                .clicked()
                                            {
                                                jump = Some(s.clone());
                                            }
                                        }
                                    });
                                if ui.small_button("Скрыть результаты").clicked() {
                                    f.results.clear();
                                }
                            }
                        });
                };
                if class == ViewportClass::Embedded {
                    Window::new("Поиск и замена")
                        .default_width(620.)
                        .open(&mut shown)
                        .show(ctx, &mut contents);
                } else {
                    CentralPanel::default().show(ctx, &mut contents);
                }
            },
        );
        self.find.visible &= shown;
        if let Some(s) = jump {
            if self.code {
                self.source = s.range;
            } else {
                self.sel = s;
            }
            self.go = true;
        }
        if let Some((path, r)) = open_file {
            if let Err(e) = self.open_path(path) {
                self.message = e;
            } else if self.xml.get(r.clone()).is_some() {
                self.code = true;
                self.source = r;
                self.go = true;
            }
        }
        if !cmd.is_empty() {
            self.find.status = self.run_find(cmd).unwrap_or_else(|e| e);
            ctx.request_repaint_of(id);
            ctx.request_repaint();
        }
    }
}
#[test]
fn regex_replace() {
    let xml = include_str!("../Макет.fb2").to_owned();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    ed.find.regex = true;
    ed.find.query = r"(\d\d):(\d\d)".into();
    ed.find.replace = "$2-$1".into();
    ed.run_find("Далее").unwrap();
    ed.run_find("Заменить").unwrap();
    sync(&mut ed.xml, &mut ed.blocks);
    assert!(ed.xml.contains("<strong>20-08</strong>"));
    ed.rollback(false);
    assert!(ed.xml.contains("08:20"));
}

#[test]
fn notepad_groups() {
    let xml = include_str!("../Пример.fb2").replace("У реки</p>", "я -б</p>");
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    ed.find.regex = true;
    ed.find.query = r"(\w) (-)(\w)".into();
    ed.find.replace = r"\1 \2 \3".into();
    ed.run_find("Заменить все").unwrap();
    assert_eq!(ed.blocks[0].rich.text, "я - б");
    assert_eq!(ed.find.history[1][0], r"\1 \2 \3");
    assert_eq!(escapes(r"\\1", true), r"\1");
    ed.find.query = r"(?<=я )-(?= б)".into();
    assert_eq!(ed.run_find("Считать").unwrap(), "Совпадений: 1");
}

type Highlights = std::sync::Arc<std::collections::HashMap<Id, Vec<std::ops::Range<usize>>>>;
impl Search {
    pub fn publish(&self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::new("book-marks"), self.marks.clone()));
    }
}
pub fn paint(ui: &Ui, out: &text_edit::TextEditOutput) {
    if !ui.is_rect_visible(out.response.rect) {
        return;
    }
    let Some(marks) = ui
        .ctx()
        .data(|d| d.get_temp::<Highlights>(Id::new("book-marks")))
    else {
        return;
    };
    let Some(spans) = marks.get(&out.response.id) else {
        return;
    };
    let s = out.galley.text();
    let mut offset = 0;
    let painter = ui
        .painter()
        .with_clip_rect(ui.clip_rect().intersect(out.text_clip_rect));
    for row in &out.galley.rows {
        let rect = row.rect.translate(out.galley_pos.to_vec2());
        if rect.top() > ui.clip_rect().bottom() {
            break;
        }
        let Some(line) = s[offset..].get(
            ..s[offset..]
                .char_indices()
                .nth(row.char_count_excluding_newline())
                .map_or(s.len() - offset, |(i, _)| i),
        ) else {
            break;
        };
        let end = offset + line.len();
        if rect.bottom() >= ui.clip_rect().top() {
            let first = spans.partition_point(|r| r.end <= offset);
            let mut prev = offset;
            let mut col = 0;
            for r in spans[first..].iter().take_while(|r| r.start < end) {
                let a = r.start.max(prev);
                let b = r.end.min(end);
                if a >= b || !s.is_char_boundary(a) || !s.is_char_boundary(b) {
                    continue;
                }
                col += s[prev..a].chars().count();
                let x1 = row.x_offset(col) + out.galley_pos.x;
                col += s[a..b].chars().count();
                let x2 = row.x_offset(col) + out.galley_pos.x;
                painter.rect_filled(
                    Rect::from_min_max(pos2(x1, rect.top()), pos2(x2, rect.bottom())),
                    1.,
                    Color32::from_rgba_unmultiplied(255, 169, 0, 85),
                );
                prev = b;
            }
        }
        offset = (end + usize::from(row.ends_with_newline)).min(s.len());
        if !s.is_char_boundary(offset) {
            break;
        }
    }
}

#[test]
fn marks_render() {
    let xml = include_str!("../Макет.fb2").to_owned();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    ed.find.query = "реки".into();
    let ctx = Context::default();
    book::fonts(&ctx);
    for code in [false, true] {
        ed.code = code;
        ed.run_find("Пометить все").unwrap();
        assert!(!ed.find.marks.is_empty());
        let _ = ctx.run(RawInput::default(), |ctx| {
            ed.find.publish(ctx);
            CentralPanel::default().show(ctx, |ui| {
                if code {
                    ed.code_ui(ui, 1.);
                } else {
                    ed.body(ui, 1., None);
                }
            });
        });
    }
}

#[test]
fn wheel_history_is_local_to_hovered_field() {
    let ctx = Context::default();
    let mut query = String::new();
    let mut replacement = String::new();
    let mut fields = [Pos2::ZERO; 2];
    let entries = ["один".to_owned(), "два".to_owned()];
    for (field, dy, q, r) in [
        (0, 0., "", ""),
        (0, 1., "один", ""),
        (0, 1., "два", ""),
        (0, -1., "один", ""),
        (1, 1., "один", "один"),
    ] {
        let input = RawInput {
            events: vec![
                Event::PointerMoved(fields[field]),
                Event::MouseWheel {
                    unit: MouseWheelUnit::Line,
                    delta: vec2(0., dy),
                    modifiers: Modifiers::NONE,
                },
            ],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                fields[0] = history(ui, &mut query, &entries, "Найти").rect.center();
                fields[1] = history(ui, &mut replacement, &entries, "Заменить на")
                    .rect
                    .center();
            });
        });
        assert_eq!(query, q);
        assert_eq!(replacement, r);
    }
}

#[test]
fn replace_uses_current_selection() {
    let mut e = Editor::default();
    e.new_book();
    e.sel.range = 0.."Глава".len();
    e.search_selection();
    assert_eq!(e.find.query, "Глава");
    e.sel.range = 0..0;
    e.search_selection();
    assert_eq!(e.find.query, "Глава");
    e.code = true;
    e.source = 0..5;
    e.search_selection();
    assert_eq!(e.find.query, "<?xml");
    e.code = false;
    e.sel.index = 1;
    e.structural("Таблица").unwrap();
    e.sel.cell = Some((0, 0));
    e.sel.range = 0.."Столбец".len();
    e.search_selection();
    assert_eq!(e.find.query, "Столбец");
}

#[test]
fn distant_hit_and_book_keys() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e.xml.replace(
        "<p></p>",
        &format!(
            "{}<p>Искомое</p>{}",
            "<p>Начало</p>".repeat(90),
            "<p>Конец</p>".repeat(70)
        ),
    );
    e.blocks = parse(&e.xml).unwrap();
    let ctx = Context::default();
    book::fonts(&ctx);
    let mut offsets = vec![];
    for frame in 0..12 {
        if frame == 10 {
            e.xml = e
                .xml
                .replace("<p>Искомое</p>", "<table><tr><td>Искомое</td></tr></table>");
            e.blocks = parse(&e.xml).unwrap();
            e.version += 1;
            e.run_find("Далее").unwrap();
        }
        if frame == 2 {
            e.find.query = "Искомое".into();
            e.run_find("Далее").unwrap();
        }
        let (key, modifiers) = match frame {
            4 => (Some(Key::PageDown), Modifiers::NONE),
            5 => (Some(Key::PageUp), Modifiers::NONE),
            6 => (Some(Key::End), Modifiers::CTRL),
            8 => (Some(Key::Home), Modifiers::CTRL),
            _ => (None, Modifiers::NONE),
        };
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(850., 600.))),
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
        let mut y = 0.;
        let _ = ctx.run(raw, |ctx| {
            TopBottomPanel::top("bar").show(ctx, |ui| e.tools(ui));
            e.navigate(ctx);
            CentralPanel::default().show(ctx, |ui| {
                y = ScrollArea::vertical()
                    .animated(false)
                    .show(ui, |ui| {
                        e.page_fields(ui);
                        e.body(ui, 1., None)
                    })
                    .state
                    .offset
                    .y;
            });
        });
        offsets.push(y);
        if frame == 3 {
            assert_eq!(e.sel.index, 91);
            assert_eq!(e.sel.range, 0.."Искомое".len());
        }
        if frame == 7 {
            assert_eq!(e.sel.index, 161);
        }
    }
    assert_eq!(e.sel.cell, Some((0, 0)));
    assert!(offsets[11] > 1000., "{offsets:?}");
    assert!(
        offsets[3] > 1000.
            && offsets[4] > offsets[3]
            && offsets[5] < offsets[4]
            && offsets[7] > offsets[4]
            && offsets[9] < 150.,
        "{offsets:?}"
    );
}

#[test]
fn format_filter_and_regex_in_cells() {
    let mut e = Editor::default();
    e.new_book();
    e.commit(e.xml.replace("<p></p>",r#"<p>кот <strong>кот <emphasis>кот</emphasis></strong></p><table><tr><td><strong>кот</strong>кот</td></tr></table>"#)).unwrap();
    e.find.format = "strong";
    e.run_find("Найти все").unwrap();
    assert_eq!(e.find.results.len(), 2);
    assert_eq!(e.find.results[1].0.cell, Some((0, 0)));
    assert!(e.run_find("Заменить все").is_err());
    e.find.query = "кот".into();
    assert_eq!(e.run_find("Считать").unwrap(), "Совпадений: 3");
    e.find.format = "plain";
    assert_eq!(e.run_find("Считать").unwrap(), "Совпадений: 2");
    e.find.format = "strong";
    e.find.regex = true;
    e.find.query = r"(?<=кот)(к)(от)".into();
    e.find.format = "plain";
    e.find.replace = r"\2\1".into();
    let old = e.xml.clone();
    assert_eq!(e.run_find("Заменить все").unwrap(), "Заменено: 1");
    sync(&mut e.xml, &mut e.blocks);
    assert!(e.xml.contains("<td><strong>кот</strong>отк</td>"));
    check::validate(&e.xml).unwrap();
    e.rollback(false);
    assert_eq!(e.xml, old);
}

#[test]
fn scope_survives_replacement() {
    let mut e = Editor::default();
    e.new_book();
    e.commit(e.xml.replace("<p></p>", "<p>АА</p><p>АА</p><p>А</p>"))
        .unwrap();
    e.find.scope = Some(vec![
        Selection {
            index: 1,
            range: 2..4,
            ..Default::default()
        },
        Selection {
            index: 2,
            range: 0..2,
            ..Default::default()
        },
    ]);
    e.find.query = "А".into();
    e.find.replace = "Было".into();
    assert_eq!(e.run_find("Считать").unwrap(), "Совпадений: 2");
    e.run_find("Далее").unwrap();
    e.run_find("Заменить").unwrap();
    assert_eq!(e.blocks[1].rich.text, "АБыло");
    assert_eq!(e.run_find("Считать").unwrap(), "Совпадений: 1");
    e.find.query = "Было".into();
    assert_eq!(e.run_find("Считать").unwrap(), "Совпадений: 1");
}
