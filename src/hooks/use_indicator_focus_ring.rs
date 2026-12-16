// Adapted from Astryx hooks/useIndicatorFocusRing.tsx. See THIRD_PARTY_NOTICES.md.
use dioxus::prelude::*;

use crate::utils::merge_refs::MountedRef;

#[cfg(target_arch = "wasm32")]
mod browser;

/// Settings for [`use_indicator_focus_ring`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UseIndicatorFocusRingOptions {
    /// Skip painting on focus. Defaults to `false`.
    pub is_disabled: bool,
}

/// Focus bindings for the element that owns a visually hidden input.
#[derive(Clone)]
pub struct IndicatorFocusProps {
    /// Bind to the owner's bubbling `onfocusin`, not to the indicator or input.
    pub on_focus: EventHandler<FocusEvent>,
    /// Bind to the same owner's `onfocusout` to clear the painted outline.
    pub on_blur: EventHandler<FocusEvent>,
}

/// Bindings returned by [`use_indicator_focus_ring`].
#[derive(Clone)]
pub struct UseIndicatorFocusRing {
    /// Focus handlers for the hidden-input owner.
    pub focus_props: IndicatorFocusProps,
}

/// Paint the standard keyboard-focus outline on an indicator's own element.
///
/// The caller owns `container_ref`. Populate it with [`use_merged_refs`] on a
/// wrapper containing only the indicator. Its first element child must be an
/// HTML element, whose own border radius shapes the outline. The indicator does
/// not need to accept or forward any focus-ring prop.
///
/// Bind the returned handlers to the element containing the visually hidden
/// checkbox/radio input: `onfocusin` and `onfocusout` are the bubbling Dioxus
/// equivalents of the source React focus bindings. The actual event target must
/// match the browser's `:focus-visible` heuristic before painting.
///
/// Missing refs, absent/non-HTML children and SSR are safe no-ops. Keep this hook,
/// the merged-ref hook and the target in the same mounted child scope so ref and
/// outline ownership end together. Blur and scope removal clear the four owned
/// outline longhands, without changing other styles, classes or layout.
///
/// [`use_merged_refs`]: crate::use_merged_refs
pub fn use_indicator_focus_ring(
    container_ref: MountedRef,
    options: UseIndicatorFocusRingOptions,
) -> UseIndicatorFocusRing {
    #[cfg(target_arch = "wasm32")]
    {
        browser::use_focus_ring(container_ref, options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (container_ref, options);
        UseIndicatorFocusRing {
            focus_props: IndicatorFocusProps {
                on_focus: use_callback(|_| ()),
                on_blur: use_callback(|_| ()),
            },
        }
    }
}
