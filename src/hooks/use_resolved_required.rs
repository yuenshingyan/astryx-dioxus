use dioxus::prelude::*;

use crate::form_layout::form_layout_context::{FormLayoutContext, FormOptionality};

/// Resolves field semantics only. Native validation must use the caller's prop.
pub(crate) fn use_resolved_required(is_required: bool, is_optional: bool) -> bool {
    !is_optional
        && (is_required
            || try_consume_context::<FormLayoutContext>().is_some_and(|context| {
                context().default_optionality == Some(FormOptionality::Required)
            }))
}
