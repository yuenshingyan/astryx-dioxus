//! Native metadata term/value pair adapted from Astryx MetadataListItem.tsx.

use dioxus::core::AttributeValue;
use std::borrow::Cow;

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
    /// CSS properties here are composed before the explicit `style` prop.
    /// Supply `onmounted` here to receive the actual mounted element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let is_stacked = try_consume_context::<MetadataListContext>()
        .and_then(|ctx| (ctx.is_stacked)())
        .unwrap_or_default();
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
                // Dioxus renders CSS properties in the style namespace as a
                // separate style attribute in SSR. Compose them here so both
                // renderers receive one declaration list in the same order.
                (Some("style"), property, value) => {
                    append_css_property(&mut inline_css, property, value);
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

fn append_css_property(css: &mut String, property: &str, value: &AttributeValue) {
    let value = match value {
        AttributeValue::Text(value) if !value.is_empty() => Cow::Borrowed(value.as_str()),
        AttributeValue::Int(value) => Cow::Owned(value.to_string()),
        AttributeValue::Float(value) if value.is_finite() => Cow::Owned(value.to_string()),
        _ => return,
    };
    css.push_str(property);
    css.push(':');
    css.push_str(&value);
    css.push(';');
}
