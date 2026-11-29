use dioxus::prelude::*;

/// The group reason also describes the individual radios when they take focus.
#[derive(Clone, Copy)]
pub(super) struct RadioListReasonContext(pub(super) Signal<Option<String>>);
