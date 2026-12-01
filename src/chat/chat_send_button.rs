use dioxus::prelude::*;

use super::chat_context::ChatComposerContext;
use crate::i18n::use_message;
use crate::{Button, ButtonSize, ButtonVariant, Icon};

/// Supported sizes for a chat send or stop action.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ChatSendButtonSize {
    /// Compact control.
    Small,
    /// Standard control.
    #[default]
    Medium,
}

/// An icon-only send or stop action. Explicit callbacks override composer actions.
#[component]
pub fn ChatSendButton(
    /// Selects the stop action, independently of send readiness.
    #[props(default)]
    is_stop_shown: bool,
    /// Disables send; has no effect on stop. Defaults to true.
    #[props(default = true)]
    is_disabled: bool,
    /// Overrides the composer's submit action when present.
    #[props(default)]
    on_send: Option<EventHandler<()>>,
    /// Overrides the composer's stop action when present.
    #[props(default)]
    on_stop: Option<EventHandler<()>>,
    /// Runs after the current action.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Custom send artwork; defaults to the registry's `arrowUp`.
    #[props(default)]
    send_icon: Option<Element>,
    /// Custom stop artwork; defaults to the registry's `stop`.
    #[props(default)]
    stop_icon: Option<Element>,
    /// Overrides the translated send name when nonblank.
    #[props(default)]
    send_label: String,
    /// Overrides the translated stop name when nonblank.
    #[props(default)]
    stop_label: String,
    #[props(default)] size: ChatSendButtonSize,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] onmounted: EventHandler<MountedEvent>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = try_consume_context::<ChatComposerContext>();
    let (label, variant, icon, icon_name, action) = if is_stop_shown {
        (
            action_label(stop_label, "@astryx.chatSendButton.stop", "Stop"),
            ButtonVariant::Secondary,
            stop_icon,
            "stop",
            on_stop.or_else(|| context.and_then(|ctx| (ctx.send_state)().on_stop)),
        )
    } else {
        (
            action_label(send_label, "@astryx.chatSendButton.send", "Send"),
            ButtonVariant::Primary,
            send_icon,
            "arrowUp",
            on_send.or_else(|| context.map(|ctx| ctx.on_submit)),
        )
    };
    let size = match size {
        ChatSendButtonSize::Small => ButtonSize::Small,
        ChatSendButtonSize::Medium => ButtonSize::Medium,
    };
    let icon = icon.unwrap_or_else(|| rsx! { Icon { icon: icon_name } });
    rsx! {
        Button { label, variant, size, icon, is_icon_only: true, is_disabled: !is_stop_shown && is_disabled,
            class: "astryx-chat-send-button {class}", style, attributes, onmounted,
            onclick: move |event| {
                if let Some(action) = action { action.call(()); }
                if let Some(onclick) = onclick { onclick.call(event); }
            },
        }
    }
}

// The composer's built-in control inherits state without changing public bool props.
#[component]
pub(super) fn ComposerSendButton() -> Element {
    let Some(context) = try_consume_context::<ChatComposerContext>() else {
        return rsx! { ChatSendButton {} };
    };
    let state = (context.send_state)();
    rsx! { ChatSendButton { is_stop_shown: state.is_stop_shown, is_disabled: !state.can_send } }
}

fn action_label(label: String, key: &str, english: &str) -> String {
    if !label.trim().is_empty() {
        return label;
    }
    let translated = use_message(key, english);
    if translated.trim().is_empty() {
        english.to_owned()
    } else {
        translated
    }
}
