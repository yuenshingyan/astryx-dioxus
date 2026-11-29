use dioxus::prelude::*;

use super::chat_layout::ChatLayoutScrollRef;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ScrollButtonState {
    Hidden,
    ScrolledUp,
    Unread,
}

pub(super) fn use_chat_stream_scroll(
    id: String,
    scroll_ref: Option<ChatLayoutScrollRef>,
) -> (
    ScrollButtonState,
    EventHandler<MountedEvent>,
    EventHandler<()>,
) {
    let mut button_state = use_signal(|| ScrollButtonState::Hidden);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    let mounted = EventHandler::new(move |_: MountedEvent| {
        if controller.peek().is_some() {
            return;
        }
        let mut eval = document::eval(concat!(
            include_str!("../utils/shared_resize_observer.js"),
            "\n",
            include_str!("use_chat_new_messages.js"),
            "\n",
            include_str!("use_chat_stream_scroll.js"),
        ));
        let _ = eval.send(id.clone());
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(value) = eval.recv::<String>().await {
                let state = match value.as_str() {
                    "hidden" => ScrollButtonState::Hidden,
                    "scrolled-up" => ScrollButtonState::ScrolledUp,
                    "unread" => ScrollButtonState::Unread,
                    _ => continue,
                };
                button_state.set(state);
            }
        });
    });
    use_effect(use_reactive!(|scroll_ref| {
        if let Some(eval) = *controller.read() {
            let target = match &scroll_ref {
                None => ("root", None),
                Some(ChatLayoutScrollRef::Document) => ("document", None),
                Some(ChatLayoutScrollRef::ElementId(id)) => ("ancestor", Some(id.as_str())),
            };
            let _ = eval.send(target);
        }
    }));
    let scroll_to_end = EventHandler::new(move |()| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(true);
        }
    });
    (button_state(), mounted, scroll_to_end)
}
