// Adapted from Meta Astryx Icon/useIcon.ts. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::dioxus_core::{Runtime, generation};
use dioxus::prelude::*;

use super::IconSize;
use super::global_icon_registry::resolve_named_icon;
use crate::theme::{IconThemeLookup, current_icon_theme_lookup, use_root_icon_theme_definition};

/// Returns raw artwork for a semantic name or a registered key such as `richtext:bold`.
///
/// Nearest-provider theme factories precede global registrations and built-in
/// glyphs. An unknown key or
/// a renderer that returns empty artwork renders nothing. A renderer receives
/// [`IconSize::Medium`] regardless of the surrounding icon size scope.
///
/// Built-in SVGs inherit text size and color. Use [`Icon`](super::Icon) instead
/// when requesting a different size, a color, or an accessible label.
/// Outside a provider, the mounted artwork follows the document root's explicitly
/// registered theme. Before mount (including SSR), global/default artwork is used.
/// The returned component owns observation without adding a DOM wrapper or using
/// hooks in its caller; construction remains safe in callbacks and outside a runtime.
/// Theme inheritance, variants and component-icon slots remain separate.
pub fn use_icon(name: &str) -> Element {
    // Provider artwork is resolved at the call site, not where the returned node
    // is later placed. Retained nodes must not borrow a disposed provider scope.
    match current_icon_theme_lookup() {
        IconThemeLookup::Provider(theme) => {
            return resolve_named_icon(name, IconSize::Medium, Some(&theme));
        }
        IconThemeLookup::Unscoped => return resolve_named_icon(name, IconSize::Medium, None),
        IconThemeLookup::Root => {}
    }
    // Re-evaluate on the caller's ordinary renders, as the original pure lookup
    // did, without forcing remounts or inserting hooks into the caller's scope.
    let caller_generation = Runtime::try_current()
        .and_then(|runtime| runtime.try_current_scope_id())
        .map_or(0, |_| generation());
    rsx! { RawIconArtwork { name: name.to_owned(), caller_generation } }
}

#[component]
fn RawIconArtwork(name: String, caller_generation: usize) -> Element {
    let _ = caller_generation;
    let theme = use_root_icon_theme_definition();
    resolve_named_icon(&name, IconSize::Medium, theme.as_ref())
}
