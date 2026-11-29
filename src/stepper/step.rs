use std::cmp::Ordering;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::component::StepperIndicatorPosition;
use super::stepper_context::{Registration, StepperContext, StepperInternalContext};
use crate::VisuallyHidden;
use crate::i18n::use_message;

/// Built-in visual indicator for a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepIndicatorPreset {
    /// Show a check for a completed step, otherwise its number.
    #[default]
    Auto,
    /// Always show the step number.
    Number,
    /// Omit the indicator.
    None,
}

/// Semantic outcome, independent of the controlled connector progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Accent,
    Success,
    Warning,
    Error,
}

impl StepStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// One step in an ordered progress list. Indices are zero-based.
#[component]
pub fn Step(
    step: usize,
    label: String,
    #[props(default)] description: Option<String>,
    #[props(default)] end_content: Option<Element>,
    #[props(default)] children: Element,
    #[props(default)] indicator: StepIndicatorPreset,
    #[props(default)] is_optional: bool,
    #[props(default = "Optional".to_owned())] optional_label: String,
    #[props(default = "Completed".to_owned())] completed_label: String,
    #[props(default)] is_disabled: bool,
    /// Decorative glyph replacing a built-in indicator (unless the preset is `None`).
    #[props(default)]
    custom_indicator: Option<Element>,
    /// Styles the indicator and exposes semantic outcomes as text.
    #[props(default)]
    status: Option<StepStatus>,
) -> Element {
    let (Some(ctx), Some(internal)) = (
        try_consume_context::<StepperContext>(),
        try_consume_context::<StepperInternalContext>(),
    ) else {
        return VNode::empty();
    };
    let owner = current_scope_id();
    use_drop(move || internal.unregister(owner));
    let settings = (ctx.0)();
    let progress = step.cmp(&settings.active_step);
    let phase = match progress {
        Ordering::Less => "completed",
        Ordering::Equal => "current",
        Ordering::Greater => "upcoming",
    };
    let status_text = match status {
        Some(StepStatus::Error) => Some(use_message("@astryx.step.status.error", "Error")),
        Some(StepStatus::Warning) => Some(use_message("@astryx.step.status.warning", "Warning")),
        Some(StepStatus::Success) => Some(completed_label),
        _ if progress == Ordering::Less => Some(completed_label),
        _ => None,
    };
    let unavailable = use_message("@astryx.step.status.unavailable", "Unavailable");
    let presentation = StepPresentation {
        label,
        description,
        optional_label: (is_optional && !optional_label.trim().is_empty())
            .then_some(optional_label),
        indicator,
        custom_indicator,
        status,
    };
    let is_on_track = settings.indicator_position == StepperIndicatorPosition::OnTrack;
    let is_collapsed = (internal.is_collapsed)();
    let has_indicator = indicator != StepIndicatorPreset::None;
    let marker = presentation.render_indicator(step, progress, is_disabled);
    let copy = presentation.render_label();
    let status_text = status_text.map(|text| rsx! { VisuallyHidden { "{text}" } });
    let description_id = presentation
        .description
        .as_ref()
        .map(|_| format!("astryx-step-{}-description", owner.0));
    let is_filled = if is_on_track {
        progress == Ordering::Less
    } else {
        progress != Ordering::Greater
    };
    let should_animate = if is_on_track {
        settings.animated_from == Some(step)
    } else {
        settings.animated_from.is_some() && progress == Ordering::Equal
    };
    let description = presentation.description.clone();
    internal.register(
        owner,
        Registration {
            index: step,
            is_disabled,
            presentation,
        },
    );
    rsx! {
        li { class: "astryx-step", "data-progress": phase,
            "data-status": status.map(StepStatus::as_str),
            "data-has-indicator": has_indicator.then_some(""),
            "data-disabled": is_disabled.then_some("true"),
            "aria-current": (progress == Ordering::Equal).then_some("step"),
            span { class: "astryx-step__connector", "aria-hidden": "true",
                "data-filled": is_filled.then_some(""), "data-animate": should_animate.then_some(""),
            }
            if is_on_track { {marker.clone()} }
            if is_collapsed {
                VisuallyHidden { {copy} }
                {status_text}
                if is_disabled { VisuallyHidden { "{unavailable}" } }
            } else {
                div { class: "astryx-step__row",
                    if let Some(select) = settings.on_step_click {
                        button { class: "astryx-step__summary", r#type: "button",
                            "aria-disabled": is_disabled.then_some("true"), "aria-describedby": description_id.clone(),
                            onclick: move |_| { if !is_disabled { select.call(step); } },
                            if !is_on_track { {marker} }
                            {copy}
                            {status_text}
                        }
                    } else {
                        div { class: "astryx-step__summary",
                            if !is_on_track { {marker} }
                            {copy}
                            {status_text}
                        }
                    }
                    {end_content}
                }
                if let Some(description) = description {
                    div { class: "astryx-step__description", id: description_id, "{description}" }
                }
            }
            div { class: "astryx-step__content", hidden: is_collapsed, {children} }
        }
    }
}

#[derive(PartialEq)]
pub(super) struct StepPresentation {
    label: String,
    description: Option<String>,
    optional_label: Option<String>,
    indicator: StepIndicatorPreset,
    custom_indicator: Option<Element>,
    status: Option<StepStatus>,
}

impl StepPresentation {
    fn render_label(&self) -> Element {
        rsx! {
            span { class: "astryx-step__label", "{self.label}" }
            if let Some(optional) = &self.optional_label {
                span { class: "astryx-step__optional",
                    span { "aria-hidden": "true", "•" }
                    "{optional}"
                }
            }
        }
    }

    fn render_indicator(&self, step: usize, progress: Ordering, is_disabled: bool) -> Element {
        if self.indicator == StepIndicatorPreset::None {
            return VNode::empty();
        }
        let glyph = (self.indicator == StepIndicatorPreset::Auto && progress != Ordering::Equal)
            .then_some(self.status)
            .flatten();
        let marker = match glyph {
            Some(StepStatus::Success) => "✓".to_owned(),
            Some(StepStatus::Warning) => "!".to_owned(),
            Some(StepStatus::Error) => "×".to_owned(),
            _ if progress == Ordering::Less && self.indicator == StepIndicatorPreset::Auto => {
                "✓".to_owned()
            }
            _ => step.saturating_add(1).to_string(),
        };
        let semantic_tint = if self.custom_indicator.is_some() || progress != Ordering::Greater {
            self.status
        } else {
            glyph.filter(|status| *status != StepStatus::Accent)
        };
        rsx! {
            span { class: "astryx-step__indicator", "aria-hidden": "true",
                "data-status": semantic_tint.map(StepStatus::as_str),
                "data-current": (progress == Ordering::Equal).then_some(""),
                "data-disabled": is_disabled.then_some(""),
                if let Some(custom) = self.custom_indicator.clone() { {custom} } else { "{marker}" }
            }
        }
    }

    pub fn compact_summary(
        &self,
        step: usize,
        position: StepperIndicatorPosition,
        is_disabled: bool,
    ) -> Element {
        rsx! {
            div { class: "astryx-step__summary", "data-disabled": is_disabled.then_some("true"),
                if position == StepperIndicatorPosition::Separated {
                    {self.render_indicator(step, Ordering::Equal, is_disabled)}
                }
                {self.render_label()}
            }
            if let Some(description) = &self.description {
                span { class: "astryx-step__description", "{description}" }
            }
        }
    }
}
