use super::*;
use roxmltree::Node;
use std::ops::Range;
type Patch = Option<(Range<usize>, String)>;
const TITLE: &[(&str, &str)] = &[
    ("genre", "Жанр"),
    ("author", "Автор"),
    ("book-title", "Название"),
    ("annotation", "Аннотация"),
    ("keywords", "Ключевые слова"),
    ("date", "Дата"),
    ("coverpage", "Обложка"),
    ("lang", "Язык"),
    ("src-lang", "Язык оригинала"),
    ("translator", "Переводчик"),
    ("sequence", "Серия"),
];
const PERSON: &[(&str, &str)] = &[
    ("first-name", "Имя"),
    ("middle-name", "Отчество"),
    ("last-name", "Фамилия"),
    ("nickname", "Псевдоним"),
    ("home-page", "Сайт"),
    ("email", "Почта"),
    ("id", "ID автора"),
];
const DOC: &[(&str, &str)] = &[
    ("author", "Создатель FB2"),
    ("program-used", "Программа"),
    ("date", "Дата создания"),
    ("src-url", "Источник"),
    ("src-ocr", "Распознавание"),
    ("id", "ID документа"),
    ("version", "Версия"),
    ("history", "История"),
    ("publisher", "Издатель FB2"),
];
const PUB: &[(&str, &str)] = &[
    ("book-name", "Название издания"),
    ("publisher", "Издательство"),
    ("city", "Город"),
    ("year", "Год"),
    ("isbn", "ISBN"),
    ("sequence", "Серия"),
];
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn q(n: Node) -> String {
    let raw = &n.document().input_text()[n.range()];
    raw[1..]
        .split(|c: char| c.is_whitespace() || matches!(c, '>' | '/'))
        .next()
        .unwrap()
        .into()
}
fn prefix(n: Node) -> String {
    q(n).split_once(':')
        .map_or(String::new(), |(p, _)| format!("{p}:"))
}
fn append(n: Node, content: String) -> Patch {
    let raw = &n.document().input_text()[n.range()];
    let end = n.range().end;
    if raw.ends_with("/>") {
        Some((end - 2..end, format!(">{content}</{}>", q(n))))
    } else {
        let pos = n.range().start + raw.rfind("</")?;
        Some((pos..pos, content))
    }
}
fn insert(parent: Node, order: &[(&str, &str)], key: &str, body: String) -> Patch {
    let pos = |k: &str| {
        order
            .iter()
            .position(|(tag, _)| *tag == k)
            .unwrap_or(order.len())
    };
    let prefix = prefix(parent);
    let new = if key == "sequence" {
        format!(r#"<{prefix}sequence name=""/>"#)
    } else {
        format!("<{prefix}{key}>{body}</{prefix}{key}>")
    };
    if let Some(after) = parent
        .children()
        .find(|c| c.is_element() && pos(c.tag_name().name()) > pos(key))
    {
        let at = after.range().start;
        Some((at..at, new))
    } else {
        append(parent, new)
    }
}
fn field(ui: &mut Ui, name: &str, v: &mut String) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([138., 21.], Label::new(name));
        ui.add(TextEdit::singleline(v).desired_width(f32::INFINITY))
            .changed()
    })
    .inner
}
fn attribute(ui: &mut Ui, n: Node, name: &str, label: &str, patch: &mut Patch) {
    let attr = n.attribute_node(name);
    let mut value = n.attribute(name).unwrap_or("").to_string();
    if field(ui, label, &mut value) {
        let at = n.range().start + 1 + q(n).len();
        let range = attr.map_or(at..at, |a| a.range());
        let space = if attr.is_some() { "" } else { " " };
        *patch = Some((
            range,
            if value.is_empty() && !matches!(name, "name" | "info-type") {
                String::new()
            } else {
                format!("{space}{name}=\"{}\"", esc(&value))
            },
        ));
    }
}
fn simple(ui: &mut Ui, n: Node, label: &str, patch: &mut Patch) {
    if n.children().any(|c| c.is_element()) {
        for (i, c) in n
            .descendants()
            .filter(|v| v.is_text() && !v.text().unwrap_or("").trim().is_empty())
            .enumerate()
        {
            let mut s = c.text().unwrap().to_string();
            if field(ui, &format!("{label} {}", i + 1), &mut s) {
                *patch = Some((c.range(), esc(&s)));
            }
        }
    } else {
        let mut v = n.text().unwrap_or("").to_string();
        if field(ui, label, &mut v) {
            *patch = if let Some(c) = n.first_child().filter(|v| v.is_text()) {
                Some((c.range(), esc(&v)))
            } else {
                append(n, esc(&v))
            };
        }
    }
}
const XLINK: &str = "http://www.w3.org/1999/xlink";
fn swap(a: Node, b: Node) -> Patch {
    let xml = a.document().input_text();
    let (a, b) = (a.range(), b.range());
    Some((
        a.start..b.end,
        format!("{}{}{}", &xml[b.clone()], &xml[a.end..b.start], &xml[a]),
    ))
}
fn arrows(ui: &mut Ui, nodes: &[Node], i: usize, patch: &mut Patch) {
    if nodes.len() < 2 {
        return;
    }
    if ui
        .add_enabled(i > 0, Button::new("↑").small())
        .on_hover_text("Выше")
        .clicked()
    {
        *patch = swap(nodes[i - 1], nodes[i]);
    }
    if ui
        .add_enabled(i + 1 < nodes.len(), Button::new("↓").small())
        .on_hover_text("Ниже")
        .clicked()
    {
        *patch = swap(nodes[i], nodes[i + 1]);
    }
}
fn cover_patch(parent: Node, cover: Option<Node>, image: Option<Node>, id: &str) -> Patch {
    let href = format!("#{}", esc(id).replace('\'', "&apos;"));
    if let Some(n) = image {
        if let Some(a) = n.attribute_node((XLINK, "href")) {
            return Some((a.range_value(), href));
        }
        let at = n.range().start + 1 + q(n).len();
        let k = (0..)
            .map(|i| format!("xl{i}"))
            .find(|k| n.lookup_namespace_uri(Some(k)).is_none())?;
        return Some((at..at, format!(r#" xmlns:{k}="{XLINK}" {k}:href="{href}""#)));
    }
    let p = prefix(cover.unwrap_or(parent));
    let image = format!(r#"<{p}image xmlns:xl="{XLINK}" xl:href="{href}"/>"#);
    if let Some(n) = cover {
        append(n, image)
    } else {
        insert(parent, TITLE, "coverpage", image)
    }
}
fn remove_cover(cover: Node, image: Node) -> Patch {
    let remove = if cover.children().filter(|n| n.is_element()).count() == 1 {
        cover
    } else {
        image
    };
    Some((remove.range(), String::new()))
}
fn covers_ui(ui: &mut Ui, parent: Node, cover: Option<Node>, patch: &mut Patch) {
    let ids: Vec<_> = parent
        .document()
        .root_element()
        .children()
        .filter(|n| {
            n.has_tag_name("binary")
                && n.attribute("content-type")
                    .is_none_or(|t| t.starts_with("image/"))
        })
        .filter_map(|n| n.attribute("id"))
        .filter(|id| !id.is_empty())
        .collect();
    let images: Vec<_> = cover
        .into_iter()
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name("image"))
        .collect();
    ui.strong("Обложка");
    for i in 0..=images.len() {
        let image = images.get(i).copied();
        let current = image
            .and_then(|n| n.attribute((XLINK, "href")))
            .unwrap_or("");
        ui.horizontal(|ui| {
            let label = if image.is_none() {
                "+ Обложка"
            } else if current.is_empty() {
                "Выберите рисунок"
            } else {
                current
            };
            ComboBox::from_id_salt(("cover", i))
                .selected_text(label)
                .width(260.)
                .show_ui(ui, |ui| {
                    if ids.is_empty() {
                        ui.label("Сначала добавьте изображение в книгу.");
                    }
                    for &id in &ids {
                        if ui
                            .selectable_label(current.strip_prefix('#') == Some(id), id)
                            .clicked()
                        {
                            *patch = cover_patch(parent, cover, image, id);
                        }
                    }
                });
            if let Some(n) = image {
                arrows(ui, &images, i, patch);
                if ui
                    .small_button("Убрать")
                    .on_hover_text("Оставить файл в книге")
                    .clicked()
                {
                    *patch = remove_cover(cover.unwrap(), n);
                }
            }
        });
        if image.is_some() && !ids.iter().any(|id| Some(*id) == current.strip_prefix('#')) {
            ui.colored_label(ui.visuals().warn_fg_color, "Изображение не найдено в книге");
        }
    }
}
fn genres() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../assets/genres-ru.tsv")
        .lines()
        .filter_map(|row| row.split_once('\t'))
}
fn choices(ui: &mut Ui, key: &str, current: &str) -> Option<String> {
    let mut result = None;
    ComboBox::from_id_salt("choices")
        .selected_text(if key == "genre" {
            "Справочник жанров"
        } else {
            "Выбрать язык"
        })
        .width(210.)
        .show_ui(ui, |ui| {
            if key == "genre" {
                let id = ui.id().with("filter");
                let mut query = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
                if ui
                    .add(TextEdit::singleline(&mut query).hint_text("Название или код жанра"))
                    .changed()
                {
                    ui.data_mut(|d| d.insert_temp(id, query.clone()));
                }
                let filter = query.trim().to_lowercase();
                for (code, name) in genres().filter(|(code, name)| {
                    code.contains(&filter) || name.to_lowercase().contains(&filter)
                }) {
                    if ui
                        .selectable_label(current == code, format!("{name} ({code})"))
                        .clicked()
                    {
                        result = Some(code.to_owned());
                        ui.data_mut(|d| d.remove::<String>(id));
                    }
                }
            } else {
                for (code, name) in [
                    ("ru", "Русский"),
                    ("en", "Английский"),
                    ("be", "Белорусский"),
                    ("uk", "Украинский"),
                    ("de", "Немецкий"),
                    ("fr", "Французский"),
                    ("es", "Испанский"),
                    ("it", "Итальянский"),
                    ("pl", "Польский"),
                    ("pt", "Португальский"),
                    ("zh", "Китайский"),
                    ("ja", "Японский"),
                    ("la", "Латинский"),
                ] {
                    if ui
                        .selectable_label(current == code, format!("{name} ({code})"))
                        .clicked()
                    {
                        result = Some(code.into());
                    }
                }
            }
        });
    result
}
fn form(ui: &mut Ui, parent: Node, order: &[(&str, &str)], patch: &mut Patch) {
    for &(key, label) in order {
        let nodes: Vec<_> = parent.children().filter(|n| n.has_tag_name(key)).collect();
        let person = matches!(key, "author" | "translator")
            || key == "publisher" && parent.has_tag_name("document-info");
        let repeats = person
            || matches!(
                key,
                "genre" | "sequence" | "home-page" | "email" | "src-url"
            );
        ui.push_id(key, |ui| {
            if key == "coverpage" {
                covers_ui(ui, parent, nodes.first().copied(), patch);
                return;
            }
            for (i, &n) in nodes.iter().enumerate() {
                ui.push_id(i, |ui| {
                    if person
                        || matches!(key, "sequence" | "annotation" | "history")
                        || nodes.len() > 1
                    {
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.strong(format!("{label} {}", i + 1));
                            arrows(ui, &nodes, i, patch);
                        });
                    }
                    if person {
                        form(ui, n, PERSON, patch);
                    } else if key == "sequence" {
                        attribute(ui, n, "name", "Название", patch);
                        attribute(ui, n, "number", "Номер", patch);
                        if n.ancestors().take(32).count() < 32 {
                            ui.indent("nested", |ui| {
                                form(ui, n, &[("sequence", "Вложенная серия")], patch)
                            });
                        } else {
                            ui.label("Более глубокие серии доступны в XML");
                        }
                    } else if matches!(key, "annotation" | "history") {
                        for (j, p) in n.descendants().filter(|a| a.has_tag_name("p")).enumerate() {
                            simple(ui, p, &format!("Абзац {}", j + 1), patch);
                        }
                        if ui.small_button("+ Абзац").clicked() {
                            let p = prefix(n);
                            *patch = append(n, format!("<{p}p></{p}p>"));
                        }
                    } else {
                        simple(ui, n, label, patch);
                        if matches!(key, "genre" | "lang" | "src-lang") {
                            if let Some(v) = choices(ui, key, n.text().unwrap_or("")) {
                                *patch = if let Some(c) = n.first_child().filter(|c| c.is_text()) {
                                    Some((c.range(), esc(&v)))
                                } else {
                                    append(n, esc(&v))
                                };
                            }
                        }
                        if key == "date" {
                            attribute(ui, n, "value", "ГГГГ-ММ-ДД", patch);
                        }
                        if key == "genre" {
                            attribute(ui, n, "match", "Соответствие, %", patch);
                        }
                    }
                    if repeats
                        && (!(key == "author" || key == "genre") || nodes.len() > 1)
                        && ui.small_button(format!("− {label}")).clicked()
                    {
                        *patch = Some((n.range(), String::new()));
                    }
                });
            }
            if nodes.is_empty()
                && !repeats
                && !matches!(key, "annotation" | "history" | "coverpage")
            {
                ui.push_id(0usize, |ui| {
                    let mut v = String::new();
                    if field(ui, label, &mut v) {
                        *patch = insert(parent, order, key, esc(&v));
                    }
                    if matches!(key, "lang" | "src-lang") {
                        if let Some(v) = choices(ui, key, "") {
                            *patch = insert(parent, order, key, v);
                        }
                    }
                });
            } else if (repeats || nodes.is_empty())
                && ui.small_button(format!("+ {label}")).clicked()
            {
                let p = prefix(parent);
                let body = if person {
                    format!("<{p}first-name/><{p}last-name/>")
                } else if matches!(key, "annotation" | "history") {
                    format!("<{p}p/>")
                } else if key == "genre" {
                    "other".into()
                } else {
                    String::new()
                };
                *patch = insert(parent, order, key, body);
            }
        });
    }
}
impl Editor {
    pub fn metadata(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading("Данные документа");
            ui.weak("FictionBook 2 · описание и служебные поля");
        });
        ui.horizontal_wrapped(|ui| {
            for (i, label) in [
                "О книге",
                "Об оригинале",
                "О документе",
                "Об издании",
                "Дополнительно",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.meta_tab, i, *label);
            }
        });
        ui.separator();
        let mut patch = None;
        let Ok(d) = roxmltree::Document::parse(&self.xml) else {
            return;
        };
        let Some(desc) = d
            .root_element()
            .children()
            .find(|n| n.has_tag_name("description"))
        else {
            ui.label("Отсутствует description. Добавьте блок в XML.");
            return;
        };
        let groups = [
            ("title-info", "Книга"),
            ("src-title-info", "Оригинал"),
            ("document-info", "Документ"),
            ("publish-info", "Издание"),
            ("custom-info", "Дополнительно"),
        ];
        let key = groups[self.meta_tab].0;
        ui.push_id(("metadata",self.meta_tab),|ui|{
            if self.meta_tab==4{
                for n in desc.children().filter(|n|n.has_tag_name("custom-info")){
                    attribute(ui,n,"info-type","Тип",&mut patch);simple(ui,n,"Значение",&mut patch);
                    if ui.small_button("Удалить поле").clicked(){patch=Some((n.range(),String::new()));}
                }
                if ui.button("+ Поле").clicked(){let p=prefix(desc);patch=append(desc,format!("<{p}custom-info info-type=\"note\"/>"));}
            }else if let Some(group)=desc.children().find(|n|n.has_tag_name(key)){
                form(ui,group,match self.meta_tab{0|1=>TITLE,2=>DOC,_=>PUB},&mut patch);
            }else if ui.button(format!("Добавить раздел «{}»",groups[self.meta_tab].1)).clicked(){
                let p=prefix(desc);
                let body=if self.meta_tab<=1{format!("<{p}genre>prose</{p}genre><{p}author><{p}nickname/></{p}author><{p}book-title/><{p}lang>ru</{p}lang>")}else{String::new()};
                patch=insert(desc,&groups,key,body);
            }
        });
        if self.meta_tab <= 1 {
            for (_, cover) in self.covers.iter().filter(|(tab, _)| *tab == self.meta_tab) {
                self.extra.picture(ui, &self.xml, cover);
            }
        }
        if let Some((r, value)) = patch {
            let mut xml = self.xml.clone();
            xml.replace_range(r, &value);
            self.message = self.commit(xml).err().unwrap_or_default();
        }
    }
}

