use dioxus::prelude::*;

use crate::IndicatorSize;

#[derive(Clone, PartialEq)]
pub(crate) struct RadioListSettings {
    pub(super) name: String,
    pub(super) value: Option<String>,
    pub(super) on_change: Option<EventHandler<String>>,
    pub(super) size: IndicatorSize,
    pub(super) is_disabled: bool,
    pub(super) is_required: bool,
    pub(super) is_invalid: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct RadioListContext(pub(crate) Signal<Option<RadioListSettings>>);
