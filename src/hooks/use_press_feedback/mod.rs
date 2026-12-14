// Adapted from Astryx usePressFeedback. See THIRD_PARTY_NOTICES.md.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use crate::tooltip::use_tooltip::{
    TOOLTIP_CONTROLLER, TRUNCATION_LAYER_PRESENTATION, TRUNCATION_PRESENTATION,
};
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;

pub(crate) const PRESS_FEEDBACK_CONTROLLER: &str = concat!(
    include_str!("../../motion/theme_timing.js"),
    "\n",
    include_str!("press_feedback.js")
);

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

type WireConfig = (String, String, Option<String>, bool, bool, bool, bool);

fn start_controller(config: &WireConfig) -> document::Eval {
    let controller = document::eval(&format!(
        "{INPUT_STREAM_CONTROLLER}\nconst truncationPresentationUrls = ['{}', '{}'];\n{}\n{}\n{}",
        TRUNCATION_PRESENTATION,
        TRUNCATION_LAYER_PRESENTATION,
        TOOLTIP_CONTROLLER,
        PRESS_FEEDBACK_CONTROLLER,
        include_str!("use_press_feedback.js"),
    ));
    let _ = controller.send(config.clone());
    controller
}

/// Mount on a pressable root. Link uses data-astryx-feedback-id; Button retains
/// data-astryx-button-id. This hook neither guards activation nor paints geometry.
pub(crate) fn use_press_feedback(config: PressFeedbackConfig) -> EventHandler<MountedEvent> {
    use_feedback_controller(config, false, true)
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

/// Tooltip-only anchors can remain entirely unregistered while disabled. Changing
/// that option after mount installs/disposes the controller without remounting Text.
pub(crate) fn use_feedback_controller(
    config: PressFeedbackConfig,
    is_truncation: bool,
    should_attach: bool,
) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut is_mounted = use_signal(|| false);
    use_drop(move || {
        if let Some(controller) = *controller.peek() {
            let _ = controller.send("dispose");
        }
    });
    let config = (
        config.id,
        config.label,
        config.tooltip.filter(|text| !text.trim().is_empty()),
        config.is_icon_only,
        config.is_loading,
        config.is_disabled,
        is_truncation,
    );
    use_effect(use_reactive(
        &(config.clone(), should_attach),
        move |(config, should_attach)| {
            if !is_mounted() {
                return;
            }
            let previous = *controller.peek();
            if !should_attach {
                if let Some(previous) = previous {
                    let _ = previous.send("dispose");
                    controller.set(None);
                }
                return;
            }
            if let Some(previous) = previous {
                let _ = previous.send(config);
            } else {
                controller.set(Some(start_controller(&config)));
            }
        },
    ));
    EventHandler::new(move |_| {
        if let Some(previous) = *controller.peek() {
            let _ = previous.send("dispose");
        }
        controller.set(should_attach.then(|| start_controller(&config)));
        is_mounted.set(true);
    })
}
