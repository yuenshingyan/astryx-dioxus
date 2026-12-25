// Adapted from Astryx useEntryAnimation. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

#[cfg(any(target_arch = "wasm32", test))]
mod duration;
#[cfg(target_arch = "wasm32")]
mod web;

/// The motion to play when an element enters.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EntryAnimationPreset {
    /// Fade in while sliding down from above. The default.
    #[default]
    SlideDown,
    /// Fade in while sliding up from below.
    SlideUp,
    /// Fade in without changing position or scale.
    FadeIn,
    /// Fade in while scaling up from 95%.
    ScaleIn,
}

/// Entry motion that can be composed with a node's normal classes and styles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EntryAnimationStyle(EntryAnimationPreset);

impl EntryAnimationStyle {
    /// Apply the entry motion to this node from its `onmounted` handler.
    ///
    /// The browser reads the Astryx tokens from the node's theme scope. Reduced
    /// motion preferences suppress the animation. This does not edit the node's
    /// class or inline style attributes.
    pub fn apply_on_mount(self, event: &MountedEvent) {
        #[cfg(target_arch = "wasm32")]
        web::apply(self.0, event);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (self, event);
    }
}

/// Enable entry animations below a Dioxus application root.
///
/// Call once in the root component, on both the server and the client. The
/// scope arms only after the root commits and the browser has had a chance to
/// paint. Do not put it inside the conditional subtree that should animate.
pub fn use_entry_animation_scope() {
    #[cfg(target_arch = "wasm32")]
    web::use_paint_gate();
}

/// Return entry motion for a component mounted after its root's first paint.
///
/// Pass `None` for [`EntryAnimationPreset::SlideDown`]. Call this inside the
/// component that is inserted, not in a parent that stays mounted. Server
/// renders, initial client renders (including hydration), and components with
/// no [`use_entry_animation_scope`] ancestor return `None`. This decision is
/// held for the component's lifetime; rerendering initial content cannot make
/// it enter later.
///
/// Mount-only animation currently supports the WebAssembly browser renderer.
pub fn use_entry_animation(preset: Option<EntryAnimationPreset>) -> Option<EntryAnimationStyle> {
    #[cfg(target_arch = "wasm32")]
    let is_eligible = use_hook(web::is_paint_complete);
    #[cfg(not(target_arch = "wasm32"))]
    let is_eligible = false;

    is_eligible.then_some(EntryAnimationStyle(preset.unwrap_or_default()))
}
