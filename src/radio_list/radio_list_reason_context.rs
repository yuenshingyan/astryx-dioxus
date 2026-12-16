use dioxus::prelude::*;

/// The group reason also describes the individual radios when they take focus.
#[derive(Clone, Copy)]
pub(crate) struct RadioListReasonContext(pub(crate) Signal<Option<String>>);
