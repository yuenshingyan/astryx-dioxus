use dioxus::prelude::*;

use crate::BadgeVariant;

/// A serialized chat composer token and its inline presentation.
#[derive(Clone, PartialEq)]
pub enum ChatComposerToken {
    /// A token displayed as a badge.
    Badge {
        value: String,
        label: String,
        variant: BadgeVariant,
        icon: Option<Element>,
    },
    /// A token with caller-owned rendering.
    Custom {
        value: String,
        render: Callback<(), Element>,
    },
}

impl ChatComposerToken {
    /// Creates a structured token. Omit `variant` with `None` to use Badge's
    /// neutral default, or omit `icon` with `None` for a text-only badge.
    pub fn badge(
        value: impl Into<String>,
        label: impl Into<String>,
        variant: Option<BadgeVariant>,
        icon: Option<Element>,
    ) -> Self {
        Self::Badge {
            value: value.into(),
            label: label.into(),
            variant: variant.unwrap_or_default(),
            icon,
        }
    }

    /// Literal serialized value used to match message text.
    pub fn value(&self) -> &str {
        match self {
            Self::Badge { value, .. } | Self::Custom { value, .. } => value,
        }
    }
}