#[test]
fn title_fields() {
    let mut xml = include_str!("../Макет.fb2").to_string();
    let d = roxmltree::Document::parse(&xml).unwrap();
    let ti = d
        .descendants()
        .find(|c| c.has_tag_name("title-info"))
        .unwrap();
    let (r, s) = insert(ti, TITLE, "keywords", esc("Слово & фраза")).unwrap();
    xml.replace_range(r, &s);
    assert!(xml.contains("<keywords>Слово &amp; фраза</keywords><lang>"));
    check::validate(&xml).unwrap();
    let mut ed = Editor {
        blocks: parse(&xml).unwrap(),
        xml,
        ..Default::default()
    };
    let ctx = Context::default();
    for tab in 0..5 {
        ed.meta_tab = tab;
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| ed.metadata(ui));
        });
    }
}

// Split only the edited paragraph, keeping inline spans on their respective sides.
fn paragraphs(r: &Rich) -> String {
    if !r.text.contains('\n') {
        return r.xml();
    }
    let mut start = 0;
    let mut out = String::new();
    for line in r.text.split('\n') {
        let end = start + line.len();
        let mut part = r.clone();
        if start > 0 {
            part.set("id", "");
        }
        part.text = line.into();
        part.marks.retain_mut(|m| {
            if m.span.is_empty() {
                if !(start..=end).contains(&m.span.start) {
                    return false;
                }
            } else if m.span.end <= start || m.span.start >= end || line.is_empty() {
                return false;
            }
            m.span = m.span.start.max(start) - start..m.span.end.min(end) - start;
            true
        });
        out.push_str(&part.xml());
        start = end + 1;
    }
    out
}

