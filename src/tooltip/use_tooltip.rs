// Adapted from Astryx Tooltip/useTooltip. See THIRD_PARTY_NOTICES.md.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use super::component::{TooltipAnchor, TooltipOptions, TooltipWithOptions};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::{LayerPlacement, PopoverAlignment};

pub(crate) const TRUNCATION_PRESENTATION: Asset = asset!("/src/tooltip/truncation_presentation.js");
pub(crate) const TRUNCATION_LAYER_PRESENTATION: Asset =
    asset!("/src/layer/truncation_presentation_module.js");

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

const HELD_STATE_CONTROLLER: &str = r#"
const id = await dioxus.recv();
const tip = document.getElementById(id);
if (!tip) return;
let previous = false;
const report = () => {
  const next = tip.isConnected && tip.dataset.tooltipHeldVisible === 'true' && tip.matches(':popover-open');
  if (next !== previous) { previous = next; dioxus.send(next); }
};
const observer = new MutationObserver(report);
observer.observe(tip, {attributes:true, attributeFilter:['data-tooltip-held-visible']});
try { report(); await dioxus.recv(); } finally { observer.disconnect(); }
"#;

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
///
/// Use brief labels for icon buttons, truncated text, abbreviations, and compact
/// controls. Keep an independent accessible name on controls. Tooltip content
/// must not contain actions or links: use Popover or HoverCard instead. Prefer
/// Tooltip for ordinary wrapping and InfoTip for an information-icon pattern.
#[derive(Clone, PartialEq)]
pub struct TooltipHandle {
    /// Combined positioning/interaction binding: assign this DOM ID to the trigger.
    /// This is the ID-based Dioxus equivalent of the upstream combined `ref`.
    pub trigger_id: String,
    /// CSS anchor name used while the tooltip is visible.
    pub anchor_id: String,
    /// Tooltip ID to compose into the trigger's `aria-describedby`.
    /// Toggle triggers also use this for `aria-controls`.
    pub described_by: String,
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

    /// Render with per-surface placement/alignment overrides, never custom positioning.
    /// No positioning opt-out is accepted; the surface always remains anchored.
    pub fn render_tooltip_with_options(
        &self,
        content: Element,
        options: TooltipRenderOptions,
    ) -> Element {
        let mut handle = self.clone();
        if let Some(placement) = options.placement {
            handle.options.placement = placement;
        }
        if let Some(alignment) = options.alignment {
            handle.options.alignment = alignment;
        }
        handle.render_tooltip(content)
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

/// Per-render positioning overrides. Custom positioning is intentionally excluded.
///
/// ```compile_fail
/// use astryx_dioxus::TooltipRenderOptions;
/// let options = TooltipRenderOptions {
///     positioning: false,
///     ..Default::default()
/// };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipRenderOptions {
    /// Override the hook's placement for this surface.
    pub placement: Option<LayerPlacement>,
    /// Override the hook's alignment for this surface.
    pub alignment: Option<PopoverAlignment>,
}

/// Set up one tooltip around a caller-rendered trigger and sibling surface.
/// Existing description IDs are preserved by the mounted bridge. Callers can
/// also compose `described_by` declaratively (including during SSR).
///
/// IDs are stable for the mounted hook and unique within this running instance.
/// The process-local allocator does not guarantee matching server/client IDs
/// during hydration or across independently loaded application instances.
pub fn use_tooltip(options: TooltipOptions) -> TooltipHandle {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    // Allocate once per hook, not per scope: sibling calls can share a scope.
    let instance_id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let described_by = format!("astryx-tooltip-hook-{instance_id}");
    TooltipHandle {
        trigger_id: format!("astryx-tooltip-trigger-{instance_id}"),
        anchor_id: format!("--{described_by}"),
        described_by,
        controller: use_signal(|| None),
        options,
    }
}

pub(super) fn use_standalone_tooltip(
    id: String,
    handle: Option<TooltipHandle>,
    mut is_hold_visible: Signal<bool>,
    on_open_change: Option<EventHandler<bool>>,
) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut held_controller = use_signal(|| None::<document::Eval>);
    let report = use_callback(move |is_open| {
        if let Some(handler) = on_open_change {
            handler.call(is_open);
        }
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("dispose");
        }
        if let Some(eval) = *held_controller.peek() {
            let _ = eval.send("dispose");
        }
    });
    let external = handle.map(|handle| handle.controller);
    use_callback(move |_: MountedEvent| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send("dispose");
        }
        let mut eval = document::eval(&format!(
            "{INPUT_STREAM_CONTROLLER}\n{STANDALONE_TOOLTIP_CONTROLLER}"
        ));
        if eval.send(&id).is_err() {
            return;
        }
        controller.set(Some(eval));
        if let Some(mut external) = external {
            external.set(Some(eval));
            if let Some(previous) = *held_controller.peek() {
                let _ = previous.send("dispose");
            }
            let mut held = document::eval(HELD_STATE_CONTROLLER);
            if held.send(&id).is_ok() {
                held_controller.set(Some(held));
                spawn(async move {
                    while let Ok(is_active) = held.recv::<bool>().await {
                        is_hold_visible.set(is_active);
                    }
                });
            }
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
