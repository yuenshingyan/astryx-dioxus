use std::future::Future;
use std::pin::Pin;

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;

use super::checkbox_list_context::{CheckboxListSettings, use_checkbox_list_context};
use crate::{Field, FieldStatusInput, FieldStatusPlacement, List, ListDensity, SizeValue};

/// Async work for a proposed collection selection.
pub type CheckboxListChangeAction = Callback<Vec<String>, Pin<Box<dyn Future<Output = ()>>>>;

/// A named checkbox group with standalone rows or a controlled collection.
#[component]
pub fn CheckboxList(
    label: String,
    /// List rows containing checkbox controls.
    children: Element,
    /// Selected item identities. Even an empty vector enables collection mode.
    #[props(default)]
    value: Option<Vec<String>>,
    /// Receives the full proposed selection in collection mode.
    #[props(default)]
    on_change: Option<EventHandler<Vec<String>>>,
    /// Shows the proposed selection and marks the toggled item busy while work is pending.
    #[props(default)]
    change_action: Option<CheckboxListChangeAction>,
    #[props(default)] description: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] density: ListDensity,
    #[props(default)] has_dividers: bool,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    /// Native attributes for the group, not its enclosing field.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    use_checkbox_list_context(CheckboxListSettings {
        value,
        on_change,
        change_action,
    });
    let id = use_hook(|| format!("astryx-checkbox-list-{}", current_scope_id().0));
    let label_id = format!("{id}-label");
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-desc"));
    let status = status.map(|mut status| {
        if status
            .message
            .as_ref()
            .is_some_and(|message| !message.is_empty())
        {
            // A message has one ID; whitespace would split its ARIA reference.
            status.message_id = Some(
                status
                    .message_id
                    .filter(|id| !id.is_empty() && !id.contains(char::is_whitespace))
                    .unwrap_or_else(|| format!("{id}-status")),
            );
        } else {
            status.message_id = None;
        }
        status
    });
    let labelled_by = join_ids([
        Some(label_id.as_str()),
        attribute_text(&attributes, "aria-labelledby"),
    ]);
    let described_by = join_ids([
        attribute_text(&attributes, "aria-describedby"),
        description_id.as_deref(),
        status
            .as_ref()
            .and_then(|status| status.message_id.as_deref()),
    ]);
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class" | "style" | "role" | "aria-labelledby" | "aria-describedby"
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        Field { label, input_id: id, label_id, is_group_label: true, is_label_hidden, is_optional,
            description, description_id, status, status_variant: FieldStatusPlacement::Detached,
            width, class: format!("astryx-checkbox-list {class}"), style,
            div { class: "astryx-checkbox-list__group", role: "group", "aria-labelledby": labelled_by,
                "aria-describedby": described_by, ..attributes,
                List { density, has_dividers, {children} }
            }
        }
    }
}

fn attribute_text<'a>(attributes: &'a [Attribute], name: &str) -> Option<&'a str> {
    attributes.iter().find_map(|attr| match &attr.value {
        AttributeValue::Text(text) if attr.name == name => Some(text.as_str()),
        _ => None,
    })
}

fn join_ids<'a>(ids: impl IntoIterator<Item = Option<&'a str>>) -> Option<String> {
    let ids = ids
        .into_iter()
        .flatten()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ");
    (!ids.is_empty()).then_some(ids)
}