impl Editor {
    pub fn page_fields(&mut self, ui: &mut Ui) {
        // Only parse the header on repaint. Binary payloads can be very large.
        if self.description_end.map(|p| p.0) != Some(self.version) {
            let Ok(d) = roxmltree::Document::parse(&self.xml) else {
                return;
            };
            let Some(desc) = d
                .root_element()
                .children()
                .find(|n| n.has_tag_name("description"))
            else {
                return;
            };
            self.description_end = Some((self.version, desc.range().end));
        }
        let Some(header) = self.xml.get(..self.description_end.unwrap().1) else {
            return;
        };
        let Some(root) = self
            .xml
            .rsplit_once("</")
            .and_then(|(_, end)| end.split('>').next())
        else {
            return;
        };
        let xml = format!("{header}</{root}>");
        let Ok(d) = roxmltree::Document::parse(&xml) else {
            return;
        };
        let Some(desc) = d
            .root_element()
            .children()
            .find(|n| n.has_tag_name("description"))
        else {
            return;
        };
        let mut patch = None;
        let mut focus_next = None;
        for (group, key, label, order) in [
            ("title-info", "annotation", "Аннотация", TITLE),
            ("document-info", "history", "История", DOC),
        ] {
            let Some(parent) = desc.children().find(|n| n.has_tag_name(group)) else {
                continue;
            };
            let section = parent.children().find(|n| n.has_tag_name(key));
            let nodes = section
                .into_iter()
                .flat_map(|n| n.descendants())
                .filter(|n| n.has_tag_name("p") || n.has_tag_name("empty-line"))
                .collect::<Vec<_>>();
            let scale =
                (100 + self.zoom.clamp(-50, 200)) as f32 / 100. * self.prefs.size as f32 / 12.;
            let history = key == "history";
            let fill = if history {
                Color32::TRANSPARENT
            } else if ui.visuals().dark_mode {
                Color32::from_gray(41)
            } else {
                Color32::from_gray(248)
            };
            let color = self.prefs.guide(if history { 12 } else { 11 });
            let frame = Frame::new()
                .fill(fill)
                .inner_margin(Margin::symmetric(10, 3))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    let prefix = prefix(section.unwrap_or(parent));
                    for j in 0..nodes.len().max(1) {
                        let node = nodes.get(j).copied();
                        let mut r = node.map(|n| Rich::read(n, &xml)).unwrap_or_else(|| Rich {
                            open: format!("<{prefix}p>"),
                            close: format!("</{prefix}p>"),
                            prefix: prefix.clone(),
                            ..Default::default()
                        });
                        let id = Id::new(("description-paragraph", key, j));
                        let mut selection = book::Selection::default();
                        let response = book::edit(
                            ui,
                            &mut r,
                            id,
                            label,
                            scale,
                            &mut selection,
                            usize::MAX,
                            None,
                        );
                        if response.changed() {
                            if node.is_some_and(|n| n.has_tag_name("empty-line")) {
                                r.rename("p");
                            }
                            let body = paragraphs(&r);
                            if r.text.contains('\n') {
                                let before =
                                    &r.text[..r.text.floor_char_boundary(selection.range.end)];
                                let count = before.matches('\n').count();
                                let at = before.rsplit('\n').next().unwrap_or("").chars().count();
                                let next = Id::new(("description-paragraph", key, j + count));
                                let mut state = text_edit::TextEditState::default();
                                state.cursor.set_char_range(Some(text::CCursorRange::one(
                                    text::CCursor::new(at),
                                )));
                                focus_next = Some((state, next));
                            }
                            patch = if let Some(n) = node {
                                Some((n.range(), body))
                            } else if let Some(n) = section {
                                append(n, body)
                            } else {
                                insert(parent, order, key, body)
                            };
                        }
                    }
                })
                .response;
            let rect = frame.rect;
            let width = self.prefs.thickness as f32;
            ui.painter().vline(
                rect.left() + width / 2.,
                rect.y_range(),
                Stroke::new(width, color),
            );
            if self.prefs.block_labels {
                ui.painter().text(
                    rect.left_top() + vec2(4., 0.),
                    Align2::LEFT_TOP,
                    label,
                    FontId::proportional(9.),
                    ui.visuals().weak_text_color(),
                );
            }
            frame.on_hover_text(label);
            ui.add_space(5. * scale);
        }
        if let Some((range, value)) = patch {
            sync(&mut self.xml, &mut self.blocks);
            let mut xml = self.xml.clone();
            xml.replace_range(range, &value);
            let sel = self.sel.clone();
            self.message = self.commit(xml).err().unwrap_or_default();
            self.sel = sel;
            if self.message.is_empty() {
                if let Some((state, next)) = focus_next {
                    state.store(ui.ctx(), next);
                    ui.memory_mut(|m| m.request_focus(next));
                    ui.ctx().request_repaint();
                }
            }
        }
    }
}

