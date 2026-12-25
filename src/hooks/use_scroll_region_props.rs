#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::use_scroll_region;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn use_scroll_region(
    _marker: &'static str,
    _id: String,
    _is_span: bool,
    _should_measure: bool,
) -> bool {
    // Overflow semantics are added only after browser layout.
    false
}
