//! Layout-owned semantic side-slot placement, shared across layer boundaries.
//! A content-local Layout establishes its own area instead.

/// `None` is outside a side slot. `Some(true)` identifies the end slot.
#[derive(Clone, Copy, Default)]
pub(crate) struct LayoutAreaContext {
    pub(crate) is_end_panel: Option<bool>,
}
