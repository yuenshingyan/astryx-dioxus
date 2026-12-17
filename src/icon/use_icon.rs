// Adapted from Meta Astryx Icon/useIcon.ts. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

use super::IconSize;
use super::global_icon_registry::resolve_named_icon;

/// Returns raw artwork for a semantic name or a registered key such as `richtext:bold`.
///
/// Nearest-provider theme factories precede global registrations and built-in
/// glyphs. An unknown key or
/// a renderer that returns empty artwork renders nothing. A renderer receives
/// [`IconSize::Medium`] regardless of the surrounding icon size scope.
///
/// Built-in SVGs inherit text size and color. Use [`Icon`](super::Icon) instead
/// when requesting a different size, a color, or an accessible label.
/// Theme factories receive medium size, like global renderers. Root theme
/// registration, theme inheritance and component-icon slots remain separate.
pub fn use_icon(name: &str) -> Element {
    resolve_named_icon(name, IconSize::Medium)
}
