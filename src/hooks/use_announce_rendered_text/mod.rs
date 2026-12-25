// Adapted from Astryx useAnnounceRenderedText. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod utterance;

#[cfg(target_arch = "wasm32")]
use browser::use_browser_reader;

/// Announces rendered content once per appearance/text change, politely.
///
/// `root_selector` must uniquely identify the live root across renders (including
/// root-tag changes). Attach the returned handler to that root's `onmounted`.
/// `is_active` is the caller's announcement policy, not merely DOM visibility:
/// composed/legacy-silent indicators pass false. The accessible fallback is used
/// only when the root contains no readable text or `aria-labelledby` name.
///
/// Text present during page load or the initial hydration render is remembered
/// silently. Hidden roots re-arm; DOM-only reveals are read on the next owner
/// render. There is no polling or subscription to child mutations.
pub(crate) fn use_announce_rendered_text(
    root_selector: String,
    is_active: bool,
    fallback_text: String,
) -> EventHandler<MountedEvent> {
    use_announce_rendered_text_on_occasion(root_selector, is_active, fallback_text, String::new())
}

/// Re-announces unchanged rendered words when a new source-owned occasion settles.
/// Existing callers keep their appearance/text-change deduplication policy.
pub(crate) fn use_announce_rendered_text_on_occasion(
    root_selector: String,
    is_active: bool,
    fallback_text: String,
    occasion: String,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_reader(root_selector, is_active, fallback_text, occasion)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (root_selector, is_active, fallback_text, occasion);
        use_callback(|_: MountedEvent| {})
    }
}
