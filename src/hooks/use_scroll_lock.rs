// Adapted from Astryx useScrollLock. See docs/use-scroll-lock-port.md.

#[cfg(target_arch = "wasm32")]
mod bindings;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod pan;
#[cfg(target_arch = "wasm32")]
mod root_scroll_styles;
#[cfg(target_arch = "wasm32")]
mod scrollbar_gutter;
#[cfg(target_arch = "wasm32")]
mod touch_guard;

#[cfg(target_arch = "wasm32")]
use self::browser::use_document_scroll_lock;

/// Locks page scrolling while `is_locked` is true, without rendering any UI.
///
/// Pass the same boolean that controls modal visibility. Do not use this for
/// nonmodal popovers or tooltips. The hook does not manage focus or dismissal.
/// It leaves the page at its current scroll offset and releases its lock when
/// disabled or unmounted. Other active callers keep the page locked.
pub fn use_scroll_lock(is_locked: bool) {
    #[cfg(target_arch = "wasm32")]
    use_document_scroll_lock(is_locked);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = is_locked;
}
