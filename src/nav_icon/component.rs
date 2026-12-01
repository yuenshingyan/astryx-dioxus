//! Circular navigation mark from the pinned Astryx NavIcon.

use dioxus::core::AttributeValue;
use dioxus::prelude::*;

/// Centers caller-provided artwork on a circular accent surface.
///
/// The container adds no semantics; the artwork owns its accessible name or
/// decorative status.
#[component]
pub fn NavIcon(
    /// Artwork to display in the circle.
    icon: Element,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline declarations on the root.
    #[props(default)]
    style: Option<String>,
    /// Native attributes on the root span, including mount events. Raw class
    /// and style strings are appended to the corresponding props.
    #[props(extends = span, extends = GlobalAttributes)]
    mut attributes: Vec<Attribute>,
) -> Element {
    let mut root_class = String::from("astryx-nav-icon");
    append_class(&mut root_class, &class);
    let mut root_style = style;

    // Separate RSX attribute slots can emit duplicate attributes in SSR and
    // replace each other in the DOM. Keep the theming target on the root.
    attributes.retain(|attribute| match (attribute.namespace, attribute.name) {
        (None, "class") => {
            if let AttributeValue::Text(value) = &attribute.value {
                append_class(&mut root_class, value);
            }
            false
        }
        (None, "style") => {
            if let AttributeValue::Text(value) = &attribute.value {
                append_style(&mut root_style, value);
            }
            false
        }
        _ => true,
    });

    rsx! { span { class: root_class, style: root_style, ..attributes, {icon} } }
}

fn append_class(class: &mut String, value: &str) {
    if !value.is_empty() {
        class.push(' ');
        class.push_str(value);
    }
}

fn append_style(style: &mut Option<String>, value: &str) {
    if !value.is_empty() {
        let style = style.get_or_insert_with(String::new);
        if !style.is_empty() && !style.trim_end().ends_with(';') {
            style.push(';');
        }
        style.push_str(value);
    }
}
