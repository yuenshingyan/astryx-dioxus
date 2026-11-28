//! Native metadata term/value pair adapted from Astryx MetadataListItem.tsx.

use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use super::metadata_list_context::MetadataListContext;
use crate::utils::is_renderable::is_renderable;

/// A labeled value inside a description list. Its parent controls stacking.
#[component]
pub fn MetadataListItem(
    /// Visible term for the value.
    label: String,
    /// Value associated with the term; may contain links or other rich content.
    children: Element,
    /// Caller-owned artwork before the term.
    #[props(default)]
    icon: Option<Element>,
    /// Test ID for the stacked wrapper, or prefix for the inline label and value IDs.
    #[props(default)]
    test_id: Option<String>,
    /// Classes on the stacked wrapper or inline term.
    #[props(default)]
    class: String,
    /// Inline CSS on the stacked wrapper or inline term.
    #[props(default)]
    style: String,
    /// Attributes and events on the stacked wrapper or inline term.
    /// Supply `onmounted` here to receive the actual mounted element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let is_stacked =
        try_consume_context::<MetadataListContext>().is_some_and(|ctx| (ctx.is_stacked)());
    let mut test_id = test_id;
    let mut extra_classes = String::new();
    let mut inline_css = String::new();
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter_map(|attr| {
            // Route raw root styling through the same attributes as the
            // dedicated props, rather than writing duplicate DOM attributes.
            match (attr.namespace, attr.name, &attr.value) {
                (None, "data-testid", AttributeValue::Text(value)) => test_id = Some(value.clone()),
                (None, "class", AttributeValue::Text(value)) if !value.is_empty() => {
                    extra_classes.push_str(value);
                    extra_classes.push(' ');
                }
                (None, "style", AttributeValue::Text(value)) if !value.is_empty() => {
                    inline_css.push_str(value);
                    inline_css.push(';');
                }
                (None, "data-testid" | "class" | "style", _) => {}
                _ => return Some(attr),
            }
            None
        })
        .collect();
    extra_classes.push_str(&class);
    // Keep the explicit style prop last so it retains precedence.
    inline_css.push_str(&style);
    let style = (!inline_css.is_empty()).then_some(inline_css);
    let term = rsx! {
        if let Some(icon) = icon.filter(is_renderable) {
            span { class: "astryx-metadata-list-item__icon", {icon} }
        }
        {label}
    };
    if is_stacked {
        return rsx! {
            div { class: "astryx-metadata-list-item astryx-metadata-list-item--stacked {extra_classes}",
                style, "data-testid": test_id, ..attributes,
                dt { class: "astryx-metadata-list-item__label", {term} }
                dd { class: "astryx-metadata-list-item__value", {children} }
            }
        };
    }
    let label_id = test_id
        .as_ref()
        .filter(|id| !id.is_empty())
        .map(|id| format!("{id}-label"));
    let value_id = test_id
        .filter(|id| !id.is_empty())
        .map(|id| format!("{id}-value"));
    rsx! {
        dt { class: "astryx-metadata-list-item astryx-metadata-list-item__label {extra_classes}",
            style, "data-testid": label_id, ..attributes,
            {term}
        }
        dd { class: "astryx-metadata-list-item__value", "data-testid": value_id, {children} }
    }
}
