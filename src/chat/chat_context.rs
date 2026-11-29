use dioxus::prelude::*;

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
