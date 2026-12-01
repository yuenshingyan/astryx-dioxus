use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::chat_context::ChatLayoutContext;
use super::chat_layout_scroll_button::ChatLayoutScrollButton;
use super::chat_message::ChatDensity;
use super::use_chat_stream_scroll::{ScrollButtonState, use_chat_stream_scroll};
use crate::i18n::use_message;
use crate::utils::is_renderable::is_renderable;

/// Override the default scroll-to-bottom action.
#[derive(Clone, Default, PartialEq)]
pub enum ChatLayoutScrollAction {
    #[default]
    Default,
    Hidden,
    Custom(Element),
}

/// Browser scroll target owned by this layout instead of its own root.
#[derive(Clone, PartialEq, Eq)]
pub enum ChatLayoutScrollRef {
    /// The ID of a mounted ancestor that is the scroll container.
    ElementId(String),
    /// The document's scrolling element.
    Document,
}

/// Chat shell with a bottom-docked composer. Give the containing flex column
/// `height: 100dvh` for a full-page chat, or a constrained height for a panel.
#[component]
pub fn ChatLayout(
    composer: Element,
    #[props(default)] children: Option<Element>,
    #[props(default)] empty_state: Option<Element>,
    #[props(default)] scroll_button: ChatLayoutScrollAction,
    #[props(default)] density: ChatDensity,
    /// Delegates auto-scroll and the default scroll button to the same external
    /// target. Mount only one ChatLayout per scroll target.
    #[props(default)]
    scroll_ref: Option<ChatLayoutScrollRef>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] onmounted: EventHandler<MountedEvent>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| current_scope_id().0.to_string());
    let is_external = scroll_ref.is_some();
    let mut layout_scroll_ref = use_signal(|| scroll_ref.clone());
    use_context_provider(|| ChatLayoutContext {
        id: id.clone(),
        scroll_ref: layout_scroll_ref.into(),
    });
    if *layout_scroll_ref.peek() != scroll_ref {
        layout_scroll_ref.set(scroll_ref.clone());
    }
    let (button_state, mount_scroll, scroll_to_end) =
        use_chat_stream_scroll(id.clone(), scroll_ref);
    let density = match density {
        ChatDensity::Compact => "compact",
        ChatDensity::Balanced => "balanced",
        ChatDensity::Spacious => "spacious",
    };
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class"
                    | "style"
                    | "data-density"
                    | "data-astryx-chat-scroll"
                    | "data-scroll-external"
                    | "tabindex"
                    | "onmounted"
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        div { class: "astryx-chat-layout {class}", style, "data-density": density,
            "data-astryx-chat-scroll": id, "data-scroll-external": is_external.then_some("true"), tabindex: "-1",
            onmounted: move |event: MountedEvent| { mount_scroll.call(event.clone()); onmounted.call(event); },
            ..attributes,
            div { class: "astryx-chat-layout__messages",
                if let Some(children) = children.filter(is_renderable) { {children} }
                else if let Some(empty_state) = empty_state {
                    div { class: "astryx-chat-layout__empty", {empty_state} }
                }
            }
            div { class: "astryx-chat-layout__dock",
                match scroll_button {
                    ChatLayoutScrollAction::Default => rsx! {
                         ChatLayoutScrollButton {
                             is_visible: button_state != ScrollButtonState::Hidden,
                             label: (button_state == ScrollButtonState::Unread)
                                 .then(|| use_message("@astryx.chatLayout.newMessages", "New messages")),
                             onclick: scroll_to_end,
                         }
                     },
                    ChatLayoutScrollAction::Hidden => rsx! {},
                    ChatLayoutScrollAction::Custom(button) => rsx! {
                        div { class: "astryx-chat-layout__custom-action", {button} }
                    },
                }
                div { class: "astryx-chat-layout__blur", "aria-hidden": "true" }
                div { class: "astryx-chat-layout__composer",
                    div { class: "astryx-chat-layout__composer-inner", {composer} }
                }
            }
        }
    }
}
