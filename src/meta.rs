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
    let new = format!("<{prefix}{key}>{body}</{prefix}{key}>");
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
        *patch = Some((
            range,
            if value.is_empty() {
                String::new()
            } else {
                format!(" {name}=\"{}\"", esc(&value))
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
        ui.push_id(key,|ui|{
            for (i,&n) in nodes.iter().enumerate(){
                ui.push_id(i,|ui|{
                    if person||matches!(key,"sequence"|"annotation"|"history"|"coverpage"){
                        ui.separator();ui.strong(format!("{label} {}",i+1));
                    }
                    if person{form(ui,n,PERSON,patch);}
                    else if key=="sequence"{attribute(ui,n,"name","Название",patch);attribute(ui,n,"number","Номер",patch);}
                    else if key=="coverpage"{
                        for image in n.children().filter(|c|c.has_tag_name("image")){
                            if let Some(a)=image.attributes().find(|a|a.name()=="href"){
                                let mut v=a.value().to_owned();
                                if field(ui,"ID изображения",&mut v){*patch=Some((a.range_value(),esc(&v)));}
                            }
                        }
                    }else if matches!(key,"annotation"|"history"){
                        for (j,p) in n.descendants().filter(|a|a.has_tag_name("p")).enumerate(){
                            simple(ui,p,&format!("Абзац {}",j+1),patch);
                        }
                        if ui.small_button("+ Абзац").clicked(){let p=prefix(n);*patch=append(n,format!("<{p}p></{p}p>"));}
                    }else{
                        simple(ui,n,label,patch);
                        if key=="date"{attribute(ui,n,"value","ГГГГ-ММ-ДД",patch);}
                        if key=="genre"{attribute(ui,n,"match","Соответствие, %",patch);}
                    }
                    if repeats&&(!(key=="author"||key=="genre")||nodes.len()>1)&&ui.small_button(format!("− {label}")).clicked(){*patch=Some((n.range(),String::new()));}
                });
            }
            if nodes.is_empty()&&!repeats&&!matches!(key,"annotation"|"history"|"coverpage"){
                ui.push_id(0usize,|ui|{let mut v=String::new();if field(ui,label,&mut v){*patch=insert(parent,order,key,esc(&v));}});
            }else if (repeats||nodes.is_empty())&&ui.small_button(format!("+ {label}")).clicked(){
                let p=prefix(parent);
                let body=if person{format!("<{p}first-name/><{p}last-name/>")}else if matches!(key,"annotation"|"history"){format!("<{p}p/>")}else if key=="coverpage"{format!("<{p}image xmlns:l=\"http://www.w3.org/1999/xlink\" l:href=\"#cover.jpg\"/>")}else{String::new()};
                *patch=insert(parent,order,key,body);
            }
        });
    }
}
impl Editor {
    pub fn metadata(&mut self, ui: &mut Ui) {
        ui.heading("Описание книги");
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["Книга", "Оригинал", "Документ", "Издание", "Дополнительно"]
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
            for cover in &self.covers {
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
