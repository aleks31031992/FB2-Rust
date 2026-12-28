use std::io::Write;
use std::process::{Command, Stdio};

pub fn validate(xml: &str) -> Result<String, String> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| format!("{}:{}  {e}", e.pos().row, e.pos().col))?;
    if !doc
        .root_element()
        .has_tag_name(("http://www.gribuser.ru/xml/fictionbook/2.0", "FictionBook"))
    {
        return Err("1:1  Ожидается корневой элемент FictionBook с пространством имён FB2".into());
    }
    let ids = doc
        .descendants()
        .filter_map(|n| n.attribute("id"))
        .collect::<std::collections::HashSet<_>>();
    let mut broken = vec![];
    let mut warnings = vec![];
    for node in doc.descendants().filter(|n| n.is_element()) {
        if let Some(target) = node
            .attribute(("http://www.w3.org/1999/xlink", "href"))
            .and_then(|s| s.strip_prefix('#'))
        {
            if !ids.contains(target) {
                let pos = doc.text_pos_at(node.range().start);
                if node.has_tag_name("image")
                    || target.rsplit_once('.').is_some_and(|(_, ext)| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg"
                        )
                    })
                {
                    if warnings.len() < 50 {
                        warnings.push(format!(
                            "{}:{}  Нет рисунка #{} • можно сохранить без изображения",
                            pos.row, pos.col, target
                        ));
                    }
                    continue;
                }
                broken.push(format!(
                    "{}:{}  Не найдена цель ссылки #{}",
                    pos.row, pos.col, target
                ));
                if broken.len() >= 50 {
                    break;
                }
            }
        }
    }
    drop(ids);
    drop(doc);
    let mut cmd;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd = Command::new(
            std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
                .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
        );
        cmd.creation_flags(0x08000000).args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("check.ps1"),
        ]);
    }
    #[cfg(not(windows))]
    {
        let local = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("schema")
            .join("FictionBook.xsd");
        cmd = Command::new("xmllint");
        cmd.args(["--nonet", "--noout", "--schema"])
            .arg(if local.exists() {
                local
            } else {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/FictionBook.xsd")
            })
            .arg("-");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Не удалось запустить проверку XSD: {e}"))?;
    let mut pipe = child.stdin.take().unwrap();
    let data = xml.as_bytes().to_vec();
    let writer = std::thread::spawn(move || -> std::io::Result<()> {
        #[cfg(windows)]
        for bytes in [
            include_bytes!("../schema/FictionBookLang.xsd").as_slice(),
            include_bytes!("../schema/FictionBookLinks.xsd").as_slice(),
            include_bytes!("../schema/FictionBookGenres.xsd").as_slice(),
            include_bytes!("../schema/FictionBook.xsd").as_slice(),
            data.as_slice(),
        ] {
            pipe.write_all(&(bytes.len() as u32).to_le_bytes())?;
            pipe.write_all(bytes)?;
        }
        #[cfg(not(windows))]
        pipe.write_all(&data)?;
        Ok(())
    });
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let sent = writer.join().unwrap();
    if !out.status.success()
        || (cfg!(windows) && String::from_utf8_lossy(&out.stdout).trim() != "OK")
    {
        return Err(format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    sent.map_err(|e| e.to_string())?;
    if broken.is_empty() {
        Ok(warnings.join("\n"))
    } else {
        Err(broken.join("\n"))
    }
}

#[test]
fn schema() {
    let xml = include_str!("../Пример.fb2");
    validate(xml).unwrap();
    let err = validate(&xml.replace("<section>", "<section><wrong/>")).unwrap_err();
    assert!(err.contains("wrong"), "{err}");
    let missing = include_str!("../Макет.fb2").replace("#river", "#missing");
    assert!(validate(&missing).unwrap_err().contains("#missing"));
}
