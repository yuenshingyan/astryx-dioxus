use dioxus::prelude::*;

use super::chat_layout::ChatLayoutScrollRef;
use super::chat_message::ChatDensity;

/// The nearest list supplies density independently of message sender context.
#[derive(Clone, Copy)]
pub(super) struct ChatListContext(pub(super) Signal<ChatDensity>);

/// The layout owns the scroll target; the history sentinel only observes it.
#[derive(Clone)]
pub(super) struct ChatLayoutContext {
    pub(super) id: String,
    pub(super) scroll_ref: ReadSignal<Option<ChatLayoutScrollRef>>,
}

#[derive(Clone, Copy)]
pub(super) struct ChatComposerContext {
    pub(super) send_state: Signal<ChatComposerSendState>,
    pub(super) on_submit: EventHandler<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct ChatComposerSendState {
    pub(super) can_send: bool,
    pub(super) is_stop_shown: bool,
    pub(super) on_stop: Option<EventHandler<()>>,
}
