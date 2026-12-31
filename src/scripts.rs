use super::*;
use boa_engine::{Context as JsContext, Source};
use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub fn directory() -> PathBuf {
    let dir = std::env::current_exe()
        .unwrap_or_default()
        .with_file_name("Scripts");
    if cfg!(debug_assertions) && !dir.exists() {
        PathBuf::from("Scripts")
    } else {
        dir
    }
}

fn project(xml: &str, n: roxmltree::Node) -> Value {
    let raw = &xml[n.range()];
    if !n.is_element() {
        return json!(["#text", "", {}, raw, "", n.text().unwrap_or("")]);
    }
    let name = n.tag_name().name();
    let (tag, class) = match name {
        "p" => ("P", ""),
        "td" | "th" => ("P", name),
        "subtitle" | "text-author" | "v" | "empty-line" => ("P", name),
        "emphasis" => ("EM", ""),
        "strong" => ("STRONG", ""),
        "style" => ("SPAN", n.attribute("name").unwrap_or("style")),
        "code" => ("SPAN", "code"),
        "a" => ("A", ""),
        "image" if n.parent_element().is_some_and(|p| p.has_tag_name("p")) => ("SPAN", "image"),
        "strikethrough" => ("STRIKE", ""),
        "sup" => ("SUP", ""),
        "sub" => ("SUB", ""),
        _ => ("DIV", name),
    };
    let mut attrs = json!({});
    for a in n.attributes() {
        attrs[if a.name() == "name" && name == "body" {
            "fbname"
        } else {
            a.name()
        }] = json!(a.value());
    }
    let (open, close) = if let Some(c) = n.first_child() {
        (
            &xml[n.range().start..c.range().start],
            &xml[n.last_child().unwrap().range().end..n.range().end],
        )
    } else {
        (raw, "")
    };
    let children = n.children().map(|c| project(xml, c)).collect::<Vec<_>>();
    json!([tag, class, attrs, open, close, children])
}
pub fn execute(xml: &str, script: &str) -> Result<(String, String), String> {
    let d = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let bodies: Vec<_> = d
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("body"))
        .collect();
    let mut data = vec![];
    let first = bodies.first().ok_or("Нет текста")?.range().start;
    let mut end = first;
    for b in bodies {
        if b.range().start > end {
            data.push(json!(["#text", "", {}, &xml[end..b.range().start], "", ""]));
        }
        data.push(project(xml, b));
        end = b.range().end;
    }
    let mut js = JsContext::default();
    js.runtime_limits_mut().set_loop_iteration_limit(2_000_000);
    js.runtime_limits_mut().set_recursion_limit(256);
    let code = format!(
        "const input={};\n{}",
        serde_json::to_string(&data).unwrap(),
        include_str!("fbe.js")
    );
    // IE exposes inflateBlock as a writable indexed property. Boa uses a setter.
    let script =
        regex::Regex::new(r"window\.external\.inflateBlock\(\s*([\w$]+)\s*\)\s*=\s*true\s*;")
            .unwrap()
            .replace_all(script, "window.external.inflateBlock($1);");
    for part in [&code[..], script.as_ref(), "Run();"] {
        js.eval(Source::from_bytes(part))
            .map_err(|e| e.to_string())?;
    }
    let v = js
        .eval(Source::from_bytes(
            "JSON.stringify([root.xml(),messages.join('\\n')])",
        ))
        .map_err(|e| e.to_string())?;
    let (body, msg): (String, String) = serde_json::from_str(
        &v.as_string()
            .ok_or("Нет результата")?
            .to_std_string_escaped(),
    )
    .map_err(|e| e.to_string())?;
    let mut result = xml.to_owned();
    result.replace_range(first..end, &body);
    parse(&result)?;
    Ok((result, msg))
}
pub fn worker() {
    let result = serde_json::from_reader::<_, (String, String)>(std::io::stdin().lock())
        .map_err(|e| e.to_string())
        .and_then(|(x, s)| execute(&x, &s));
    let _ = serde_json::to_writer(std::io::stdout().lock(), &result);
}
fn child(xml: String, path: PathBuf) -> Result<(String, String), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let code = String::from_utf8(bytes).unwrap_or_else(|e| {
        encoding_rs::WINDOWS_1251
            .decode(e.as_bytes())
            .0
            .into_owned()
    });
    let mut cmd = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut p = cmd
        .arg("--fbe-worker")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let pipe = p.stdin.take().unwrap();
    let stdout = p.stdout.take().unwrap();
    let writer = std::thread::spawn(move || serde_json::to_writer(pipe, &(xml, code)));
    let reader = std::thread::spawn(move || {
        serde_json::from_reader::<_, Result<(String, String), String>>(
            stdout.take(128 * 1024 * 1024),
        )
    });
    let timer = Instant::now();
    loop {
        if p.try_wait().map_err(|e| e.to_string())?.is_some() {
            break;
        }
        if timer.elapsed() > Duration::from_secs(12) {
            let _ = p.kill();
            let _ = p.wait();
            return Err("Скрипт остановлен через 12 секунд".into());
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    writer
        .join()
        .map_err(|_| "Ошибка передачи")?
        .map_err(|e| e.to_string())?;
    reader
        .join()
        .map_err(|_| "Нет ответа")?
        .map_err(|e| format!("Ошибка движка: {e}"))?
}
#[derive(Default)]
pub struct Runner {
    pub launch: Option<PathBuf>,
    pub queued_selection: Option<book::Selection>,
    running: Option<std::thread::JoinHandle<Result<(String, String), String>>>,
    before: String,
    preview: Option<String>,
    note: String,
    open: bool,
    case_selection: Option<book::Selection>,
}
impl Editor {
    pub fn scripts_ui(&mut self, ctx: &Context) {
        if let Some(path) = self.script.launch.take() {
            if let Some(selection) = self.script.queued_selection.take() {
                self.sel = selection;
                self.go = true;
            }
            if self.code || self.description || self.name.is_empty() {
                self.message = "Откройте книгу в режиме «Текст»".into();
                return;
            }
            let source = std::fs::read(&path).ok();
            match source.as_deref().map(edition_id) {
                Some(229232969832498611) => {
                    self.start_markers();
                    return;
                }
                Some(4049027780126464569) => {
                    self.start_tables();
                    return;
                }
                Some(15681059705216381656) => {
                    self.preview_blanks();
                    return;
                }
                _ => {}
            }
            if self.script.running.is_none() {
                sync(&mut self.xml, &mut self.blocks);
                let xml = self.xml.clone();
                self.script.before = xml.clone();
                self.script.case_selection = None;
                self.script.open = true;
                self.script.preview = None;
                if let Some(kind) = source.as_deref().and_then(case_edition) {
                    self.script.case_selection = Some(self.sel.clone());
                    match self.case_preview(kind) {
                        Ok(new) if new != self.xml => {
                            self.script.note = format!(
                                "Адаптация для FB2 Rust · {}\n{}",
                                path.file_stem().unwrap_or_default().to_string_lossy(),
                                parse(&new)
                                    .ok()
                                    .and_then(|a| a.get(self.sel.index).map(|b| b
                                        .rich
                                        .text
                                        .chars()
                                        .take(240)
                                        .collect::<String>()))
                                    .unwrap_or_default()
                            );
                            self.script.preview = Some(new);
                        }
                        Ok(_) => self.script.note = "Без изменений".into(),
                        Err(e) => self.script.note = e,
                    }
                } else {
                    self.script.note = format!("Выполняется {}", path.display());
                    self.script.running = Some(std::thread::spawn(move || {
                        let (result, mut message) = child(xml.clone(), path)?;
                        if result != xml {
                            if let Err(issue) = check::validate(&result) {
                                message.push_str("\nПроверка результата обнаружила ошибки. Проверьте их перед сохранением.\n");
                                message.push_str(&issue);
                            }
                        }
                        Ok((result, message))
                    }));
                }
            }
        }
        let s = &mut self.script;
        if s.running.as_ref().is_some_and(|t| t.is_finished()) {
            match s
                .running
                .take()
                .unwrap()
                .join()
                .unwrap_or(Err("Сбой процесса".into()))
            {
                Err(e) => s.note = format!("Скрипт не выполнен. Книга не изменена.\n{e}"),
                Ok((x, m)) => {
                    if let Some(options) = m
                        .strip_prefix("@review:")
                        .and_then(|v| serde_json::from_str::<Value>(v).ok())
                        .filter(|_| x == s.before)
                    {
                        s.open = false;
                        if let Some(stage) =
                            options["stage"].as_u64().filter(|v| (1..=4).contains(v))
                        {
                            self.start_tables();
                            if let Some(t) = &mut self.tables {
                                t.stage = stage as usize - 1;
                            }
                        } else if let Some(ch) =
                            options["marker"].as_str().and_then(|s| s.chars().next())
                        {
                            self.start_markers();
                            if let Some(p) = &mut self.markers {
                                p.to = ch;
                                p.clear = options["clear"].as_bool().unwrap_or(true);
                            }
                        } else {
                            self.message = "Проверьте параметры скрипта".into();
                        }
                        return;
                    }
                    if x == s.before {
                        s.note = format!("Без изменений\n{m}");
                    } else {
                        let at = s
                            .before
                            .bytes()
                            .zip(x.bytes())
                            .take_while(|(a, b)| a == b)
                            .count();
                        let snippet = |v: &str| {
                            v[v.floor_char_boundary(at.saturating_sub(60))
                                ..v.floor_char_boundary(at + 130)]
                                .to_owned()
                        };
                        s.note = format!(
                            "{m}\nПервое различие\nБыло: {}\nСтало: {}",
                            snippet(&s.before),
                            snippet(&x)
                        );
                        s.preview = Some(x);
                    }
                }
            }
        }
        if s.running.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let mut apply = false;
        Window::new("Результат скрипта")
            .open(&mut s.open)
            .default_width(510.)
            .show(ctx, |ui| {
                ScrollArea::vertical().max_height(280.).show(ui, |ui| {
                    ui.label(&s.note);
                });
                if s.preview.is_some() {
                    apply = ui.button("Применить к книге").clicked();
                }
            });
        if apply {
            if !self.code {
                sync(&mut self.xml, &mut self.blocks);
            }
            if self.script.before != self.xml || self.code {
                self.script.note = "Документ уже изменился. Запустите скрипт повторно.".into();
                self.script.preview = None;
            } else if let Some(xml) = self.script.preview.take() {
                self.message = self.commit(xml).err().unwrap_or_default();
                if let Some(mut sel) = self.script.case_selection.take() {
                    sel.range = 0..0;
                    self.sel = sel;
                    self.go = true;
                }
                self.script.open = false;
            }
        }
        if !self.script.open && self.script.running.is_none() {
            self.script.before.clear();
            self.script.preview = None;
        }
    }
}

#[test]
fn script_host() {
    let xml = include_str!("../Макет.fb2");
    let (new,note)=execute(xml,r#"function Run(){var all=document.getElementById("fbw_body").getElementsByTagName("P");all[0].innerText="Другой заголовок";MsgBox("Готово");}"#).unwrap();
    assert!(new.contains("Другой заголовок"));
    assert_eq!(note, "Готово");
    assert!(execute(xml, "function Run(){new ActiveXObject('unsupported')}").is_err());
    check::validate(&new).unwrap();
}

#[test]
fn high_level_api() {
    let xml = include_str!("../Макет-0.5.fb2");
    let (book, msg) = execute(xml, include_str!("../Примеры-скриптов/03_Пробелы-FBE.js")).unwrap();
    assert_eq!(book, xml.replace("а  ты", "а ты"));
    assert_eq!(msg, "Исправлено фрагментов: 1");
    assert!(
        execute(xml, "function Run(){FBE.message(FBE.sections().length);}")
            .unwrap()
            .1
            == "2"
    );
}

// Recognise only the exact legacy editions tested with this adapter.
fn edition_id(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0u64, |h, &b| h.wrapping_mul(131).wrapping_add(b as u64))
}
fn case_edition(bytes: &[u8]) -> Option<u8> {
    Some(match edition_id(bytes) {
        3846289415100219334 => 1,
        2235972488447933640 => 2,
        7111149147301694892 => 4,
        16742384837621053925 => 5,
        6306135545905474539 => 6,
        4673750265219990877 => 7,
        _ => return None,
    })
}
fn convert_case(
    r: &mut Rich,
    mut range: std::ops::Range<usize>,
    mut kind: u8,
) -> Result<(), String> {
    if kind == 6 {
        range = 0..r.text.len()
    } else if range.is_empty() {
        range = nav::word(&r.text, range.start)
    }
    let text = r
        .text
        .get(range.clone())
        .filter(|s| !s.is_empty())
        .ok_or("Выделите фрагмент или поставьте курсор на слово")?;
    if kind == 7 {
        kind = if text == text.to_uppercase() {
            2
        } else if text == text.to_lowercase() {
            4
        } else {
            1
        }
    }
    let mut first = true;
    let mut positions = vec![(0, 0)];
    let mut value = String::new();
    for (i, c) in text.char_indices() {
        let upper = kind == 1 || matches!(kind, 4 | 5 | 6) && first && c.is_alphabetic();
        if upper {
            value.extend(c.to_uppercase())
        } else if kind == 6 {
            value.push(c)
        } else {
            value.extend(c.to_lowercase())
        }
        if c.is_alphabetic() {
            first = false
        } else if kind == 5 && !c.is_numeric() {
            first = true
        }
        positions.push((i + c.len_utf8(), value.len()));
    }
    let shift = |at: usize| {
        if at <= range.start {
            at
        } else if at >= range.end {
            at - range.len() + value.len()
        } else {
            range.start + positions[positions.partition_point(|p| p.0 < at - range.start)].1
        }
    };
    for m in &mut r.marks {
        m.span = shift(m.span.start)..shift(m.span.end)
    }
    r.text.replace_range(range, &value);
    r.changed = true;
    Ok(())
}
impl Editor {
    fn case_preview(&mut self, kind: u8) -> Result<String, String> {
        let mut xml = self.xml.clone();
        let mut blocks = parse(&xml)?;
        let block = blocks.get_mut(self.sel.index).ok_or("Выберите абзац")?;
        let r = if let Some((y, x)) = self.sel.cell {
            let table = block.table.as_mut().ok_or("Нет таблицы")?;
            table.changed = true;
            table
                .rows
                .get_mut(y)
                .and_then(|row| row.cells.get_mut(x))
                .ok_or("Выберите ячейку")?
        } else {
            &mut block.rich
        };
        convert_case(r, self.sel.range.clone(), kind)?;
        sync(&mut xml, &mut blocks);
        parse(&xml)?;
        Ok(xml)
    }
}
#[test]
fn legacy_cases() {
    let mut e = Editor::default();
    e.new_book();
    e.commit(e.xml.replace("<p></p>", "<p>оДин <strong>два</strong></p>"))
        .unwrap();
    e.sel.index = 1;
    e.sel.range = 0..e.blocks[1].rich.text.len();
    for (k, want) in [
        (1, "ОДИН <strong>ДВА"),
        (2, "один <strong>два"),
        (4, "Один <strong>два"),
        (5, "Один <strong>Два"),
        (6, "ОДин <strong>два"),
        (7, "ОДИН <strong>ДВА"),
    ] {
        assert!(e.case_preview(k).unwrap().contains(want))
    }
}
#[test]
fn legacy_js() {
    let xml = include_str!("../Макет-0.5.fb2");
    let (after,_)=execute(xml,r#"function Run(){var s=FBE.sections()[0];var line=document.createElement("P");s.insertBefore(line,s.firstChild);window.external.inflateBlock(line)=true;}"#).unwrap();
    assert_eq!(
        after.matches("empty-line").count(),
        xml.matches("empty-line").count() + 1
    );
    let (after,_)=execute(xml,r#"function Run(){for(const p of FBE.paragraphs()){if(p.getElementsByTagName("STRONG").length>0&&!p.getElementsByTagName("A").length){p.innerHTML=p.innerHTML.replace("08:20","10:30");}}}"#).unwrap();
    assert!(after.contains("10:30"));
}

// Адаптация пустые_строки.js. Вставляем только между двумя непустыми
// соседними p, чтобы повторный запуск не умножал интервалы.
fn add_blanks(xml: &str, blocks: &[Block]) -> (String, usize, usize) {
    let mut output = String::with_capacity(xml.len());
    let mut last = 0;
    let (mut added, mut existing) = (0, 0);
    let ordinary =
        |b: &Block| b.kind == "Текст" && b.parent == "section" && !b.rich.text.trim().is_empty();
    for pair in blocks.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if !ordinary(a) || !xml[a.range.end..b.range.start].trim().is_empty() {
            continue;
        }
        if ordinary(b) {
            output.push_str(&xml[last..a.range.end]);
            // У абзаца может быть своё объявление пространства имён.
            if !a.rich.prefix.is_empty() || a.rich.open.contains("xmlns") {
                output.push_str(
                    r#"<empty-line xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"/>"#,
                );
            } else {
                output.push_str("<empty-line/>");
            }
            last = a.range.end;
            added += 1;
        } else if b.kind == "Интервал"
            || (b.kind == "Текст" && b.rich.text.trim().is_empty() && b.images.is_empty())
        {
            existing += 1;
        }
    }
    output.push_str(&xml[last..]);
    (output, added, existing)
}

impl Editor {
    pub fn preview_blanks(&mut self) {
        if self.script.running.is_some() {
            self.message = "Дождитесь завершения скрипта".into();
            return;
        }
        sync(&mut self.xml, &mut self.blocks);
        let (xml, added, existing) = add_blanks(&self.xml, &self.blocks);
        self.script = Runner {
            before: self.xml.clone(),
            preview: (added > 0).then_some(xml),
            note: format!(
                "Пустые строки между абзацами. Будет добавлено: {added}. Уже есть: {existing}."
            ),
            open: true,
            ..Default::default()
        };
    }
}

#[test]
fn blank_script_respects_boundaries() {
    let mut e = Editor::default();
    e.new_book();
    let xml = e.xml.replace(
        "<p></p>",
        "<p>А</p><p>Б</p><empty-line/><p>В</p><cite><p>Г</p><p>Д</p></cite><p>Е</p>",
    );
    let (new, added, existing) = add_blanks(&xml, &parse(&xml).unwrap());
    assert_eq!((added, existing), (1, 1));
    assert_eq!(new, xml.replace("<p>Б", "<empty-line/><p>Б"));
    assert_eq!(add_blanks(&new, &parse(&new).unwrap()).1, 0);
    check::validate(&new).unwrap();
}

#[test]
fn editable_scripts() {
    let mut e = Editor::default();
    e.new_book();
    let xml = e.xml.replace("<p></p>", "<p>А</p><p>Б</p>");
    let out = execute(&xml, include_str!("../Scripts/Пустые_строки.js"))
        .unwrap()
        .0;
    assert!(out.contains("<empty-line/>"));
    assert_eq!(
        execute(&out, include_str!("../Scripts/Пустые_строки.js"))
            .unwrap()
            .0,
        out
    );
    for script in [
        include_str!("../Scripts/Маркеры.js"),
        include_str!("../Scripts/Таблицы.js"),
    ] {
        assert!(execute(&xml, script).unwrap().1.starts_with("@review:"));
    }
    let (_, message) = execute(
        &xml,
        include_str!("../Scripts/Подзаголовки_и_пустые_строки.js"),
    )
    .unwrap();
    assert!(message.contains("Подзаголовков преобразовано:"));
}

#[test]
fn subtitle_and_blank_lines_script_adapts_legacy_script() {
    let xml = include_str!("../Макет.fb2").replace(
        "<p></p>",
        "<section><title><p>Раздел</p></title><p class=\"subtitle\">Подзаголовок</p><p>А</p><p>Б</p></section>",
    );
    let (out, message) = execute(
        &xml,
        include_str!("../Scripts/Подзаголовки_и_пустые_строки.js"),
    )
    .unwrap();
    assert!(message.contains("Подзаголовков преобразовано: 1"));
    assert!(out.contains("<empty-line/>"));
    assert!(!out.contains("class=\"subtitle\""));
    check::validate(&out).unwrap();
}

#[test]
fn common_dom_helpers_are_available_to_old_scripts() {
    let xml = include_str!("../Макет.fb2");
    let script = r#"function Run(){
        var root=document.querySelector('#fbw_body');
        var ps=root.querySelectorAll('P');
        var all=document.getElementsByClassName('section');
        if(!root || !ps.length || !all.length) throw Error('DOM helpers missing');
        ps[0].setAttribute('data-test','ok');
        MsgBox(ps[0].outerHTML.indexOf('data-test')>=0 ? 'ok' : 'bad');
    }"#;
    let (_, message) = execute(xml, script).unwrap();
    assert_eq!(message, "ok");
}
