use dioxus::prelude::*;

use super::get_locale_direction::TextDirection;
use super::internationalization_context::InternationalizationContext;

/// Reads the nearest [`InternationalizationProvider`](super::InternationalizationProvider)'s
/// text direction during render, or [`TextDirection::Ltr`] outside a provider.
/// This hook does not read or set the DOM's `dir`.
///
/// Prefer CSS logical properties (`margin-inline`, `padding-inline`, `inset-inline`)
/// instead of swapping styles in Rust. Use shared CSS mirroring (`scaleX(-1)`) for
/// directional icons and read the affected element's computed direction lazily
/// for keyboard or gesture logic. Use this hook only when render-time direction
/// is needed for work CSS cannot do, such as computing canvas coordinates.
pub fn use_direction() -> TextDirection {
    try_consume_context::<InternationalizationContext>()
        .map_or(TextDirection::default(), |context| {
            context.0.read().direction
        })
}
