#[cfg(debug_assertions)]
use std::rc::Rc;

#[cfg(debug_assertions)]
use dioxus::prelude::*;

#[cfg(debug_assertions)]
use crate::utils::dev_warning::DevWarnings;

/// Warns after render once per mount in development, with the condition enabled by default.
///
/// Pass the component or hook name and a message that describes the misuse and
/// how to fix it. Use [`use_dev_warning_when`] to supply a condition.
#[inline]
pub fn use_dev_warning(component: &str, message: &str) {
    use_dev_warning_when(component, message, true);
}

/// Warns after render once per mount in development if `should_warn` is true.
///
/// Use this for builder guardrails that the prop types cannot express, such as
/// mutually exclusive props supplied together. Name the conflict and say which
/// prop to remove. A false condition does not consume the warning, and changing
/// the message does not reset it. Do not use this for user-facing feedback or
/// runtime error handling.
#[inline]
pub fn use_dev_warning_when(component: &str, message: &str, should_warn: bool) {
    #[cfg(debug_assertions)]
    {
        let warnings = use_hook(|| Rc::new(DevWarnings::default()));
        let warning = should_warn.then(|| (component.to_owned(), message.to_owned()));
        use_effect(use_reactive(&warning, move |warning| {
            if let Some((component, message)) = warning {
                // The upstream empty key makes every message share one mount-local warning.
                warnings.warn(&component, &message, Some(""));
            }
        }));
    }
    #[cfg(not(debug_assertions))]
    let _ = (component, message, should_warn);
}
