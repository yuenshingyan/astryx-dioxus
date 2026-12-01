use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::{Button, ButtonElevation, ButtonSize, ButtonVariant};

use super::toggle_button_group::ToggleButtonGroupContext;

/// Caller-owned work for a requested pressed state. Return a boxed future,
/// as with Button actions. Re-clicks reverse the latest intent without
/// canceling work already started by the caller.
pub type ToggleButtonPressedChangeAction = Callback<bool, Pin<Box<dyn Future<Output = ()>>>>;

struct PressIntent {
    event: MouseEvent,
    is_pressed: bool,
    action: ToggleButtonPressedChangeAction,
}

#[derive(Clone, Copy)]
struct PendingPress {
    is_pressed: bool,
    count: usize,
}

/// Controlled toggle with a persistent pressed state.
#[component]
pub fn ToggleButton(
    /// Visible label, or accessible name if the button is icon-only.
    label: String,
    /// Selection identifier in the nearest ToggleButtonGroup.
    #[props(default)]
    value: Option<String>,
    /// Current caller-owned pressed state outside group selection.
    #[props(default)]
    is_pressed: bool,
    /// Receives the requested state synchronously. Prevent default to skip the action.
    #[props(default)]
    on_pressed_change: Option<EventHandler<(bool, MouseEvent)>>,
    /// Runs through Button after the callback, with optimistic pressed state.
    /// Value-bound group members ignore this action and `on_pressed_change`.
    #[props(default)]
    pressed_change_action: Option<ToggleButtonPressedChangeAction>,
    /// Runs before the toggle request and can cancel a standalone request with `prevent_default`.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Button size override.
    #[props(default)]
    size: Option<ButtonSize>,
    /// Resting shadow depth.
    #[props(default)]
    elevation: ButtonElevation,
    /// Suppresses activation.
    #[props(default)]
    is_disabled: bool,
    /// Shows Button's loading indicator.
    #[props(default)]
    is_loading: bool,
    /// Shows artwork without visible text. Also inferred with `icon` and no children.
    #[props(default)]
    is_icon_only: bool,
    /// Default icon.
    #[props(default)]
    icon: Option<Element>,
    /// Replacement icon in the pressed state.
    #[props(default)]
    pressed_icon: Option<Element>,
    /// Custom visible label content. Use noninteractive content.
    #[props(default)]
    children: Option<Element>,
    /// Tooltip text override. Icon-only buttons default to `label`.
    #[props(default)]
    tooltip: Option<String>,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline root styles.
    #[props(default)]
    style: String,
    /// Callback for the mounted button.
    #[props(default)]
    onmounted: EventHandler<MountedEvent>,
    /// Native root attributes. Pressed-state attributes are component-owned.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let group = try_consume_context::<ToggleButtonGroupContext>().and_then(|context| (context.0)());
    let member = group.as_ref().zip(value.as_deref());
    let mut pending = use_signal(|| None::<PendingPress>);
    let mut intents = use_signal(Vec::<PressIntent>::new);
    let run_intent = use_callback(
        move |event: MouseEvent| -> Pin<Box<dyn Future<Output = ()>>> {
            // Button starts its action in a task. Match the intent to the click
            // rather than reading the latest state after another click may have run.
            let intent = {
                let data = event.data();
                let mut intents = intents.write();
                intents
                    .iter()
                    .position(|intent| Rc::ptr_eq(&intent.event.data(), &data))
                    .map(|index| intents.remove(index))
            };
            Box::pin(async move {
                if let Some(intent) = intent {
                    intent.action.call(intent.is_pressed).await;
                    let mut pending = pending.write();
                    if let Some(press) = pending.as_mut() {
                        press.count -= 1;
                        if press.count == 0 {
                            *pending = None;
                        }
                    }
                }
            })
        },
    );
    let click_action = (member.is_none() && pressed_change_action.is_some()).then_some(run_intent);
    let committed = is_pressed;
    let is_pressed = member.map_or_else(
        || pending().map_or(committed, |press| press.is_pressed),
        |(group, value)| group.selection.contains(value),
    );
    let size = size
        .or_else(|| group.as_ref().and_then(|group| group.size))
        .unwrap_or_default();
    let is_disabled = is_disabled || group.as_ref().is_some_and(|group| group.is_disabled);
    let is_icon_only = is_icon_only || (icon.is_some() && children.is_none());
    let tooltip = tooltip.or_else(|| is_icon_only.then(|| label.clone()));
    let icon = if is_pressed {
        pressed_icon.or(icon)
    } else {
        icon
    };
    let children = (!is_icon_only).then(|| {
        let text = children.unwrap_or_else(|| rsx! { "{label}" });
        rsx! {
            span { class: "astryx-toggle-button__label",
                span { class: "astryx-toggle-button__visible", {text.clone()} }
                span { class: "astryx-toggle-button__reserve", "aria-hidden": "true", inert: true, {text} }
            }
        }
    });
    let mut attributes = attributes;
    attributes.retain(|attr| !matches!(attr.name, "aria-pressed" | "data-is-pressed"));
    let pressed = if is_pressed { "true" } else { "false" };
    attributes.extend([
        Attribute::new("aria-pressed", pressed, None, false),
        Attribute::new("data-is-pressed", pressed, None, false),
    ]);
    rsx! {
        Button { label, variant: ButtonVariant::Ghost, elevation, size, is_disabled, is_loading,
            is_interruptible: true, is_icon_only, icon, children, tooltip, onmounted, click_action,
            class: "astryx-toggle-button {class}", style, attributes,
            onclick: move |event: MouseEvent| {
                let was_allowed = event.default_action_enabled();
                if let Some(handler) = onclick { handler.call(event.clone()); }
                if let Some((group, value)) = group.as_ref().zip(value.as_deref()) {
                    group.selection.toggle(value);
                    event.prevent_default();
                    return;
                }
                if was_allowed && !event.default_action_enabled() {
                    return;
                }
                let next = !pending.peek().map_or(committed, |press| press.is_pressed);
                if let Some(handler) = on_pressed_change {
                    handler.call((next, event.clone()));
                }
                if event.default_action_enabled() && let Some(action) = pressed_change_action {
                    intents.write().push(PressIntent { event, is_pressed: next, action });
                    let mut pending = pending.write();
                    *pending = Some(PendingPress {
                        is_pressed: next,
                        count: pending.map_or(1, |press| press.count + 1),
                    });
                }
            },
        }
    }
}
