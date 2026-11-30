use dioxus::prelude::*;

use super::command_palette_context::use_command_palette_context;
use crate::i18n::use_message;
use crate::utils::is_renderable::is_renderable;
use crate::{Icon, IconSize, Spinner, SpinnerSize};

/// Search field for a command palette. Standalone use leaves result ownership to the caller.
#[component]
pub fn CommandPaletteInput(
    /// The current search text. Defaults to the palette query inside `CommandPalette`.
    #[props(default)]
    value: Option<String>,
    /// Receives edits. Defaults to updating the palette query inside `CommandPalette`.
    #[props(default)]
    on_value_change: Option<EventHandler<String>>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] id: Option<String>,
    /// Accessible name. Defaults to the translated “Search commands”, not the placeholder.
    #[props(default)]
    label: String,
    #[props(default = "Search…".to_owned())] placeholder: String,
    /// Focus on mount, except in an inline palette. Defaults to true.
    #[props(default = true)]
    has_auto_focus: bool,
    /// Trailing content, placed after the pending indicator when present.
    #[props(default)]
    end_content: Option<Element>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    /// Popup relationship for a standalone input with caller-owned results.
    #[props(default)]
    listbox_id: Option<String>,
    /// Focused option, when it exists in the associated listbox.
    #[props(default)]
    active_option_id: Option<String>,
) -> Element {
    let label = if label.trim().is_empty() {
        use_message("@astryx.commandPalette.input.label", "Search commands")
    } else {
        label
    };
    let context = use_command_palette_context();
    let has_auto_focus = has_auto_focus && context.as_ref().is_none_or(|state| !state.is_inline);
    let should_focus_on_mount = has_auto_focus && context.is_none();
    let is_busy = context.as_ref().is_some_and(|state| state.is_busy);
    let set_query = on_value_change.or_else(|| context.as_ref().map(|state| state.set_query));
    let handle_key = context.as_ref().map(|state| state.handle_key);
    let (listbox_id, active_option_id) = context
        .as_ref()
        .map_or((listbox_id, active_option_id), |state| {
            (state.listbox_id.clone(), state.active_option_id.clone())
        });
    let is_expanded = listbox_id.is_some();
    let is_combobox = is_expanded || context.is_some();
    let value = value.or_else(|| context.map(|state| state.query));
    let end_content = end_content.filter(is_renderable);
    rsx! {
        div { class: format!("astryx-command-palette-input {class}"), style,
            span { class: "astryx-command-palette-input__icon", "aria-hidden": "true",
                Icon { size: IconSize::Small, icon: rsx! {
                    svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
                        circle { cx: "10.5", cy: "10.5", r: "6" }
                        path { d: "m15 15 5 5" }
                    }
                } }
            }
            input { class: "astryx-command-palette-input__control", id, r#type: "text",
                "aria-label": label, placeholder, value, "enterkeyhint": "search", "autocorrect": "off",
                "data-autofocus": has_auto_focus.then_some("true"), autofocus: has_auto_focus,
                role: if is_combobox { "combobox" } else { "searchbox" }, "aria-autocomplete": is_combobox.then_some("list"),
                "aria-expanded": is_combobox.then_some(if is_expanded { "true" } else { "false" }), "aria-controls": listbox_id,
                "aria-activedescendant": active_option_id.filter(|_| is_expanded),
                oninput: move |event| {
                    if let Some(handler) = set_query { handler.call(event.value()); }
                    if let Some(handler) = oninput { handler.call(event); }
                },
                onkeydown: move |event: KeyboardEvent| {
                    if let Some(handler) = onkeydown { handler.call(event.clone()); }
                    if let Some(handler) = handle_key { handler.call(event); }
                },
                onmounted: move |event: MountedEvent| {
                    // Modal focus belongs to Dialog so it can restore focus to the opener.
                    if should_focus_on_mount {
                        let input = event.data();
                        spawn(async move { let _ = input.set_focus(true).await; });
                    }
                    if let Some(handler) = onmounted { handler.call(event); }
                },
            }
            if is_busy || end_content.is_some() {
                span { class: "astryx-command-palette-input__end",
                    if is_busy {
                        span { class: "astryx-command-palette-input__icon astryx-command-palette-input__spinner", "aria-hidden": "true",
                            Spinner { size: SpinnerSize::Small, is_decorative: true }
                        }
                    }
                    {end_content}
                }
            }
        }
    }
}
