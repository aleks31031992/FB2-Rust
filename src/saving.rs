use super::*;
use std::path::PathBuf;
use std::thread::JoinHandle;

pub(super) enum State {
    Ask(u8),
    Writing(JoinHandle<Result<Option<Saved>, String>>),
    Error(String),
}

pub(super) struct Job {
    mode: u8,
    name: String,
    path: Option<PathBuf>,
    charset: String,
    xml: String,
    blocks: Option<Vec<Block>>,
    stamp: u64,
}

pub(super) struct Saved {
    path: PathBuf,
    stamp: u64,
    snapshot: u64,
    charset: String,
    copy: bool,
}

impl Job {
    pub(super) fn run(mut self) -> Result<Option<Saved>, String> {
        if let Some(mut blocks) = self.blocks.take() {
            sync(&mut self.xml, &mut blocks);
        }
        let mode = self.mode;
        let charset = self.charset;
        let path = if mode == 0 && self.path.is_some() {
            self.path.clone().unwrap()
        } else {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("FictionBook", &["fb2"])
                .set_file_name(if mode == 2 { "copy.fb2" } else { &self.name })
                .save_file()
            else {
                return Ok(None);
            };
            path
        };
        if mode == 2 && path.exists() {
            return Err("Для копии укажите новое имя".into());
        }
        if let Err(e) = roxmltree::Document::parse(&self.xml) {
            return Err(format!(
                "{}\nНекорректный XML. {e}\nИсправьте синтаксис в режиме «Код».",
                path.display()
            ));
        }
        if self.path.as_ref() == Some(&path) {
            let old = std::fs::read(&path).map_err(|e| {
                format!(
                    "{}\nНе удалось проверить исходный файл. {e}\nСохраните под другим именем.",
                    path.display()
                )
            })?;
            if fingerprint(&prefs::decode(&old)?.0) != self.stamp {
                return Err(format!(
                    "{}\nФайл изменён извне. Используйте «Сохранить как…».",
                    path.display()
                ));
            }
        }
        let (output, bytes) = prefs::encode(&self.xml, &charset)?;
        write_bytes(&path,&bytes,mode==2).map_err(|e|format!("{}\nОшибка записи. {e}\nПроверьте доступ к папке, свободное место и не занят ли файл другой программой. Попробуйте Shift+F2.",path.display()))?;
        Ok(Some(Saved {
            path,
            stamp: fingerprint(&output),
            snapshot: fingerprint(&self.xml),
            charset,
            copy: mode == 2,
        }))
    }
}

impl Editor {
    pub(super) fn save_job(&mut self, mode: u8) -> Job {
        Job {
            mode,
            name: self.name.clone(),
            xml: self.xml.clone(),
            blocks: (!self.code).then(|| self.blocks.clone()),
            path: self.path.clone(),
            stamp: self.stamp,
            charset: if self.prefs.original && !self.encoding.is_empty() {
                self.encoding.clone()
            } else {
                self.prefs.charset.clone()
            },
        }
    }

    pub(super) fn saved(&mut self, done: Saved) {
        self.message = format!("Сохранено в {}", done.path.display());
        if done.copy {
            return;
        }
        if !self.code {
            sync(&mut self.xml, &mut self.blocks);
        }
        self.encoding = done.charset;
        self.stamp = done.stamp;
        self.name = done
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.path = Some(done.path);
        if fingerprint(&self.xml) == done.snapshot {
            self.discard_draft();
            self.dirty = false;
        } else {
            self.dirty = true;
            self.message.push_str(". В книге есть новые правки.");
        }
    }

