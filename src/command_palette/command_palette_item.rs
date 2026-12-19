use std::rc::Rc;

use dioxus::core::AttributeValue;
use dioxus::events::onmounted as mounted_attribute;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

use super::command_palette_context::use_command_palette_context;
use crate::dialog::use_is_inline_dialog;
use crate::hooks::use_press_feedback::use_local_press_feedback;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/src/command_palette/command_palette_item.js")]
extern "C" {
    #[wasm_bindgen(js_name = scrollHighlightedItem)]
    fn scroll_highlighted_item(element: &DomElement);
}

#[derive(Clone, Copy, Default)]
struct ItemState {
    is_highlighted: bool,
    is_selected: bool,
}

fn resolve_state(
    is_highlighted: Option<bool>,
    is_selected: Option<bool>,
    inherited: Option<ItemState>,
) -> ItemState {
    let inherited = inherited.unwrap_or_default();
    ItemState {
        is_highlighted: is_highlighted.unwrap_or(inherited.is_highlighted),
        is_selected: is_selected.unwrap_or(inherited.is_selected),
    }
}

// Activation uses only event metadata. Keep payload conversion with Dioxus so
// callback ordering and cancellation can also be checked without a DOM converter.
fn activate_item<T: 'static>(
    event: Event<T>,
    value: &str,
    onclick: Option<EventHandler<Event<T>>>,
    on_select: Option<EventHandler<String>>,
    parent_select: Option<EventHandler<String>>,
) {
    if let Some(handler) = onclick {
        handler.call(event.clone());
    }
    if !event.default_action_enabled() {
        return;
    }
    if let Some(handler) = on_select {
        handler.call(value.to_owned());
    }
    if let Some(handler) = parent_select {
        handler.call(value.to_owned());
    }
}