#[test]
fn edit_header_without_losing_body() {
    let mut e = Editor::default();
    e.new_book();
    e.blocks[1].rich.insert_text("Тело книги", 0);
    let ctx = Context::default();
    book::fonts(&ctx);
    for frame in 0..5 {
        let mut raw = RawInput::default();
        let pos = pos2(185., 18.);
        if frame == 1 || frame == 2 {
            raw.events.push(Event::PointerMoved(pos));
            raw.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: frame == 1,
                modifiers: Modifiers::NONE,
            });
        }
        if frame >= 3 {
            raw.events.push(Event::Text(if frame == 3 {
                "А & ".into()
            } else {
                "Б".into()
            }));
        }
        let _ = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| e.page_fields(ui));
        });
    }
    assert!(e.xml.contains("<annotation><p>А &amp; Б</p></annotation>"));
    assert!(e.xml.contains("<p>Тело книги</p>"));
}

#[test]
fn history_enter_keeps_markup_and_id() {
    let mut e = Editor::default();
    e.new_book();
    let ctx = Context::default();
    book::fonts(&ctx);
    let unchanged = e.xml.clone();
    let id = Id::new(("description-paragraph", "history", 0usize));
    for frame in 0..4 {
        let mut raw = RawInput::default();
        match frame {
            1 => {
                ctx.memory_mut(|m| m.request_focus(id));
                raw.events.push(Event::Text("Версия".into()));
            }
            2 => raw.events.push(Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }),
            3 => raw.events.push(Event::Text("Правка".into())),
            _ => {}
        }
        let _ = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| e.page_fields(ui));
        });
        if frame == 0 {
            assert_eq!(e.xml, unchanged);
        }
    }
    assert!(
        e.xml
            .contains("<history><p>Версия</p><p>Правка</p></history>"),
        "{}",
        e.xml
    );
    let text = "<p id='a'><strong>До\nПосле</strong></p>";
    let doc = roxmltree::Document::parse(text).unwrap();
    let result = paragraphs(&Rich::read(doc.root_element(), text));
    assert_eq!(result.matches("id=").count(), 1);
    assert_eq!(result.matches("<strong>").count(), 2);
}