    pub(super) fn save_overlay(&mut self, ctx: &Context) {
        let Some(mut state) = self.manual_save.take() else {
            return;
        };
        if matches!(&state, State::Writing(task) if task.is_finished()) {
            let State::Writing(task) = state else {
                unreachable!()
            };
            match task
                .join()
                .unwrap_or_else(|_| Err("Ошибка процесса сохранения".into()))
            {
                Ok(Some(done)) => {
                    self.saved(done);
                    return;
                }
                Ok(None) => return,
                Err(err) => state = State::Error(err),
            }
        }
        let mut yes = false;
        let mut cancel = false;
        Modal::new(Id::new("save-document")).show(ctx, |ui| {
            ui.set_width(390.);
            ui.set_min_height(138.);
            ui.add_space(10.);
            match &state {
                State::Ask(mode) => {
                    let question = match mode {
                        1 => "Сохранить под другим именем?",
                        2 => "Сохранить копию?",
                        _ => "Сохранить файл?",
                    };
                    ui.heading(question);
                    ui.label(&self.name);
                    ui.add_space(25.);
                    ui.horizontal(|ui| {
                        yes = ui.add_sized([120., 38.], Button::new("Да")).clicked()
                            || ui.input(|i| i.key_pressed(Key::Enter));
                        cancel = ui.add_sized([120., 38.], Button::new("Нет")).clicked()
                            || ui.add_sized([120., 38.], Button::new("Отмена")).clicked()
                            || ui.input(|i| i.key_pressed(Key::Escape));
                    });
                }
                State::Writing(_) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Сохранение книги…");
                    });
                    ctx.request_repaint_after(std::time::Duration::from_millis(60));
                }
                State::Error(msg) => {
                    ui.heading("Не удалось сохранить книгу");
                    ui.label(msg);
                    cancel = ui.button("Вернуться к книге").clicked()
                        || ui.input(|i| i.key_pressed(Key::Escape));
                }
            }
        });
        if cancel {
            return;
        }
        if let State::Ask(mode) = state {
            if yes {
                let job = self.save_job(mode);
                state = match std::thread::Builder::new()
                    .name("fb2-save".into())
                    .spawn(move || job.run())
                {
                    Ok(task) => State::Writing(task),
                    Err(e) => State::Error(e.to_string()),
                };
                ctx.request_repaint();
            }
        }
        self.manual_save = Some(state);
    }
}

#[test]
fn edits_after_snapshot_remain_dirty() {
    let mut e = Editor::default();
    e.new_book();
    let path = std::env::temp_dir().join(format!("fb2-save-job-{}.fb2", std::process::id()));
    write_book(&path, &e.xml, true).unwrap();
    e.path = Some(path.clone());
    e.stamp = fingerprint(&e.xml);
    e.blocks[1].rich.insert_text("Текст", 0);
    let job = e.save_job(0);
    let task = std::thread::spawn(move || job.run());
    e.blocks[1].rich.insert_text("Новый ", 0);
    e.saved(task.join().unwrap().unwrap().unwrap());
    assert!(e.dirty && e.xml.contains("Новый Текст"));
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("<p>Текст</p>"));
    e.save().unwrap();
    assert!(!e.dirty);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn roundtrip_external_fixture() {
    let input = std::env::var_os("FB2_TEST_BOOK").unwrap_or_else(|| "Макет-0.5.fb2".into());
    let temp = std::env::temp_dir().join(format!("fb2-roundtrip-{}.fb2", std::process::id()));
    let initial = std::fs::read(input).unwrap();
    write_bytes(&temp, &initial, true).unwrap();
    let mut e = Editor::default();
    e.open_path(temp.clone()).unwrap();
    let tables = e.blocks.iter().filter(|b| b.table.is_some()).count();
    let i = e.blocks.iter().position(|b| b.kind == "Текст").unwrap();
    e.blocks[i].rich.insert_text("Проверка ", 0);
    e.dirty = true;
    let job = e.save_job(0);
    let task = std::thread::spawn(move || job.run());
    e.saved(task.join().unwrap().unwrap().unwrap());
    assert!(!e.dirty);
    let mut reopened = Editor::default();
    reopened.open_path(temp.clone()).unwrap();
    assert!(reopened.blocks[i].rich.text.starts_with("Проверка "));
    assert_eq!(
        tables,
        reopened.blocks.iter().filter(|b| b.table.is_some()).count()
    );
    assert_eq!(reopened.xml, e.xml);
    std::fs::remove_file(temp).unwrap();
}