/// A command option for a command palette list or group.
///
/// In a palette, the query field owns focus: arrows move its active descendant and Enter
/// reports selection through the parent callback. A standalone item has no keyboard model or
/// built-in tab stop. Values must be unique in their result list.
#[component]
pub fn CommandPaletteItem(
    /// Item identifier reported on selection. Keep it unique within the result list.
    value: String,
    /// Non-interactive label, icon, description, or shortcut. Never nest buttons, links, or
    /// other controls: option semantics make descendants presentational.
    children: Element,
    /// Receives pointer activation before the palette's value/close callback. Keyboard
    /// selection belongs to the palette and does not call this handler.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Runs before selection and may cancel both item and palette activation.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Omit to derive highlight from the palette, or `false` outside one.
    /// `Some(false)` explicitly overrides a highlighted palette value.
    #[props(default)]
    is_highlighted: Option<bool>,
    /// Omit to derive picker selection from the palette, or `false` outside one.
    /// Explicit selection remains independent of highlight.
    #[props(default)]
    is_selected: Option<bool>,
    /// Suppresses pointer activation. Defaults to `false`.
    #[props(default)]
    is_disabled: bool,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline root declarations.
    #[props(default)]
    style: Option<String>,
    /// Native attributes on the option, including mount and pointer events.
    #[props(extends = div, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let context = use_command_palette_context();
    let owned_id = context
        .as_ref()
        .and_then(|context| context.item_ids.get(&value))
        .cloned();
    let state = resolve_state(
        is_highlighted,
        is_selected,
        context.as_ref().map(|context| ItemState {
            is_highlighted: owned_id
                .as_ref()
                .is_some_and(|id| context.active_option_id.as_ref() == Some(id)),
            is_selected: context.selected_value.as_deref() == Some(value.as_str()),
        }),
    );
    let feedback = use_local_press_feedback();
    let is_inline_dialog = use_is_inline_dialog();
    let has_context = context.is_some();
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);
    let mut did_mount = use_signal(|| false);
    let is_highlighted = state.is_highlighted;
    let is_selected = state.is_selected;
    use_effect(use_reactive(
        (&has_context, &is_inline_dialog, &is_highlighted),
        move |(has_context, is_inline_dialog, is_highlighted)| {
            // The parent is the only in-palette scroll owner, including hover.
            if has_context || mounted.read().is_none() {
                return;
            }
            let should_skip = is_inline_dialog && !*did_mount.peek();
            did_mount.set(true);
            if !should_skip && is_highlighted {
                #[cfg(target_arch = "wasm32")]
                if let Some(element) = mounted
                    .peek()
                    .as_ref()
                    .and_then(|mounted| mounted.downcast::<DomElement>())
                {
                    scroll_highlighted_item(element);
                }
            }
        },
    ));
    let caller_mounts = attributes
        .iter()
        .filter_map(|attribute| {
            if attribute.name == "onmounted"
                && let AttributeValue::Listener(handler) = &attribute.value
            {
                Some(handler.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let mut attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "role"
                    | "aria-selected"
                    | "aria-disabled"
                    | "data-value"
                    | "data-highlighted"
                    | "data-selected"
                    | "data-disabled"
                    | "onclick"
                    | "onmounted"
            ) && !(owned_id.is_some() && attr.name == "id")
                && !feedback
                    .attributes
                    .iter()
                    .any(|owned| owned.name == attr.name)
        })
        .collect();
    if let Some(id) = owned_id {
        attributes.push(Attribute::new("id", id, None, false));
    }
    attributes.extend(feedback.attributes);
    let on_mounted = feedback.on_mounted;
    let own_mount = mounted_attribute(move |event: MountedEvent| {
        on_mounted.call(event.clone());
        mounted.set(Some(event.data()));
    });
    // A single mounted attribute avoids duplicate native mount dispatch when
    // Dioxus merges multiple listeners. Preserve each caller's original scope.
    attributes.push(Attribute::new(
        "onmounted",
        AttributeValue::listener(move |event: Event<PlatformEventData>| {
            for caller in &caller_mounts {
                caller.call(event.clone().into_any());
            }
            if let AttributeValue::Listener(own) = &own_mount.value {
                own.call(event.into_any());
            }
        }),
        None,
        false,
    ));
    let activate = (!is_disabled).then(|| {
        EventHandler::new({
            let value = value.clone();
            move |event: MouseEvent| {
                activate_item(
                    event,
                    &value,
                    onclick,
                    on_select,
                    context.as_ref().map(|ctx| ctx.select_item),
                );
            }
        })
    });
    if let Some(activate) = activate {
        attributes.push(dioxus::html::onclick(move |event| activate.call(event)));
    }
    rsx! {
        div { class: "astryx-command-palette-item astryx-interaction-overlay--pressed-background-color {class}", style, role: "option",
            "aria-selected": is_selected.to_string(), "aria-disabled": is_disabled.then_some("true"),
            "data-value": value, "data-highlighted": is_highlighted.then_some("highlighted"),
            "data-selected": is_selected.then_some("selected"), "data-disabled": is_disabled.then_some("disabled"),
            ..attributes, {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{ItemState, activate_item, resolve_state};

    #[test]
    fn contextual_activation_orders_own_then_parent_and_keeps_cancellation() {
        let mut dom = VirtualDom::new(|| {
            for should_cancel in [false, true] {
                let calls = Rc::new(RefCell::new(Vec::new()));
                let click_calls = calls.clone();
                let item_calls = calls.clone();
                let parent_calls = calls.clone();
                let click = EventHandler::new(move |event: Event<()>| {
                    click_calls.borrow_mut().push("click".to_owned());
                    if should_cancel {
                        event.prevent_default();
                    }
                });
                let item = EventHandler::new(move |value: String| {
                    item_calls.borrow_mut().push(format!("item:{value}"))
                });
                let parent = EventHandler::new(move |value: String| {
                    parent_calls.borrow_mut().push(format!("parent:{value}"));
                    parent_calls.borrow_mut().push("close".to_owned());
                });
                let event = Event::new(Rc::new(()), true);
                activate_item(
                    event.clone(),
                    "option-id",
                    Some(click),
                    Some(item),
                    Some(parent),
                );
                let expected = if should_cancel {
                    vec!["click"]
                } else {
                    vec!["click", "item:option-id", "parent:option-id", "close"]
                };
                assert_eq!(*calls.borrow(), expected);
                assert_eq!(event.default_action_enabled(), !should_cancel);
            }
            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn optional_overrides_are_independent_and_false_is_not_omission() {
        for inherited_highlight in [false, true] {
            for inherited_selection in [false, true] {
                for highlight in [None, Some(false), Some(true)] {
                    for selection in [None, Some(false), Some(true)] {
                        let state = resolve_state(
                            highlight,
                            selection,
                            Some(ItemState {
                                is_highlighted: inherited_highlight,
                                is_selected: inherited_selection,
                            }),
                        );
                        assert_eq!(
                            state.is_highlighted,
                            highlight.unwrap_or(inherited_highlight)
                        );
                        assert_eq!(state.is_selected, selection.unwrap_or(inherited_selection));
                    }
                }
            }
        }
        let state = resolve_state(None, None, None);
        assert!(!state.is_highlighted);
        assert!(!state.is_selected);
    }
}
