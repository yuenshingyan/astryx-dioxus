// Adapted from Astryx Dialog/DialogContext.ts. Naming metadata remains
// separate from the existing DialogFocusOwner and Layer surface contexts.
use dioxus::prelude::*;

#[derive(Clone)]
pub(super) struct DialogContext {
    // Namespace each header within the existing Dialog scope. Header scopes
    // keep multiple composed titles from receiving the same generated ID.
    pub(super) title_id: String,
    pub(super) is_inline: Memo<bool>,
}

pub(crate) fn use_is_inline_dialog() -> bool {
    try_consume_context::<DialogContext>().is_some_and(|context| (context.is_inline)())
}
