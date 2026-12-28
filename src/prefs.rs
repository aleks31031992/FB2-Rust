use super::*;
use std::path::{Path, PathBuf};
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub size: u8,
    pub body: String,
    pub code: String,
    pub custom: bool,
    pub fg: [u8; 3],
    pub bg: [u8; 3],
    pub wrap: bool,
    pub lines: bool,
    pub spaces: bool,
    pub ends: bool,
    pub syntax: bool,
    pub pair: bool,
    pub lite: bool,
    pub restore: bool,
    pub original: bool,
    pub charset: String,
    pub image: String,
    pub quality: u8,
    pub nbsp: String,
    pub keys: Vec<String>,
    pub folder: PathBuf,
    pub ask: bool,
}
const KEYS: &[(&str, &str)] = &[
    ("Открыть", "Ctrl+O"),
    ("Сохранить", "F2"),
    ("Сохранить как", "Shift+F2"),
    ("Проверить", "F8"),
    ("Поиск", "Ctrl+F"),
    ("Замена", "Ctrl+H"),
    ("Далее", "F3"),
    ("Разрезать", "Shift+Enter"),
    ("Клонировать", "Ctrl+Enter"),
    ("Склеить", "Alt+Delete"),
    ("Убрать внешний", "Ctrl+Alt+Space"),
    ("Ссылка", "Ctrl+L"),
    ("Сноска", "Ctrl+W"),
    ("Автор", "Alt+A"),
    ("Таблица", "Alt+T"),
    ("Рисунок", "Ctrl+M"),
    ("Тело", "Alt+Shift+B"),
    ("Режим", "F6"),
    ("Быстрый режим", "F5"),
    ("Неразрывный пробел", "Ctrl+Shift+Space"),
];
impl Default for Prefs {
    fn default() -> Self {
        Self {
            size: 12,
            body: "Стандартный".into(),
            code: "Стандартный".into(),
            custom: false,
            fg: [0; 3],
            bg: [255; 3],
            wrap: true,
            lines: false,
            spaces: false,
            ends: false,
            syntax: true,
            pair: false,
            lite: false,
            restore: true,
            original: true,
            charset: "UTF-8".into(),
            image: "Оригинал".into(),
            quality: 85,
            nbsp: "\u{a0}".into(),
            keys: KEYS.iter().map(|v| v.1.into()).collect(),
            folder: PathBuf::new(),
            ask: false,
        }
    }
}
fn config() -> PathBuf {
    recovery().with_file_name("settings.json")
}
pub fn cursor(path: &Path) -> PathBuf {
    recovery().with_file_name(format!(
        "position-{:x}",
        fingerprint(&path.to_string_lossy())
    ))
}
fn combo(ui: &mut Ui, name: &str, v: &mut String, choices: &[&str]) {
    ComboBox::from_label(name)
        .selected_text(v.as_str())
        .show_ui(ui, |ui| {
            for &s in choices {
                ui.selectable_value(v, s.into(), s);
            }
        });
}
fn shortcut(s: &str) -> Option<(Modifiers, Key)> {
    let mut m = Modifiers::NONE;
    let mut key = None;
    for part in s.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "ctrl" => m |= Modifiers::CTRL,
            "alt" => m |= Modifiers::ALT,
            "shift" => m |= Modifiers::SHIFT,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(
                    Key::from_name(part.trim())
                        .or_else(|| Key::from_name(&part.trim().to_ascii_uppercase()))?,
                );
            }
        }
    }
    let k = key?;
    if m == Modifiers::NONE && !k.name().starts_with('F') {
        return None;
    }
    Some((m, k))
}
impl Prefs {
    pub fn read() -> Self {
        let mut p: Self = std::fs::read(config())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if p.keys.len() != KEYS.len() {
            p.keys = Self::default().keys
        }
        p.size = p.size.clamp(8, 36);
        p
    }
    pub fn remap(&self, raw: &mut RawInput) {
        raw.events.retain_mut(|event| {
            let Event::Key {
                key,
                modifiers,
                pressed: true,
                ..
            } = event
            else {
                return true;
            };
            let equal = |s: &str| {
                shortcut(s).is_some_and(|(m, k)| {
                    k == *key
                        && m.alt == modifiers.alt
                        && m.shift == modifiers.shift
                        && m.ctrl == modifiers.ctrl
                })
            };
            if let Some(i) = self.keys.iter().position(|v| equal(v)) {
                if i == KEYS.len() - 1 {
                    *event = Event::Text(self.nbsp.clone());
                    return true;
                }
                if let Some((m, k)) = shortcut(KEYS[i].1) {
                    *modifiers = m;
                    *key = k;
                }
                true
            } else {
                !KEYS.iter().any(|v| equal(v.1))
            }
        });
    }
    pub fn encode_image(&self, data: Vec<u8>) -> Result<Vec<u8>, String> {
        if self.image == "Оригинал" {
            return Ok(data);
        }
        let img = ::image::load_from_memory(&data).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        if self.image == "JPEG" {
            ::image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, self.quality)
                .encode_image(&img.to_rgb8())
        } else {
            img.write_to(
                &mut std::io::Cursor::new(&mut out),
                ::image::ImageFormat::Png,
            )
        }
        .map_err(|e| e.to_string())?;
        Ok(out)
    }
}
impl Editor {
    pub fn preferences(&mut self, ctx: &Context) {
        if !self.settings {
            return;
        }
        let mut apply = false;
        let mut cancel = false;
        let p = self.options.get_or_insert_with(|| {
            let mut p = self.prefs.clone();
            p.lite = self.extra.lite;
            p
        });
        Window::new("Настройки").open(&mut self.settings).default_width(485.).resizable(true).vscroll(true).show(ctx,|ui|{
ui.horizontal(|ui|{for (j,s) in ["Вид","Другое","Клавиши"].iter().enumerate(){ui.selectable_value(&mut self.tab,j,*s);}});
ui.separator();
match self.tab{
0=>{
ui.group(|ui|{ui.strong("Общее");ui.horizontal(|ui|{ui.label("Язык интерфейса — русский");ui.label("Размер шрифта");ui.add(DragValue::new(&mut p.size).range(8..=36));});});
ui.group(|ui|{ui.strong("Тело");combo(ui,"Шрифт текста",&mut p.body,&["Стандартный","Trebuchet MS","Arial","Times New Roman","DejaVu Sans"]);ui.horizontal(|ui|{ui.checkbox(&mut p.custom,"Свои цвета");ui.label("Текст");ui.color_edit_button_srgb(&mut p.fg);ui.label("Фон");ui.color_edit_button_srgb(&mut p.bg);});ui.checkbox(&mut p.lite,"Быстрый режим без загрузки рисунков");});
ui.group(|ui|{ui.strong("Редактор кода");combo(ui,"Шрифт кода",&mut p.code,&["Стандартный","Lucida Console","Consolas","Courier New","DejaVu Sans Mono"]);
Grid::new("code-options").show(ui,|ui|{ui.checkbox(&mut p.wrap,"Перенос строк");ui.checkbox(&mut p.spaces,"Показывать пробелы");ui.end_row();ui.checkbox(&mut p.syntax,"Подсветка синтаксиса");ui.checkbox(&mut p.lines,"Показывать номера строк");ui.end_row();ui.checkbox(&mut p.ends,"Символы конца строк");ui.checkbox(&mut p.pair,"Подсветка парных тегов");});});
}
1=>{
ui.group(|ui|{ui.strong("Сохранение и открытие");combo(ui,"Кодировка",&mut p.charset,&["UTF-8","windows-1251"]);ui.checkbox(&mut p.original,"Сохранять исходную кодировку");ui.checkbox(&mut p.restore,"Восстанавливать позицию курсора");});
ui.group(|ui|{ui.strong("Дополнительная папка скриптов");ui.label(p.folder.display().to_string());ui.horizontal(|ui|{if ui.button("Выбрать…").clicked(){if let Some(dir)=rfd::FileDialog::new().pick_folder(){p.folder=dir;}}if ui.button("Очистить").clicked(){p.folder.clear();}});});
ui.group(|ui|{ui.strong("Изображения");combo(ui,"Формат новых рисунков",&mut p.image,&["Оригинал","JPEG","PNG"]);ui.add(Slider::new(&mut p.quality,1..=100).text("Качество JPEG"));ui.checkbox(&mut p.ask,"Подтверждать вставку рисунка");});
ui.horizontal(|ui|{ui.label("Неразрывный пробел");ui.selectable_value(&mut p.nbsp,"\u{a0}".into(),"Обычный U+00A0");ui.selectable_value(&mut p.nbsp,"\u{202f}".into(),"Узкий U+202F");});
}
_=>{
ui.label("Введите сочетание, например Ctrl+Shift+F9. Пустое поле отключает команду.");
Grid::new("keymap").striped(true).show(ui,|ui|{for (v,(name,base)) in p.keys.iter_mut().zip(KEYS){
ui.label(*name);ui.add(TextEdit::singleline(v).desired_width(140.));if ui.small_button("По умолчанию").clicked(){*v=base.to_string();}if ui.small_button("Удалить").clicked(){v.clear();}ui.end_row();}});
}
}
ui.separator();
let bad=p.keys.iter().enumerate().find(|(j,s)|!s.is_empty()&&(shortcut(s).is_none()||p.keys[..*j].iter().any(|a|shortcut(a)==shortcut(s))));
if let Some((j,_))=bad{ui.colored_label(Color32::RED,format!("Повтор или неверное сочетание для «{}»",KEYS[j].0));}
ui.horizontal(|ui|{apply=ui.add_enabled(bad.is_none(),Button::new("OK")).clicked();cancel=ui.button("Отмена").clicked();});
});
        if apply {
            let result = std::fs::create_dir_all(recovery())
                .and_then(|_| write_book(&config(), &serde_json::to_string_pretty(p)?, false));
            if let Err(e) = result {
                self.message = format!("Настройки не сохранены. {e}");
                return;
            }
            self.prefs = p.clone();
            self.extra.lite = p.lite;
            self.extra.cache.clear();
            self.extra.reload();
            book::configure(ctx, p);
            self.settings = false;
        }
        if cancel || !self.settings {
            self.options = None;
            self.settings = false;
        }
    }
    pub fn remember_cursor(&self) {
        if let Some(path) = self.path.as_ref().filter(|_| self.prefs.restore) {
            let mut s = self.sel.clone();
            if self.code && !self.reparse {
                nav::map(
                    &self.xml,
                    &self.blocks,
                    &mut s,
                    &mut self.source.clone(),
                    false,
                )
            }
            let _ = std::fs::create_dir_all(recovery());
            let _ = write_book(
                &cursor(path),
                &format!("{} {}", s.index, s.range.start),
                false,
            );
        }
    }
}

