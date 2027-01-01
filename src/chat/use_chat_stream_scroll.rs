#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;

use super::chat_layout::ChatLayoutScrollRef;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
use self::browser::{ScrollConnection, StreamScroll};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ScrollButtonState {
    Hidden,
    #[cfg(target_arch = "wasm32")]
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
    #[cfg(target_arch = "wasm32")]
    {
        let mut button_state = use_signal(|| ScrollButtonState::Hidden);
        let mut controller = use_signal(|| None::<Rc<StreamScroll>>);
        let mut connection = use_signal(|| None::<Rc<ScrollConnection>>);
        let mounted = use_callback(move |_: MountedEvent| {
            if controller.peek().is_none() {
                controller.set(StreamScroll::mount(&id));
            }
        });
        use_effect(use_reactive!(|scroll_ref| {
            connection.set(None);
            if let Some(controller) = controller.read().clone() {
                let current = controller.connect(scroll_ref.as_ref(), button_state);
                if current.is_none() {
                    button_state.set(ScrollButtonState::Hidden);
                }
                connection.set(current);
            }
        }));
        let scroll_to_end = use_callback(move |()| {
            let current = connection.peek().clone();
            if let Some(current) = current {
                current.enqueue_activate();
            }
        });
        use_drop(move || {
            connection.set(None);
            controller.set(None);
        });
        (button_state(), mounted, scroll_to_end)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, scroll_ref);
        (
            ScrollButtonState::Hidden,
            use_callback(|_| {}),
            use_callback(|_| {}),
        )
    }
}
