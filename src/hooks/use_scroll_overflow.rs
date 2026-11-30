use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod dom;

/// A mounted ref and the current horizontal overflow state from [`use_scroll_overflow`].
#[derive(Clone)]
pub struct UseScrollOverflow {
    /// Attach to one native scroll container with `onmounted: overflow.scroll_ref`.
    pub scroll_ref: EventHandler<MountedEvent>,
    /// Content extends past the logical start (left in LTR, right in RTL).
    pub overflow_start: bool,
    /// Content extends past the logical end (right in LTR, left in RTL).
    pub overflow_end: bool,
    /// The horizontal scroll range exceeds one CSS pixel.
    pub has_overflow: bool,
}

/// Track the horizontal edges of a caller-owned `overflow-x: auto` or `scroll` box.
/// The hook adds no UI, styles, or attributes and does not track vertical overflow.
/// All booleans are false until browser measurement, including during SSR.
///
/// ```rust
/// use astryx_dioxus::use_scroll_overflow;
/// use dioxus::prelude::*;
///
/// fn filters() -> Element {
///     let overflow = use_scroll_overflow();
///     rsx! {
///         div { onmounted: overflow.scroll_ref, style: "overflow-x:auto",
///             "Active filters"
///         }
///         if overflow.overflow_end {
///             p { "More filters are available" }
///         }
///     }
/// }
/// ```
pub fn use_scroll_overflow() -> UseScrollOverflow {
    #[cfg(target_arch = "wasm32")]
    let (scroll_ref, [overflow_start, overflow_end, has_overflow]) = dom::use_controller();
    #[cfg(not(target_arch = "wasm32"))]
    let (scroll_ref, [overflow_start, overflow_end, has_overflow]) =
        (use_callback(|_: MountedEvent| ()), [false; 3]);

    UseScrollOverflow {
        scroll_ref,
        overflow_start,
        overflow_end,
        has_overflow,
    }
}