pub fn decode(bytes: &[u8]) -> Result<(String, String), String> {
    let header = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_ascii_lowercase();
    let win = header.trim_start().starts_with("<?xml")
        && header
            .split("?>")
            .next()
            .is_some_and(|s| s.contains("windows-1251") || s.contains("cp1251"));
    if win {
        let (s, bad) = encoding_rs::WINDOWS_1251.decode_without_bom_handling(bytes);
        if bad {
            return Err("Ошибка Windows-1251".into());
        }
        Ok((s.into_owned(), "windows-1251".into()))
    } else {
        Ok((
            std::str::from_utf8(bytes)
                .map_err(|e| format!("Нужна UTF-8 или Windows-1251. {e}"))?
                .to_owned(),
            "UTF-8".into(),
        ))
    }
}
pub fn encode(s: &str, charset: &str) -> Result<(String, Vec<u8>), String> {
    let mut s = s.to_owned();
    if s.trim_start_matches('\u{feff}').starts_with("<?xml") {
        if let Some(at) = s.find("?>") {
            let re = regex::Regex::new(r#"(?i)encoding\s*=\s*['"]([^'"]+)['"]"#).unwrap();
            if let Some(c) = re.captures(&s[..at]) {
                let r = c.get(1).unwrap().range();
                if !s[r.clone()].eq_ignore_ascii_case(charset) {
                    s.replace_range(r, charset);
                }
            } else if charset == "windows-1251" {
                s.insert_str(at, " encoding=\"windows-1251\"");
            }
        }
    } else if charset == "windows-1251" {
        s.insert_str(0, "<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n");
    }
    if charset == "windows-1251" {
        s = s.trim_start_matches('\u{feff}').to_owned();
        let (buf, _, bad) = encoding_rs::WINDOWS_1251.encode(&s);
        if bad {
            return Err("Есть символы вне Windows-1251. В настройках выберите UTF-8 и снимите «Сохранять исходную кодировку».".into());
        }
        let bytes = buf.into_owned();
        Ok((s, bytes))
    } else {
        let bytes = s.as_bytes().to_vec();
        Ok((s, bytes))
    }
}
