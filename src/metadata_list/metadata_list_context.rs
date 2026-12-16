use dioxus::prelude::*;

/// Resolved presentation of the parent description list; `None` means no owner.
/// This retains the local presentation model, not the full upstream config payload.
#[derive(Clone, Copy)]
pub(crate) struct MetadataListContext {
    pub(crate) is_stacked: Signal<Option<bool>>,
}
