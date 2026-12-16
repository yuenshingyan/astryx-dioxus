use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::radio_list_context::RadioListContext;
use super::radio_list_reason_context::RadioListReasonContext;
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::utils::is_renderable::is_renderable;
use crate::{IndicatorSize, Item, ItemAlign, ItemLabel, RadioIndicator, RadioIndicatorState};

/// A native radio option for a controlled RadioList.
#[component]
pub fn RadioListItem(
    /// Value submitted and reported to the enclosing group.
    value: String,
    /// Visible text or rich content that names the radio by default.
    #[props(into)]
    label: ItemLabel,
    /// Names the native radio for a textless label or extends its visible words.
    /// This takes precedence over the `aria-label` attribute when both are supplied.
    #[props(default)]
    accessible_label: Option<String>,
    /// Supporting content. Nested links and buttons retain their own actions.
    #[props(default)]
    description: Option<ItemLabel>,
    /// Content before the radio circle.
    #[props(default)]
    start_content: Option<Element>,
    /// Content after the label and description.
    #[props(default)]
    end_content: Option<Element>,
    #[props(default)] align: ItemAlign,
    #[props(default)] is_disabled: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let settings = try_consume_context::<RadioListContext>()
        .and_then(|context| (context.0)())
        .ok_or_else(|| std::io::Error::other("RadioListItem requires a RadioList ancestor"))?;
    let id = use_hook(|| format!("astryx-radio-list-item-{}", current_scope_id().0));
    let label_id = format!("{id}-label");
    let description_id = format!("{id}-desc");
    let accessible_label = accessible_label
        .filter(|label| !label.trim().is_empty())
        .or_else(|| {
            attributes
                .iter()
                .find_map(|attribute| match &attribute.value {
                    AttributeValue::Text(text)
                        if attribute.name == "aria-label" && !text.trim().is_empty() =>
                    {
                        Some(text.clone())
                    }
                    _ => None,
                })
        });
    let labelled_by = accessible_label.is_none().then(|| label_id.clone());
    let label = match label {
        ItemLabel::Text(text) => rsx! { "{text}" },
        ItemLabel::Rich(content) => content,
    };
    let description = description.and_then(|description| match description {
        ItemLabel::Text(text) if !text.is_empty() => Some(rsx! { "{text}" }),
        ItemLabel::Rich(content) if is_renderable(&content) => Some(content),
        _ => None,
    });
    let group_reason =
        try_consume_context::<RadioListReasonContext>().and_then(|reason| (reason.0)());
    let keeps_focus = group_reason.is_some() && !is_disabled;
    let described_by = match (description.is_some(), group_reason) {
        (true, Some(reason)) => Some(format!("{description_id} {reason}")),
        (true, None) => Some(description_id.clone()),
        (false, reason) => reason,
    };
    let description =
        description.map(|content| ItemLabel::Rich(rsx! { span { id: description_id, {content} } }));
    let is_checked = settings.value.as_deref() == Some(value.as_str());
    let is_disabled = is_disabled || settings.is_disabled;
    let state = if is_checked {
        RadioIndicatorState::Checked
    } else {
        RadioIndicatorState::Unchecked
    };
    let size = settings.size;
    let size_name = if size == IndicatorSize::Small {
        "sm"
    } else {
        "md"
    };
    let requested = value.clone();
    let mount_id = id.clone();
    let mut delegation = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *delegation.peek() {
            let _ = eval.send(());
        }
    });
    let mut attributes = attributes;
    attributes.retain(|attribute| attribute.name != "aria-label");
    for (name, value) in [
        ("data-size", Some(size_name)),
        ("data-selected", is_checked.then_some("selected")),
        ("data-disabled", is_disabled.then_some("disabled")),
        ("data-astryx-indicator-scope", (!is_disabled).then_some("")),
    ] {
        attributes.retain(|attribute| attribute.name != name);
        attributes.push(Attribute::new(
            name,
            value.map_or(AttributeValue::None, |value| {
                AttributeValue::Text(value.into())
            }),
            None,
            false,
        ));
    }
    rsx! {
        Item { class: format!("astryx-radio-list-item {class}"), style, align, attributes, description, end_content,
            label: rsx! { span { id: label_id, {label} } },
            start_content: rsx! {
                {start_content.filter(is_renderable)}
                span { class: "astryx-radio-list-item__control", "data-size": size_name,
                    input { id, r#type: "radio", name: settings.name, value, required: settings.is_required, disabled: is_disabled && !keeps_focus,
                        // Keep the native group name but opt out of form submission when disabled.
                        form: keeps_focus.then_some(""), "aria-disabled": keeps_focus.then_some("true"),
                        "aria-invalid": settings.is_required.then(|| settings.is_invalid.to_string()),
                        onmounted: move |_| {
                            if let Some(eval) = *delegation.peek() { let _ = eval.send(()); }
                            let eval = document::eval(include_str!("delegate_radio_click.js"));
                            let _ = eval.send((mount_id.clone(), INTERACTIVE_SELECTORS));
                            delegation.set(Some(eval));
                        },
                        checked: is_checked, "data-radio-checked": is_checked.to_string(),
                        "aria-label": accessible_label, "aria-labelledby": labelled_by, "aria-describedby": described_by,
                        onclick: move |event| { if !is_disabled && let Some(handler) = onclick { handler.call(event); } },
                        onchange: move |_| {
                            // Native radios change only on the newly selected option.
                            if !is_disabled && let Some(handler) = settings.on_change { handler.call(requested.clone()); }
                        },
                    }
                    RadioIndicator { state, size, is_disabled }
                }
            },
        }
    }
}
