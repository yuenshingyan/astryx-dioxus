use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::stepper_context::{Settings, StepperContext, StepperInternalContext};
use crate::i18n::use_message;
use crate::{ButtonVariant, IconButton};

/// Direction of the ordered progress track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Spacing around step labels and content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

impl StepperDensity {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Balanced => "balanced",
            Self::Spacious => "spacious",
        }
    }
}

/// Location of the indicators relative to the connector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperIndicatorPosition {
    #[default]
    Separated,
    OnTrack,
}

/// What appears beneath a collapsed horizontal track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperCollapsedVariant {
    /// Current label and, if navigation is enabled, Previous and Next controls.
    #[default]
    WithLabelAndControls,
    /// Current label without controls.
    WithLabel,
    /// Track only; step names are still available to assistive technology.
    HiddenLabel,
}

/// Configuration for horizontal layout. Vertical steppers ignore these options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepperHorizontalOptions {
    /// Available CSS pixels per step below which the track collapses. Zero disables collapse.
    pub minimum_step_width: f64,
    /// Presentation used below the width threshold.
    pub collapsed_variant: StepperCollapsedVariant,
}

const DEFAULT_MIN_STEP_WIDTH: f64 = 112.0;

impl Default for StepperHorizontalOptions {
    fn default() -> Self {
        Self {
            minimum_step_width: DEFAULT_MIN_STEP_WIDTH,
            collapsed_variant: StepperCollapsedVariant::default(),
        }
    }
}

/// Ordered, caller-controlled progress with optional navigation between steps.
#[component]
pub fn Stepper(
    active_step: usize,
    children: Element,
    /// Accessible name; an empty value uses the localized “Progress” fallback.
    #[props(default)]
    label: String,
    #[props(default)] orientation: StepperOrientation,
    #[props(default)] on_step_click: Option<EventHandler<usize>>,
    #[props(default)] density: StepperDensity,
    #[props(default)] indicator_position: StepperIndicatorPosition,
    #[props(default)] horizontal_options: StepperHorizontalOptions,
) -> Element {
    let fallback = use_message("@astryx.stepper.label", "Progress");
    let label = if label.trim().is_empty() {
        fallback
    } else {
        label
    };
    // Only transitions after mount have a preceding span to animate.
    let history = use_hook(|| Rc::new(Cell::new((active_step, None::<usize>))));
    let (last, animated_from) = history.get();
    let animated_from = if last != active_step {
        let animated_from = (last.checked_add(1) == Some(active_step)).then_some(last);
        history.set((active_step, animated_from));
        animated_from
    } else {
        animated_from
    };
    let settings = Settings {
        active_step,
        animated_from,
        indicator_position,
        on_step_click,
    };
    let StepperContext(mut ctx) =
        use_context_provider(|| StepperContext(Signal::new(settings.clone())));
    if *ctx.peek() != settings {
        ctx.set(settings);
    }
    let mut internal = use_context_provider(|| StepperInternalContext {
        is_collapsed: Signal::new(false),
        steps: Signal::new(HashMap::new()),
    });
    let is_horizontal = orientation == StepperOrientation::Horizontal;
    let (id, width, onmounted) = use_track_width(is_horizontal);
    let step_count = if is_horizontal {
        internal.steps.read().len()
    } else {
        0
    };
    let minimum = horizontal_options.minimum_step_width;
    let minimum = if minimum.is_finite() && minimum >= 0.0 {
        minimum
    } else {
        DEFAULT_MIN_STEP_WIDTH
    };
    let is_collapsed =
        is_horizontal && width > 0.0 && step_count > 0 && width < minimum * step_count as f64;
    if *internal.is_collapsed.peek() != is_collapsed {
        internal.is_collapsed.set(is_collapsed);
    }
    let direction = if is_horizontal {
        "horizontal"
    } else {
        "vertical"
    };
    let placement = match indicator_position {
        StepperIndicatorPosition::Separated => "separated",
        StepperIndicatorPosition::OnTrack => "on-track",
    };
    let density = density.as_str();
    let list = rsx! {
        ol { class: "astryx-stepper", role: "list", "aria-label": label,
            "data-orientation": direction, "data-indicator-position": placement, "data-density": density,
            "data-collapsed": is_collapsed.then_some(""), "data-stepper-measure": id, onmounted,
            {children}
        }
    };
    if !is_horizontal {
        return list;
    }

    let variant = horizontal_options.collapsed_variant;
    let summary = if is_collapsed && variant != StepperCollapsedVariant::HiddenLabel {
        let steps = internal.steps.read();
        steps
            .values()
            .find(|step| step.index == active_step)
            .map(|step| {
                step.presentation
                    .compact_summary(active_step, indicator_position, step.is_disabled)
            })
    } else {
        None
    };
    let controls =
        on_step_click.filter(|_| variant == StepperCollapsedVariant::WithLabelAndControls);
    let previous_label = use_message("@astryx.stepper.previousStep", "Previous step");
    let next_label = use_message("@astryx.stepper.nextStep", "Next step");
    rsx! {
        div { class: "astryx-stepper-frame",
            {list}
            if is_collapsed && variant != StepperCollapsedVariant::HiddenLabel {
                div { class: "astryx-stepper-summary", "data-density": density,
                    if let Some(select) = controls {
                        {render_control(internal, active_step, false, previous_label, select)}
                    }
                    div { class: "astryx-stepper-summary__body", "aria-hidden": "true", {summary} }
                    if let Some(select) = controls {
                        {render_control(internal, active_step, true, next_label, select)}
                    }
                }
            }
        }
    }
}

fn render_control(
    ctx: StepperInternalContext,
    active_step: usize,
    is_next: bool,
    label: String,
    select: EventHandler<usize>,
) -> Element {
    let path = if is_next {
        "m6 3 5 5-5 5"
    } else {
        "m10 3-5 5 5 5"
    };
    rsx! {
        IconButton {
            variant: ButtonVariant::Ghost,
            label: label.clone(), tooltip: label,
            is_disabled: ctx.adjacent(active_step, is_next).is_none(),
            onclick: move |_| {
                if let Some(index) = ctx.adjacent(active_step, is_next) {
                    select.call(index);
                }
            },
            icon: rsx! {
                svg { class: "astryx-stepper-summary__chevron", view_box: "0 0 16 16", fill: "none",
                    path { d: path, stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                }
            },
        }
    }
}

fn use_track_width(is_horizontal: bool) -> (String, f64, EventHandler<MountedEvent>) {
    let id = use_hook(|| current_scope_id().0.to_string());
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut is_mounted = use_signal(|| false);
    let mut width = use_signal(|| 0.0_f64);
    use_drop(move || {
        if let Some(controller) = *controller.peek() {
            let _ = controller.send("dispose");
        }
    });
    use_effect(use_reactive(
        (&id, &is_horizontal),
        move |(id, is_horizontal)| {
            if !is_mounted() {
                return;
            }
            let previous = *controller.peek();
            if let Some(previous) = previous {
                let _ = previous.send("dispose");
                controller.set(None);
            }
            width.set(0.0);
            if is_horizontal {
                let mut observer = document::eval(concat!(
                    include_str!("../utils/shared_resize_observer.js"),
                    "\n",
                    include_str!("observe_track_width.js"),
                ));
                let _ = observer.send(id);
                controller.set(Some(observer));
                spawn(async move {
                    while let Ok(next) = observer.recv::<f64>().await {
                        if next != *width.peek() {
                            width.set(next);
                        }
                    }
                });
            }
        },
    ));
    (
        id,
        width(),
        EventHandler::new(move |_| is_mounted.set(true)),
    )
}
