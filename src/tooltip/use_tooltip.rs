// Adapted from Astryx Tooltip/useTooltip. See THIRD_PARTY_NOTICES.md.

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::component::{TooltipAnchor, TooltipOptions, TooltipWithOptions};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};

pub(crate) const TRUNCATION_PRESENTATION: Asset = asset!("/src/tooltip/truncation_presentation.js");
pub(crate) const TRUNCATION_LAYER_PRESENTATION: Asset =
    asset!("/src/layer/truncation_presentation.js");

pub(crate) const TOOLTIP_CONTROLLER: &str = concat!(
    include_str!("../private_attributes/layer_root.js"),
    "\n",
    include_str!("../layer/layer_surface_press.js"),
    "\n",
    include_str!("../utils/trigger_focus.js"),
    "\n",
    include_str!("../layer/gesture_counter.js"),
    "\n",
    include_str!("../layer/use_touch_trigger.js"),
    "\n",
    include_str!("../text/truncation_tooltip.js"),
    "\n",
    include_str!("use_tooltip.js")
);

const STANDALONE_TOOLTIP_CONTROLLER: &str = concat!(
    include_str!("../private_attributes/layer_root.js"),
    "\n",
    include_str!("../layer/layer_surface_press.js"),
    "\n",
    include_str!("../utils/trigger_focus.js"),
    "\n",
    include_str!("../layer/gesture_counter.js"),
    "\n",
    include_str!("../layer/use_touch_trigger.js"),
    "\n",
    include_str!("use_tooltip.js"),
    "\n",
    include_str!("standalone_tooltip.js")
);

/// One caller-owned trigger and tooltip, with optional programmatic control.
#[derive(Clone, PartialEq)]
pub struct TooltipHandle {
    /// Assign this ID to the element that anchors the tooltip.
    pub trigger_id: String,
    controller: Signal<Option<document::Eval>>,
    options: TooltipOptions,
}

impl TooltipHandle {
    /// Render short noninteractive help as a sibling of the caller-owned trigger.
    pub fn render_tooltip(&self, content: Element) -> Element {
        rsx! {
            TooltipWithOptions {
                anchor: TooltipAnchor::External(self.trigger_id.clone()),
                options: self.options.clone(),
                controller: self.clone(),
                content: Some(content),
            }
        }
    }

    /// Hold open until dismissed or hidden. In controlled mode, request opening.
    pub fn show(&self) {
        self.send("show");
    }

    /// Close or, in controlled mode, request closing.
    pub fn hide(&self) {
        self.send("hide");
    }

    fn send(&self, command: &str) {
        if let Some(eval) = *self.controller.peek() {
            let _ = eval.send(command);
        }
    }
}

/// Set up one tooltip around a caller-rendered trigger and sibling surface.
pub fn use_tooltip(options: TooltipOptions) -> TooltipHandle {
    TooltipHandle {
        trigger_id: use_hook(|| format!("astryx-tooltip-trigger-{}", current_scope_id().0)),
        controller: use_signal(|| None),
        options,
    }
}

pub(super) fn use_standalone_tooltip(
    id: String,
    handle: Option<TooltipHandle>,
    on_open_change: Option<EventHandler<bool>>,
) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    let report = use_callback(move |is_open| {
        if let Some(handler) = on_open_change {
            handler.call(is_open);
        }
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("dispose");
        }
    });
    let external = handle.map(|handle| handle.controller);
    use_callback(move |_: MountedEvent| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("dispose");
        }
        let mut eval = document::eval(STANDALONE_TOOLTIP_CONTROLLER);
        if eval.send(&id).is_err() {
            return;
        }
        controller.set(Some(eval));
        if let Some(mut external) = external {
            external.set(Some(eval));
        }
        spawn(async move {
            while let Ok(is_open) = eval.recv::<bool>().await {
                report.call(is_open);
            }
        });
    })
}

/// Existing Button and Link may render this sibling for an explicit String
/// tooltip. Compose `{id}-tooltip` into aria-describedby unless it repeats the
/// accessible name; the DOM bridge preserves caller descriptions and reconciles
/// actual rendered names on mount. This is not the public Tooltip component.
pub(crate) fn tooltip_element(id: &str, tooltip: Option<&str>) -> Element {
    rsx! {
        if let Some(tooltip) = tooltip {
            div {
                id: format!("{id}-tooltip"),
                class: "astryx-tooltip astryx-button-tooltip",
                role: "tooltip",
                popover: "manual",
                "{tooltip}"
            }
        }
    }
}

/// Text integration: call unconditionally, with `is_enabled = max_lines > 0`,
/// and put `data-astryx-truncation-id=id` on the Text root.
/// Compose the returned handler into onmounted. No tab stop is added here;
/// Text owns its keyboard-interest/tabindex policy. Hover, tap and focus within
/// the trigger reveal actual width/height overflow on interest only.
/// After first interest, Text tips retain a closed layer and its description.
/// Button's private cut-label adapter remains undescribed.
pub(crate) fn use_truncation_tooltip(
    id: String,
    text: String,
    is_enabled: bool,
) -> EventHandler<MountedEvent> {
    use_feedback_controller(
        PressFeedbackConfig {
            id,
            label: text,
            tooltip: None,
            is_icon_only: false,
            is_loading: false,
            is_disabled: false,
        },
        true,
        is_enabled,
    )
}
