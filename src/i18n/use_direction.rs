use dioxus::prelude::*;

use super::get_locale_direction::TextDirection;
use super::internationalization_context::InternationalizationContext;

pub(super) fn use_direction() -> TextDirection {
    try_consume_context::<InternationalizationContext>()
        .map_or(TextDirection::default(), |context| {
            context.0.read().direction
        })
}
