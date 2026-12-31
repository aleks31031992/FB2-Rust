use crate::parse;
use boa_engine::{Context as JsContext, Source};
use serde_json::{json, Value};

fn project(xml: &str, n: roxmltree::Node<'_, '_>) -> Value {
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
    for attribute in n.attributes() {
        attrs[if attribute.name() == "name" && name == "body" { "fbname" } else { attribute.name() }] = json!(attribute.value());
    }
    let (open, close) = if let Some(first) = n.first_child() {
        (&xml[n.range().start..first.range().start], &xml[n.last_child().unwrap().range().end..n.range().end])
    } else {
        (raw, "")
    };
    let children = n.children().map(|child| project(xml, child)).collect::<Vec<_>>();
    json!([tag, class, attrs, open, close, children])
}

pub fn execute(xml: &str, script: &str) -> Result<(String, String), String> {
    let document = roxmltree::Document::parse(xml).map_err(|error| error.to_string())?;
    let bodies = document.root_element().children().filter(|node| node.has_tag_name("body")).collect::<Vec<_>>();
    let mut data = vec![];
    let first = bodies.first().ok_or("Нет текста")?.range().start;
    let mut end = first;
    for body in bodies {
        if body.range().start > end {
            data.push(json!(["#text", "", {}, &xml[end..body.range().start], "", ""]));
        }
        data.push(project(xml, body));
        end = body.range().end;
    }
    let mut js = JsContext::default();
    js.runtime_limits_mut().set_loop_iteration_limit(2_000_000);
    js.runtime_limits_mut().set_recursion_limit(256);
    let host = format!("const input={};\n{}", serde_json::to_string(&data).unwrap(), include_str!("fbe.js"));
    let script = regex::Regex::new(r"window\.external\.inflateBlock\(\s*([\w$]+)\s*\)\s*=\s*true\s*;")
        .unwrap()
        .replace_all(script, "window.external.inflateBlock($1);");
    for part in [&host[..], script.as_ref(), "Run();"] {
        js.eval(Source::from_bytes(part)).map_err(|error| error.to_string())?;
    }
    let value = js.eval(Source::from_bytes("JSON.stringify([root.xml(),messages.join('\\n')])"))
        .map_err(|error| error.to_string())?;
    let (body, message): (String, String) = serde_json::from_str(
        &value.as_string().ok_or("Нет результата")?.to_std_string_escaped(),
    ).map_err(|error| error.to_string())?;
    let mut result = xml.to_owned();
    result.replace_range(first..end, &body);
    parse(&result)?;
    Ok((result, message))
}
