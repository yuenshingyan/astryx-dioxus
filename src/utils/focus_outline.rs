// Adapted from Astryx utils/focusOutline.stylex.ts. See THIRD_PARTY_NOTICES.md.

// Longhands preserve independent theme overrides. A shorthand resets all parts.
pub(crate) const FOCUS_OUTLINE_PARTS: [(&str, &str); 4] = [
    ("outlineWidth", "var(--focus-outline-width)"),
    ("outlineStyle", "var(--focus-outline-style)"),
    ("outlineColor", "var(--focus-outline-color)"),
    ("outlineOffset", "var(--focus-outline-offset)"),
];

pub(crate) const FOCUS_OUTLINE_PARTS_NONE: [(&str, &str); 4] = [
    ("outlineWidth", ""),
    ("outlineStyle", ""),
    ("outlineColor", ""),
    ("outlineOffset", ""),
];

#[cfg(test)]
mod tests {
    use super::{FOCUS_OUTLINE_PARTS, FOCUS_OUTLINE_PARTS_NONE};

    #[test]
    fn focus_parts_use_shared_tokens_and_clear_each_longhand() {
        assert_eq!(
            FOCUS_OUTLINE_PARTS,
            [
                ("outlineWidth", "var(--focus-outline-width)"),
                ("outlineStyle", "var(--focus-outline-style)"),
                ("outlineColor", "var(--focus-outline-color)"),
                ("outlineOffset", "var(--focus-outline-offset)"),
            ]
        );
        assert_eq!(
            FOCUS_OUTLINE_PARTS_NONE.map(|(name, _)| name),
            FOCUS_OUTLINE_PARTS.map(|(name, _)| name)
        );
        assert!(
            FOCUS_OUTLINE_PARTS_NONE
                .iter()
                .all(|(_, value)| value.is_empty())
        );
    }
}
