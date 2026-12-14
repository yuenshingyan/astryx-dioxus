use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::checkbox_list_context::CheckboxListContext;
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::hooks::use_press_feedback::PRESS_FEEDBACK_CONTROLLER;
use crate::i18n::use_message;
use crate::tooltip::use_tooltip::TOOLTIP_CONTROLLER;
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::utils::is_renderable::is_renderable;
use crate::{
    CheckboxIndicatorState, CheckboxInput, FieldStatusInput, IndicatorSize, InputStatusType,
    ItemAlign, ItemLabel, ListDensity, ListItem,
};

/// A checkbox option in a List or CheckboxList, controlled by the collection or the row caller.
#[component]
pub fn CheckboxListItem(
    #[props(into)] label: ItemLabel,
    /// Replaces the name derived from the visible label. Retain all visible label words.
    #[props(default)]
    accessible_label: Option<String>,
    /// Item identity, required when the parent CheckboxList has a value.
    #[props(default)]
    value: Option<String>,
    #[props(default)] description: Option<ItemLabel>,
    #[props(default)] end_content: Option<Element>,
    #[props(default)] align: ItemAlign,
    /// Checked state in standalone mode; ignored in a controlled collection.
    #[props(default = CheckboxIndicatorState::Unchecked)]
    is_checked: CheckboxIndicatorState,
    /// Receives standalone change requests; ignored in a controlled collection.
    #[props(default)]
    on_check: Option<EventHandler<bool>>,
    #[props(default)] is_disabled: bool,
    /// Shows the checkbox spinner and prevents toggling this item.
    #[props(default)]
    is_loading: bool,
    #[props(default)] is_read_only: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| format!("astryx-checkbox-list-item-{}", current_scope_id().0));
    let context = try_consume_context::<CheckboxListContext>();
    let settings = context.as_ref().map(|context| context.settings.read());
    let selection = settings
        .as_ref()
        .and_then(|settings| settings.value.as_ref());
    let collection = context.filter(|_| selection.is_some());
    let is_disabled = is_disabled
        || settings
            .as_ref()
            .is_some_and(|settings| settings.is_disabled);
    let is_read_only = is_read_only
        || settings
            .as_ref()
            .is_some_and(|settings| settings.is_read_only);
    let status = settings
        .as_ref()
        .filter(|settings| settings.is_invalid)
        .map(|_| FieldStatusInput {
            status_type: InputStatusType::Error,
            message: None,
            message_id: None,
        });
    let size = if settings
        .as_ref()
        .is_some_and(|settings| settings.density == ListDensity::Compact)
    {
        IndicatorSize::Small
    } else {
        IndicatorSize::Medium
    };
    let mut is_busy = is_loading;
    let (is_checked, identity) = match collection {
        Some(context) => {
            let identity = value.ok_or_else(|| {
                std::io::Error::other(
                    "CheckboxListItem requires a value inside a CheckboxList with a value array",
                )
            })?;
            let pending = context.pending.read();
            is_busy |= pending
                .as_ref()
                .is_some_and(|changes| changes.identities.contains(&identity));
            let selection = pending.as_ref().map(|changes| &changes.value).or(selection);
            let state = if selection.is_some_and(|value| value.contains(&identity)) {
                CheckboxIndicatorState::Checked
            } else {
                CheckboxIndicatorState::Unchecked
            };
            (state, Some(identity))
        }
        None => (is_checked, None),
    };
    let on_toggle = use_callback(move |checked| {
        if let Some((context, identity)) = collection.zip(identity.as_ref()) {
            context.on_toggle.call((identity.clone(), checked));
        } else if let Some(handler) = on_check {
            handler.call(checked);
        }
    });
    let on_change = (collection.is_some() || on_check.is_some()).then_some(on_toggle);
    let can_delegate =
        !is_disabled && !is_read_only && !is_busy && (context.is_some() || on_check.is_some());
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let label_id = format!("{id}-label");
    let description_id = format!("{id}-description");
    let accessible_label = accessible_label.or_else(|| {
        attributes.iter().find_map(|attr| match &attr.value {
            AttributeValue::Text(text) if attr.name == "aria-label" => Some(text.clone()),
            _ => None,
        })
    });
    let generic_label = use_message("@astryx.checkboxList.item.checkbox", "Checkbox");
    let (label, input_label, labelled_by) = match label {
        ItemLabel::Text(label) => {
            let input_label = accessible_label.unwrap_or_else(|| label.clone());
            (ItemLabel::Text(label), input_label, None)
        }
        ItemLabel::Rich(content) => match accessible_label {
            Some(name) => (ItemLabel::Rich(content), name, None),
            None => (
                ItemLabel::Rich(rsx! { span { id: label_id.clone(), {content} } }),
                generic_label,
                Some(label_id),
            ),
        },
    };
    let description = description.and_then(|description| match description {
        ItemLabel::Text(text) if !text.is_empty() => Some(rsx! {
            span { id: description_id.clone(), class: "astryx-checkbox-list-item__description", "{text}" }
        }),
        ItemLabel::Rich(content) if is_renderable(&content) => Some(rsx! { span { id: description_id.clone(), {content} } }),
        _ => None,
    });
    let description_id = description.as_ref().map(|_| description_id);
    let reason_id = settings
        .as_ref()
        .and_then(|settings| settings.disabled_reason_id.as_deref());
    let described_by = match (description_id, reason_id) {
        (Some(id), Some(reason)) => Some(format!("{id} {reason}")),
        (id, reason) => id.or_else(|| reason.map(str::to_owned)),
    };
    let description = description.map(ItemLabel::Rich);
    let is_selected =
        is_checked == CheckboxIndicatorState::Checked && !is_disabled && !is_read_only;
    let state_class = if is_disabled {
        "astryx-checkbox-list-item--disabled"
    } else if is_selected {
        "astryx-checkbox-list-item--selected"
    } else {
        ""
    };
    // Theme state follows the fill, not the checkbox's raw value.
    let input_id = format!("{id}-input");
    let mut attributes = attributes;
    attributes.retain(|attribute| attribute.name != "aria-label");
    for (name, value) in [
        (
            "data-astryx-checkbox-list-input",
            context.is_some().then_some(input_id.as_str()),
        ),
        ("data-selected", is_selected.then_some("selected")),
        ("aria-busy", is_busy.then_some("true")),
        (
            "data-astryx-checkbox-delegates",
            can_delegate.then_some("true"),
        ),
    ] {
        attributes.retain(|attribute| attribute.name != name);
        attributes.push(Attribute::new(name, value, None, false));
    }
    let mount_id = input_id.clone();
    rsx! {
        ListItem { label, description, end_content, align, style, attributes,
            class: format!("astryx-checkbox-list-item {state_class} {class}"),
            start_content: rsx! {
                CheckboxInput { id: input_id, label: input_label, labelled_by, described_by, value: is_checked,
                    is_label_hidden: true, is_disabled, is_read_only, is_loading: is_busy, size, status, on_change,
                    onmounted: move |_| {
                        if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                        let eval = document::eval(&format!("{INPUT_STREAM_CONTROLLER}\n{}\n{}\n{}", TOOLTIP_CONTROLLER, PRESS_FEEDBACK_CONTROLLER,
                            include_str!("checkbox_list_item.js")));
                        let _ = eval.send((mount_id.clone(), INTERACTIVE_SELECTORS));
                        controller.set(Some(eval));
                    },
                }
            },
        }
    }
}
