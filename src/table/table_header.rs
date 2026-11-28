use dioxus::core::AttributeValue;
use dioxus::prelude::*;

/// Native table header section. Place it inside a table and pass rows as children.
#[component]
pub fn TableHeader(
    /// Header rows, normally containing column header cells.
    children: Element,
    /// Additional classes on the header section.
    #[props(default)]
    class: String,
    /// Inline declarations on the header section.
    #[props(default)]
    style: Option<String>,
    /// Native attributes and events on the `thead`.
    #[props(extends = thead, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut classes = "astryx-table-header".to_owned();
    append_class(&mut classes, &class);
    let mut style = style;
    // SSR otherwise emits separate attributes for `style` and CSS properties,
    // dropping caller overrides when the browser parses the duplicate attribute.
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter_map(|attr| {
            match (attr.namespace, attr.name) {
                (None, "class") => {
                    if let AttributeValue::Text(value) = attr.value {
                        append_class(&mut classes, &value);
                    }
                }
                (None, "style") => {
                    if let AttributeValue::Text(value) = attr.value {
                        append_style(&mut style, &value);
                    }
                }
                (Some("style"), property) => {
                    let value = match attr.value {
                        AttributeValue::Text(value) => value,
                        AttributeValue::Int(value) => value.to_string(),
                        AttributeValue::Float(value) => value.to_string(),
                        AttributeValue::Bool(value) => value.to_string(),
                        _ => return None,
                    };
                    if !value.trim().is_empty() {
                        append_style(&mut style, &format!("{property}:{value}"));
                    }
                }
                _ => return Some(attr),
            }
            None
        })
        .collect();
    rsx! { thead { class: classes, style, ..attributes, {children} } }
}

fn append_class(classes: &mut String, class: &str) {
    if !class.trim().is_empty() {
        classes.push(' ');
        classes.push_str(class);
    }
}

fn append_style(style: &mut Option<String>, declarations: &str) {
    if declarations.trim().is_empty() {
        return;
    }
    let style = style.get_or_insert_with(String::new);
    let existing = style.trim_end();
    if !existing.is_empty() && !existing.ends_with(';') {
        style.push(';');
    }
    style.push_str(declarations);
}
