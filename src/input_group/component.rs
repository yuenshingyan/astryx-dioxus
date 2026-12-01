use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::{ElementSize, Field, FieldStatusInput, FieldStatusPlacement, SizeProvider, use_size};

use super::input_group_internal_context::{InputGroupInternalContext, InputGroupInternalState};

/// Connects one single-line control with static or actionable addons.
/// Native controls remain caller-owned, including their own name and disabled
/// state. Keep multi-value content short or summarized so it fits on one line.
/// Use separate fields for unrelated inputs; do not group a text area, slider,
/// switch, checkbox, or radio list.
#[component]
pub fn InputGroup(
    /// Nonempty accessible name for the group, even when visually hidden.
    label: String,
    /// Input controls and addons in logical order.
    children: Element,
    /// Optional description for the group.
    #[props(default)]
    description: Option<String>,
    /// Short help shown next to the group label.
    #[props(default)]
    label_tooltip: Option<String>,
    /// Validation state and optional detached message. Exposed as `data-status`
    /// for themes; does not change the row border by default.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Hide the label visually without removing its name.
    #[props(default)]
    is_label_hidden: bool,
    /// Marks the label as optional when it differs from the layout default.
    #[props(default)]
    is_optional: bool,
    /// Marks the label as required when it differs from the layout default.
    #[props(default)]
    is_required: bool,
    /// Disable the group and its compatible descendants.
    #[props(default)]
    is_disabled: bool,
    /// Override the inherited element size.
    #[props(default)]
    size: Option<ElementSize>,
    /// Additional row classes.
    #[props(default)]
    class: String,
    /// Inline row styles.
    #[props(default)]
    style: Option<String>,
    /// Native row attributes. The group owns its accessible name and state.
    #[props(extends = div, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let size = use_size(size);
    // Capture the parent before providing our own context, which would shadow it on rerenders.
    let parent = use_hook(try_consume_context::<InputGroupInternalContext>);
    let is_parent_disabled = parent.is_some_and(|context| (context.0)().is_disabled);
    let is_disabled = is_disabled || is_parent_disabled;
    let state = InputGroupInternalState { is_disabled };
    let InputGroupInternalContext(mut context) =
        use_context_provider(|| InputGroupInternalContext(Signal::new(state)));
    if *context.peek() != state {
        context.set(state);
    }

    let input_id = format!("astryx-input-group-{}", current_scope_id().0);
    let label_id = format!("{input_id}-label");
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{input_id}-desc"));
    let status = status.map(|mut status| {
        if status.message.as_ref().is_some_and(|text| !text.is_empty()) {
            // An ID with ASCII whitespace cannot be a single aria-describedby reference.
            status.message_id = status
                .message_id
                .filter(|id| !id.is_empty() && !id.bytes().any(|byte| byte.is_ascii_whitespace()))
                .or_else(|| Some(format!("{input_id}-status")));
        } else {
            status.message_id = None;
        }
        status
    });
    let status_type = status.as_ref().map(|status| status.status_type.as_str());
    let described_by = [
        description_id.as_deref(),
        status
            .as_ref()
            .and_then(|status| status.message_id.as_deref()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "role"
                    | "aria-label"
                    | "aria-labelledby"
                    | "aria-describedby"
                    | "aria-disabled"
                    | "data-size"
                    | "data-status"
            )
        })
        .collect();
    rsx! {
        SizeProvider { size,
            Field { label, input_id, label_id: label_id.clone(), is_group_label: true, is_label_hidden,
                description, description_id, label_tooltip, is_optional, is_required, is_disabled, status,
                status_variant: FieldStatusPlacement::Detached,
                div { class: "astryx-input-group {class}", style, role: "group", "aria-labelledby": label_id,
                    "aria-describedby": (!described_by.is_empty()).then_some(described_by), "aria-disabled": is_disabled.then_some("true"),
                    "data-size": size.as_str(), "data-status": status_type, ..attributes, {children}
                }
            }
        }
    }
}
