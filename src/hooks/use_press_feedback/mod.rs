// Adapted from Astryx usePressFeedback. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod native;

#[cfg(target_arch = "wasm32")]
use self::browser::find_root;
#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::{PressRegistration, cancel_registered_press};
use crate::text::truncation_tooltip::use_truncation_tooltip;

/// Cancel the library-owned press paint for the internal native-event probe.
///
/// The standalone probe compiles the real event-boundary source separately,
/// but it must cancel registrations in this library's registry, not a copy.
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub fn cancel_registered_press_for_probe(root: &DomElement) {
    cancel_registered_press(root);
}

/// DOM bridge data; activation and async operations remain caller-owned.
#[derive(Clone, PartialEq)]
pub(crate) struct PressFeedbackConfig {
    pub id: String,
    pub label: String,
    pub tooltip: Option<String>,
    pub is_icon_only: bool,
    pub is_loading: bool,
    pub is_disabled: bool,
}

/// Mount on an already-rendered pressable root. Activation stays caller-owned.
pub(crate) fn use_press_feedback(config: PressFeedbackConfig) -> EventHandler<MountedEvent> {
    use_press_binding(config, true)
}

/// The renderer adapter also serves explicit-only interest anchors. Keep the
/// existing route flag for callers; Text owns the separate first-interest hook.
pub(crate) fn use_feedback_controller(
    config: PressFeedbackConfig,
    is_truncation: bool,
    should_attach: bool,
) -> EventHandler<MountedEvent> {
    let truncation = use_truncation_tooltip(
        config.id.clone(),
        config.label.clone(),
        is_truncation && should_attach,
    );
    let press = use_press_binding(config, !is_truncation && should_attach);
    EventHandler::new(move |event: MountedEvent| {
        press.call(event.clone());
        truncation.call(event);
    })
}

fn use_press_binding(
    config: PressFeedbackConfig,
    should_attach: bool,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        let owner = use_hook(|| Rc::new(RefCell::new(None::<PressRegistration>)));
        let mut is_mounted = use_signal(|| false);
        let cleanup = owner.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
        let mounted_owner = owner.clone();
        use_effect(use_reactive(
            &(config.clone(), should_attach),
            move |(config, should_attach)| {
                if is_mounted() {
                    sync(&mut owner.borrow_mut(), config, should_attach);
                }
            },
        ));
        EventHandler::new(move |_| {
            sync(
                &mut mounted_owner.borrow_mut(),
                config.clone(),
                should_attach,
            );
            is_mounted.set(true);
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (config, should_attach);
        EventHandler::new(|_| {})
    }
}

#[cfg(target_arch = "wasm32")]
fn sync(owner: &mut Option<PressRegistration>, config: PressFeedbackConfig, should_attach: bool) {
    let root = should_attach.then(|| find_root(&config.id)).flatten();
    if let Some(root) = &root
        && let Some(owner) = owner
            .as_ref()
            .filter(|owner| owner.matches(root, &config.id))
    {
        owner.update(config);
        return;
    }
    drop(owner.take());
    *owner = root.and_then(|root| PressRegistration::attach(&root, config, None, false));
}

/// Opt-in stylesheet for local pressables. Load once and apply one class to the
/// paint owner: `astryx-interaction-overlay--background-color`,
/// `astryx-interaction-overlay--background-image`, or, for caller-owned hover,
/// `astryx-interaction-overlay--pressed-background-color`.
///
/// Load alongside Astryx's theme and shared press animation in `astryx.css`.
pub const INTERACTION_OVERLAY_CSS: &str =
    include_str!("../../utils/use_press_feedback/interaction_overlay.css");

/// Marker and renderer mount binding for a caller-owned pressable surface.
pub struct UsePressFeedback {
    /// Spread on the element that paints the overlay.
    pub attributes: Vec<Attribute>,
    /// Bind to `onmounted` on that same element (or compose with your mount callback).
    pub on_mounted: EventHandler<MountedEvent>,
}

/// Opt a custom local element into Astryx's shared press feedback.
///
/// Compose one class from [`INTERACTION_OVERLAY_CSS`] on the marked element.
/// This hook adds no semantics or activation behavior. Prefer a native button
/// or link where appropriate, and don't call this for Astryx's own controls.
// Keep the internal configured hook's name for existing component callers.
pub fn use_local_press_feedback() -> UsePressFeedback {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = use_hook(|| {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        format!("astryx-local-press-{id}")
    });
    let on_mounted = use_press_feedback(PressFeedbackConfig {
        id: id.clone(),
        label: String::new(),
        tooltip: None,
        is_icon_only: false,
        is_loading: false,
        is_disabled: false,
    });
    UsePressFeedback {
        attributes: vec![
            Attribute::new("data-astryx-pressable", "", None, false),
            Attribute::new("data-astryx-local-press-id", id, None, false),
        ],
        on_mounted,
    }
}