#[test]
fn separate_covers_and_authors() {
    let mut e = Editor::default();
    e.new_book();
    let mut xml=e.xml.replace("<book-title>", "<!--между--><author><nickname>Иван</nickname><email>mail@example.org</email></author><book-title>")
        .replace("<document-info>",r##"<src-title-info><genre>other</genre><author><nickname>A</nickname></author><book-title>B</book-title><coverpage><image l:href="#orig"/></coverpage><lang>en</lang></src-title-info><document-info>"##)
        .replace("</FictionBook>",r#"<binary id="orig" content-type="image/png">AQ==</binary><binary id="main" content-type="image/png">Ag==</binary></FictionBook>"#);
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let title = doc
        .descendants()
        .find(|n| n.has_tag_name("title-info"))
        .unwrap();
    let authors: Vec<_> = title
        .children()
        .filter(|n| n.has_tag_name("author"))
        .collect();
    let (r, s) = swap(authors[0], authors[1]).unwrap();
    xml.replace_range(r, &s);
    assert!(xml.contains("</email></author><!--между--><author><first-name/>"));
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let title = doc
        .descendants()
        .find(|n| n.has_tag_name("title-info"))
        .unwrap();
    let (r, s) = cover_patch(title, None, None, "main").unwrap();
    let before = xml.clone();
    xml.replace_range(r, &s);
    check::validate(&xml).unwrap();
    assert_eq!(
        extras::covers(&xml),
        vec![(0, "#main".into()), (1, "#orig".into())]
    );
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let cover = doc
        .descendants()
        .find(|n| n.has_tag_name("coverpage"))
        .unwrap();
    let (r, s) = remove_cover(cover, cover.first_element_child().unwrap()).unwrap();
    xml.replace_range(r, &s);
    assert_eq!(xml, before);
}

#[test]
fn metadata_nested_series_and_cover_repair() {
    let mut xml=r#"<f:title-info xmlns:f="urn:test"><f:coverpage><f:image alt="A"/></f:coverpage><f:sequence name="B"/></f:title-info>"#.to_string();
    let d = roxmltree::Document::parse(&xml).unwrap();
    let parent = d.root_element();
    let (r, s) = insert(
        parent.last_element_child().unwrap(),
        TITLE,
        "sequence",
        String::new(),
    )
    .unwrap();
    xml.replace_range(r, &s);
    assert!(xml.contains(r#"<f:sequence name="B"><f:sequence name=""/></f:sequence>"#));
    let d = roxmltree::Document::parse(&xml).unwrap();
    let image = d.descendants().find(|n| n.has_tag_name("image")).unwrap();
    let (r, s) = cover_patch(d.root_element(), image.parent_element(), Some(image), "a&b").unwrap();
    xml.replace_range(r, &s);
    let d = roxmltree::Document::parse(&xml).unwrap();
    let image = d.descendants().find(|n| n.has_tag_name("image")).unwrap();
    assert_eq!(image.attribute((XLINK, "href")), Some("#a&b"));
    assert_eq!(image.attribute("alt"), Some("A"));
}

#[test]
fn genre_dictionary_matches_schema() {
    let doc = roxmltree::Document::parse(include_str!("../schema/FictionBookGenres.xsd")).unwrap();
    let mut schema: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("enumeration"))
        .filter_map(|n| n.attribute("value"))
        .collect();
    let mut codes: Vec<_> = genres()
        .map(|(code, name)| {
            assert!(!name.trim().is_empty());
            code
        })
        .collect();
    codes.sort_unstable();
    schema.sort_unstable();
    assert_eq!(codes, schema);
}

#[test]
fn reorder_with_mouse_and_keyboard() {
    let d = roxmltree::Document::parse("<a><genre>sf</genre><genre>other</genre></a>").unwrap();
    let nodes: Vec<_> = d.root_element().children().collect();
    let ctx = Context::default();
    let frame = |events: Vec<Event>| {
        let mut patch = None;
        let mut pos = Pos2::ZERO;
        let _ = ctx.run(
            RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    pos = ui
                        .horizontal(|ui| arrows(ui, &nodes, 1, &mut patch))
                        .response
                        .rect
                        .left_center()
                        + vec2(6., 0.);
                });
            },
        );
        (pos, patch)
    };
    let (pos, _) = frame(vec![]);
    let click = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(vec![Event::PointerMoved(pos), click(true)]);
    let expected = swap(nodes[0], nodes[1]);
    assert_eq!(frame(vec![click(false)]).1, expected);
    let key = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    frame(vec![Event::PointerGone, key(Key::Tab)]);
    frame(vec![]);
    assert_eq!(frame(vec![key(Key::Enter)]).1, expected);
}
