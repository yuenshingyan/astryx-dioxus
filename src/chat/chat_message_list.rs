use std::future::Future;
use std::pin::Pin;

use dioxus::core::{DynamicNode, current_scope_id};
use dioxus::prelude::*;

use super::chat_context::{ChatLayoutContext, ChatListContext};
use super::chat_layout::ChatLayoutScrollRef;
use super::chat_message::ChatDensity;
use crate::hooks::use_announce::use_announce;
use crate::i18n::use_message;
use crate::layout::padding::spacing_step_css;
use crate::utils::is_renderable::is_renderable;
use crate::{SpacingStep, Spinner};

type HistoryFuture = Pin<Box<dyn Future<Output = ()>>>;

/// Resting block alignment when a transcript does not fill its container.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ChatMessageListAlign {
    Top,
    #[default]
    Bottom,
}

/// A focusable transcript log. The enclosing surface owns scrolling.
#[component]
pub fn ChatMessageList(
    /// Omit or leave empty to show the optional empty state.
    #[props(default)]
    children: Option<Element>,
    #[props(default)] empty_state: Option<Element>,
    /// Requests older messages when the top sentinel comes into view.
    /// A spinner is shown while the async action is pending. Omit the action
    /// once history is exhausted to stop observing the top of the transcript.
    #[props(default)]
    scroll_to_top_action: Option<Callback<(), HistoryFuture>>,
    /// Overrides the localized announcement for loading older messages.
    #[props(default)]
    history_loading_label: Option<String>,
    /// Supplies density to descendant messages that omit their own override.
    #[props(default)]
    density: ChatDensity,
    /// Overrides row spacing without affecting insets.
    #[props(default)]
    gap: Option<SpacingStep>,
    #[props(default)] align: ChatMessageListAlign,
    /// Exposes the log as busy while an existing message is streaming.
    #[props(default)]
    is_streaming: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut context = use_context_provider(|| ChatListContext(Signal::new(density)));
    if *context.0.peek() != density {
        context.0.set(density);
    }
    let density = match density {
        ChatDensity::Compact => "compact",
        ChatDensity::Balanced => "balanced",
        ChatDensity::Spacious => "spacious",
    };
    let gap = gap.map(|gap| format!("--_chat-list-gap:{};", spacing_step_css(gap)));
    let attributes = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "class"
                    | "style"
                    | "data-density"
                    | "role"
                    | "aria-live"
                    | "aria-busy"
                    | "tabindex"
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        div { class: "astryx-chat-message-list {class}", style, "data-density": density,
            role: "log", "aria-live": "polite", "aria-busy": is_streaming.then_some("true"), tabindex: "0", ..attributes,
            div { class: "astryx-chat-message-list__inner", style: gap,
                if let Some(action) = scroll_to_top_action {
                    ChatHistorySentinel { action, loading_label: history_loading_label }
                }
                if align == ChatMessageListAlign::Bottom {
                    div { class: "astryx-chat-message-list__spacer", "aria-hidden": "true" }
                }
                if let Some(children) = children.filter(has_children) {
                    {children}
                } else if let Some(empty_state) = empty_state.filter(is_renderable) {
                    div { class: "astryx-chat-message-list__empty", {empty_state} }
                }
            }
        }
    }
}

fn has_children(children: &Element) -> bool {
    let Ok(node) = children else {
        return true;
    };
    (0..node.template.roots.len()).any(|index| match node.dynamic_root(index) {
        Some(DynamicNode::Placeholder(_)) => false,
        Some(DynamicNode::Fragment(nodes)) => match nodes.as_slice() {
            [] => false,
            // RSX wraps the placeholder for an untaken `if` in a singleton
            // fragment. Other fragments count as content without inspecting descendants.
            [child] => *child != VNode::placeholder(),
            _ => true,
        },
        _ => true,
    })
}

#[component]
fn ChatHistorySentinel(
    action: Callback<(), HistoryFuture>,
    loading_label: Option<String>,
) -> Element {
    let id = use_hook(|| format!("astryx-chat-list-history-{}", current_scope_id().0));
    let layout = try_consume_context::<ChatLayoutContext>();
    let target = layout.map(|layout| (layout.id, (layout.scroll_ref)()));
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut pending = use_signal(|| 0_usize);
    let announce = use_announce(&id);
    let loading_label = loading_label
        .filter(|label| !label.trim().is_empty())
        .unwrap_or_else(|| use_message("@astryx.spinner.loading", "Loading"));
    let load = use_callback(move |()| {
        if *pending.peek() == 0 {
            announce.call(loading_label.clone());
        }
        pending += 1;
        let task = action.call(());
        spawn(async move {
            task.await;
            pending -= 1;
        });
    });
    use_effect(use_reactive!(|target| {
        if let Some(eval) = *controller.read() {
            let root = match &target {
                Some((id, None)) => ("layout", Some(id.as_str())),
                Some((_, Some(ChatLayoutScrollRef::ElementId(id)))) => {
                    ("ancestor", Some(id.as_str()))
                }
                _ => ("viewport", None),
            };
            let _ = eval.send(root);
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    rsx! {
        div {
            id: id.clone(),
            class: "astryx-chat-message-list__sentinel",
            "aria-hidden": "true",
            onmounted: move |_| {
                if controller.peek().is_some() {
                    return;
                }
                let mut eval = document::eval(include_str!("chat_message_list_history.js"));
                if eval.send(&id).is_ok() {
                    controller.set(Some(eval));
                    spawn(async move {
                        while matches!(eval.recv::<bool>().await, Ok(true)) {
                            load.call(());
                        }
                    });
                }
            },
        }
        if pending() != 0 {
            div { class: "astryx-chat-message-list__loading", "aria-hidden": "true",
                Spinner { is_decorative: true }
            }
        }
    }
}
