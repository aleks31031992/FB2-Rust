use super::*;
const XLINK: &str = "http://www.w3.org/1999/xlink";
pub(super) struct Picker {
    index: usize,
    image: usize,
    version: usize,
    ids: Vec<String>,
    selected: usize,
}

impl Editor {
    pub fn choose_picture(&mut self, index: usize, image: usize) {
        sync(&mut self.xml, &mut self.blocks);
        let Ok(d) = roxmltree::Document::parse(&self.xml) else {
            return;
        };
        let ids: Vec<_> = d
            .root_element()
            .children()
            .filter(|n| {
                n.has_tag_name("binary")
                    && n.attribute("content-type")
                        .is_none_or(|t| t.starts_with("image/"))
            })
            .filter_map(|n| n.attribute("id"))
            .map(|id| format!("#{id}"))
            .collect();
        let selected = ids
            .iter()
            .position(|s| Some(s) == self.blocks[index].images.get(image))
            .unwrap_or(0);
        self.picker = Some(Picker {
            index,
            image,
            version: self.version,
            ids,
            selected,
        });
    }
    fn relink(&mut self, index: usize, image: usize, href: &str) -> Result<(), String> {
        sync(&mut self.xml, &mut self.blocks);
        let d = roxmltree::Document::parse(&self.xml).map_err(|e| e.to_string())?;
        let block = self.blocks.get(index).ok_or("Нет блока рисунка")?;
        let node = d
            .descendants()
            .find(|n| n.is_element() && n.range() == block.range)
            .and_then(|b| {
                b.descendants()
                    .filter(|n| n.has_tag_name("image"))
                    .nth(image)
            })
            .ok_or("Рисунок не найден")?;
        let mut xml = self.xml.clone();
        let value = href
            .replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
            .replace('<', "&lt;");
        if let Some(a) = node.attribute_node((XLINK, "href")) {
            xml.replace_range(a.range_value(), &value);
        } else {
            if let Some(a) = node.attribute_node("href") {
                xml.replace_range(a.range(), "");
            }
            let start = node.range().start + 1;
            let pos = start
                + xml[start..]
                    .find(|c: char| c.is_whitespace() || matches!(c, '/' | '>'))
                    .ok_or("Ошибка тега image")?;
            let mut prefix = "imgref".to_string();
            while node.lookup_namespace_uri(Some(&prefix)).is_some() {
                prefix.push('x');
            }
            xml.insert_str(
                pos,
                &format!(r#" xmlns:{prefix}="{XLINK}" {prefix}:href="{value}""#),
            );
        }
        self.commit(xml)?;
        self.sel.index = index;
        self.extra.cache.clear();
        Ok(())
    }
    pub fn picture_picker(&mut self, ctx: &Context) {
        let Some(mut p) = self.picker.take() else {
            return;
        };
        if p.version != self.version || self.code || self.description {
            return;
        }
        let Some(link) = self
            .blocks
            .get(p.index)
            .and_then(|b| b.images.get(p.image))
            .cloned()
        else {
            return;
        };
        let mut open = true;
        let mut apply = false;
        let mut disk = false;
        Window::new("Свойства рисунка")
            .default_width(430.)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(format!("Текущая ссылка  {link}"));
                if p.ids.is_empty() {
                    ui.label("В книге нет вложенных изображений.");
                } else {
                    ScrollArea::vertical().max_height(125.).show(ui, |ui| {
                        for (i, id) in p.ids.iter().enumerate() {
                            ui.selectable_value(&mut p.selected, i, id);
                        }
                    });
                    self.extra.picture(ui, &self.xml, &p.ids[p.selected]);
                    apply = ui
                        .add_sized([210., 32.], Button::new("Использовать в тексте"))
                        .clicked();
                }
                if link.starts_with('#') && link.len() > 1 && !p.ids.contains(&link) {
                    disk = ui.button("Загрузить с диска…").clicked();
                }
            });
        let result = if apply {
            self.relink(p.index, p.image, &p.ids[p.selected])
        } else if disk {
            self.add_image(7, Some(&link))
        } else {
            if open {
                self.picker = Some(p);
            }
            return;
        };
        if let Err(e) = result {
            self.message = e;
        }
    }
}

#[test]
fn choose_embedded_without_href() {
    let mut e = Editor::default();
    e.new_book();
    e.xml = e
        .xml
        .replace("<p></p>", r##"<image alt="test"/><image l:href="#old"/>"##)
        .replace(
            "</FictionBook>",
            r#"<binary id="a.png" content-type="image/png">YQ==</binary></FictionBook>"#,
        );
    e.blocks = parse(&e.xml).unwrap();
    e.choose_picture(1, 0);
    assert_eq!(e.picker.take().unwrap().ids, ["#a.png"]);
    e.relink(1, 0, "#a.png").unwrap();
    assert_eq!(e.blocks[1].images, ["#a.png"]);
    assert_eq!(e.blocks[2].images, ["#old"]);
    e.relink(2, 0, "#a.png").unwrap();
    assert_eq!(e.blocks[2].images, ["#a.png"]);
    assert_eq!(e.xml.matches("<binary").count(), 1);
}
