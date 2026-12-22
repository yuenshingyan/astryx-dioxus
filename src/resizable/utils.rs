//! Server-safe Resizable sizing helpers at their original owner.
//!
//! The legacy crate-root `percent(value, Option<ResizePercentLimit>)` remains
//! available. This subpath requires one pixel floor or ceiling; parse an atomic
//! `"40%"` into [`ResizeSize`] when no bound is intended.

use super::use_resizable::percent as legacy_percent;

pub use super::resizable_model::ParseResizeSizeError;
pub use super::{ResizePercentLimit, ResizeSize, pixel};

/// Construct a percentage with exactly one pixel floor or ceiling.
///
/// Values are validated when a region resolves its configured measurements.
///
/// ```
/// use astryx_dioxus::resizable::utils::{ResizePercentLimit, percent};
/// let width = percent(40.0, ResizePercentLimit::Floor(333.0));
/// ```
///
/// ```compile_fail
/// use astryx_dioxus::resizable::utils::percent;
/// let width = percent(40.0);
/// ```
///
/// ```compile_fail
/// use astryx_dioxus::resizable::utils::percent;
/// let width = percent(40.0, None);
/// ```
pub const fn percent(value: f64, limit: ResizePercentLimit) -> ResizeSize {
    legacy_percent(value, Some(limit))
}
