use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::{
    Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, SizeValue, VisuallyHidden,
};

/// Axis of a slider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderOrientation {
    /// Start-to-end inline axis, following the document direction.
    #[default]
    Horizontal,
    /// Bottom-to-top axis.
    Vertical,
}

/// Presentation of the slider's current value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderValueDisplay {
    /// Show the value above or beside the active thumb.
    #[default]
    Tooltip,
    /// Show a persistent caption beside the scale.
    Text,
    /// Do not show a separate value caption.
    None,
}

/// A visual tick at a value on the slider's scale.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderMark {
    /// Mark position. Non-finite and out-of-range values are ignored.
    pub value: f64,
    /// Optional visible caption. Marks do not change the slider's step or accessible name.
    pub label: Option<String>,
}

/// A controlled single-thumb slider. Use [`SliderWithOptions`] for validation or
/// label help, or [`SliderRange`] to select two bounds.
#[component]
pub fn Slider(
    label: String,
    value: f64,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default)] orientation: SliderOrientation,
    #[props(default)] marks: Vec<SliderMark>,
    #[props(default)] value_display: SliderValueDisplay,
    /// Formats the value for display and assistive technology.
    #[props(default)]
    format_value: Option<Callback<f64, String>>,
    #[props(default)] on_change: Option<EventHandler<f64>>,
    #[props(default)] on_change_end: Option<EventHandler<f64>>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] width: Option<SizeValue>,
) -> Element {
    rsx! {
        SliderWithOptions { label, value, min, max, step, orientation, marks, value_display,
            format_value, on_change, on_change_end, html_name, description, is_label_hidden,
            is_disabled, width,
        }
    }
}

/// A controlled single-thumb slider with field validation and explanatory help.
#[component]
pub fn SliderWithOptions(
    label: String,
    value: f64,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default)] orientation: SliderOrientation,
    #[props(default)] marks: Vec<SliderMark>,
    #[props(default)] value_display: SliderValueDisplay,
    #[props(default)] format_value: Option<Callback<f64, String>>,
    #[props(default)] on_change: Option<EventHandler<f64>>,
    #[props(default)] on_change_end: Option<EventHandler<f64>>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_optional: bool,
    #[props(default)] is_required: bool,
    /// Short help shown next to the field label.
    #[props(default)]
    label_tooltip: Option<String>,
    /// Reason shown on hover or focus when disabled; keeps the thumb focusable.
    #[props(default)]
    disabled_message: Option<String>,
    /// Validation severity and optional detached message.
    #[props(default)]
    status: Option<FieldStatusInput>,
) -> Element {
    let Some(scale) = Scale::new(min, max, step, Values::Single(value), 0) else {
        return VNode::empty();
    };
    rsx! {
        SliderControl { label, scale, orientation, marks, value_display, format_value,
            on_change: move |values: Values| { if let (Values::Single(value), Some(handler)) = (values, on_change) { handler.call(value); } },
            on_change_end: move |values: Values| { if let (Values::Single(value), Some(handler)) = (values, on_change_end) { handler.call(value); } },
            html_name, description, is_label_hidden, is_disabled, width, is_optional,
            is_required, label_tooltip, disabled_message, status,
        }
    }
}

/// A controlled two-thumb slider. The value and callbacks carry `[lower, upper]`.
#[component]
pub fn SliderRange(
    label: String,
    value: [f64; 2],
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    /// Minimum gap between the thumbs, measured in whole steps.
    #[props(default)]
    min_steps_between_thumbs: u32,
    #[props(default)] orientation: SliderOrientation,
    #[props(default)] marks: Vec<SliderMark>,
    #[props(default)] value_display: SliderValueDisplay,
    #[props(default)] format_value: Option<Callback<f64, String>>,
    #[props(default)] on_change: Option<EventHandler<[f64; 2]>>,
    #[props(default)] on_change_end: Option<EventHandler<[f64; 2]>>,
    /// Both values are submitted under this name, in lower-to-upper order.
    #[props(default)]
    html_name: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_optional: bool,
    #[props(default)] is_required: bool,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] status: Option<FieldStatusInput>,
) -> Element {
    let Some(scale) = Scale::new(
        min,
        max,
        step,
        Values::Range(value),
        min_steps_between_thumbs,
    ) else {
        return VNode::empty();
    };
    rsx! {
        SliderControl { label, scale, orientation, marks, value_display, format_value,
            on_change: move |values: Values| { if let (Values::Range(value), Some(handler)) = (values, on_change) { handler.call(value); } },
            on_change_end: move |values: Values| { if let (Values::Range(value), Some(handler)) = (values, on_change_end) { handler.call(value); } },
            html_name, description, is_label_hidden, is_disabled, width, is_optional,
            is_required, label_tooltip, disabled_message, status,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Values {
    Single(f64),
    Range([f64; 2]),
}

impl Values {
    fn as_slice(&self) -> &[f64] {
        match self {
            Self::Single(value) => std::slice::from_ref(value),
            Self::Range(values) => values,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Scale {
    min: f64,
    max: f64,
    step: f64,
    gap: f64,
    values: Values,
}

impl Scale {
    fn new(min: f64, max: f64, step: f64, values: Values, gap_steps: u32) -> Option<Self> {
        if ![min, max, step].into_iter().all(f64::is_finite)
            || max < min
            || step <= 0.0
            || !values.as_slice().iter().all(|value| value.is_finite())
        {
            return None;
        }
        let gap = (f64::from(gap_steps) * step).min(max - min).min(f64::MAX);
        let values = match values {
            Values::Single(value) => Values::Single(value.clamp(min, max)),
            Values::Range([lower, upper]) => {
                let start = lower.min(upper).clamp(min, (max - gap).max(min));
                let end = lower.max(upper).clamp((start + gap).min(max), max);
                Values::Range([start, end])
            }
        };
        Some(Self {
            min,
            max,
            step,
            gap,
            values,
        })
    }

    fn bounds(self, index: usize) -> (f64, f64) {
        match self.values {
            Values::Range([_, upper]) if index == 0 => (self.min, (upper - self.gap).max(self.min)),
            Values::Range([lower, _]) => ((lower + self.gap).min(self.max), self.max),
            Values::Single(_) => (self.min, self.max),
        }
    }

    fn changed_values(self, index: usize, event: FormEvent) -> Option<Values> {
        let value = event
            .value()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())?;
        let (min, max) = self.bounds(index);
        let value = value.clamp(min, max);
        Some(match self.values {
            Values::Single(_) => Values::Single(value),
            Values::Range(mut values) => {
                values[index] = value;
                Values::Range(values)
            }
        })
    }

    fn changed_range(self, event: FormEvent) -> Option<Values> {
        let value = event.value();
        let (lower, upper) = value.split_once(',')?;
        let lower = lower.parse::<f64>().ok()?;
        let upper = upper.parse::<f64>().ok()?;
        let bounds = self.min..=self.max;
        if !bounds.contains(&lower) || !bounds.contains(&upper) || lower > upper {
            return None;
        }
        if lower > (self.max - self.gap).max(self.min) || upper < (lower + self.gap).min(self.max) {
            return None;
        }
        Some(Values::Range([lower, upper]))
    }

    fn progress(self, value: f64) -> f64 {
        let span = self.max - self.min;
        if span == 0.0 {
            0.0
        } else if span.is_finite() {
            (value - self.min) / span
        } else {
            (value / 2.0 - self.min / 2.0) / (self.max / 2.0 - self.min / 2.0)
        }
    }
}

#[component]
fn SliderControl(
    label: String,
    scale: Scale,
    orientation: SliderOrientation,
    marks: Vec<SliderMark>,
    value_display: SliderValueDisplay,
    format_value: Option<Callback<f64, String>>,
    on_change: EventHandler<Values>,
    on_change_end: EventHandler<Values>,
    html_name: Option<String>,
    description: Option<String>,
    is_label_hidden: bool,
    is_disabled: bool,
    width: Option<SizeValue>,
    is_optional: bool,
    is_required: bool,
    label_tooltip: Option<String>,
    disabled_message: Option<String>,
    status: Option<FieldStatusInput>,
) -> Element {
    let id = use_hook(|| format!("astryx-slider-{}", current_scope_id().0));
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let style = width
        .map(|size| size.as_css().map(|width| format!("inline-size:{width}")))
        .transpose()?
        .unwrap_or_default();
    let label_id = format!("{id}-label");
    let track_id = format!("{id}-track");
    let mount_id = track_id.clone();
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-description"));
    let disabled_reason = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let reason_id = disabled_reason.as_ref().map(|_| format!("{id}-reason"));
    let required = use_resolved_required(is_required, is_optional)
        .then(|| use_message("@astryx.field.required", "Required"));
    let required_id = required.as_ref().map(|_| format!("{id}-required"));
    let status_id = status.as_ref().and_then(|status| {
        status.message.as_ref().filter(|text| !text.is_empty())?;
        Some(
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status")),
        )
    });
    let described_by = [&description_id, &status_id, &required_id, &reason_id]
        .into_iter()
        .filter_map(Option::as_deref)
        .collect::<Vec<_>>()
        .join(" ");
    let status_type = status.as_ref().map(|status| status.status_type);
    let is_range = matches!(scale.values, Values::Range(_));
    let is_vertical = orientation == SliderOrientation::Vertical;
    let values = scale.values.as_slice();
    let fill_start = if is_range { values[0] } else { scale.min };
    let fill_end = values[values.len() - 1];
    let fill_start_position = if is_range {
        position(scale.progress(fill_start))
    } else {
        "0px".into()
    };
    let fill_end_position = position(scale.progress(fill_end));
    let marks: Vec<_> = marks
        .into_iter()
        .filter(|mark| (scale.min..=scale.max).contains(&mark.value))
        .collect();
    let has_mark_labels = marks
        .iter()
        .any(|mark| mark.label.as_ref().is_some_and(|label| !label.is_empty()));
    let formatted: Vec<_> = values
        .iter()
        .map(|&value| {
            format_value
                .map(|format| format.call(value))
                .filter(|text| !text.trim().is_empty())
        })
        .collect();
    let displays: Vec<_> = values
        .iter()
        .zip(&formatted)
        .map(|(value, formatted)| formatted.clone().unwrap_or_else(|| value.to_string()))
        .collect();
    let caption = (value_display == SliderValueDisplay::Text).then(|| displays.join(" – "));
    let thumb_names = is_range.then(|| {
        [
            use_message("@astryx.slider.minimumThumb", "Minimum value"),
            use_message("@astryx.slider.maximumThumb", "Maximum value"),
        ]
    });
    rsx! {
        Field { label, input_id: id.clone(), label_id: label_id.clone(), is_group_label: is_range,
            is_label_hidden, is_disabled, is_optional, is_required, label_tooltip, description, description_id,
            status, status_variant: FieldStatusPlacement::Detached, class: "astryx-slider", style,
            if let Some(required) = required { VisuallyHidden { id: required_id, "{required}" } }
            if let Some(name) = html_name.filter(|_| !is_disabled) {
                for (index, value) in values.iter().enumerate() {
                    input { key: "{index}", r#type: "hidden", name: name.clone(), value: value.to_string() }
                }
            }
            div { class: "astryx-slider__value-row", "data-caption": caption.is_some().then_some("true"),
                div { class: "astryx-slider__scale", id: track_id,
                    role: is_range.then_some("group"), aria_labelledby: is_range.then_some(label_id),
                    "data-vertical": is_vertical.then_some("true"), "data-disabled": is_disabled.then_some("true"),
                    "data-status": status_type.map(InputStatusType::as_str), "data-mark-labels": has_mark_labels.then_some("true"),
                    "data-min": scale.min.to_string(), "data-max": scale.max.to_string(), "data-step": scale.step.to_string(),
                    onmounted: move |_| {
                        if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                        let eval = document::eval(include_str!("sync_slider.js"));
                        let _ = eval.send(mount_id.clone());
                        controller.set(Some(eval));
                    },
                    if is_range {
                        // A reversal from coincident thumbs updates both values in one event.
                        span { class: "astryx-slider__range-event", hidden: true,
                            oninput: move |event| {
                                if !is_disabled && let Some(next) = scale.changed_range(event) && next != scale.values {
                                    on_change.call(next);
                                }
                            },
                            onchange: move |event| {
                                if !is_disabled && let Some(next) = scale.changed_range(event) {
                                    on_change_end.call(next);
                                }
                            },
                        }
                    }
                    span { class: "astryx-slider__rail", aria_hidden: "true",
                        span { class: "astryx-slider__fill", style: "--_fill-start:{fill_start_position};--_fill-end:{fill_end_position}" }
                    }
                    if !marks.is_empty() {
                        div { class: "astryx-slider__marks", aria_hidden: "true",
                            for (index, mark) in marks.into_iter().enumerate() {
                                {
                                    let position = position(scale.progress(mark.value));
                                    rsx! {
                                        span { key: "{index}", class: "astryx-slider__mark", style: "--_position:{position}",
                                            "data-filled": (fill_start..=fill_end).contains(&mark.value).then_some("true"),
                                            span { class: "astryx-slider__tick", "data-mark-value": mark.value.to_string() }
                                            if let Some(label) = mark.label { span { class: "astryx-slider__mark-label", "data-mark-value": mark.value.to_string(), "{label}" } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    for (index, value) in values.iter().copied().enumerate() {
                        {
                            let position = position(scale.progress(value));
                            let (thumb_min, thumb_max) = scale.bounds(index);
                            let input_id = if is_range { format!("{id}-{index}") } else { id.clone() };
                            let thumb_name = thumb_names.as_ref().map(|names| names[index].clone());
                            rsx! {
                                input { key: "input-{index}", id: input_id, class: "astryx-slider__input", r#type: "range",
                                    disabled: is_disabled && disabled_reason.is_none(), aria_disabled: is_disabled.then_some("true"),
                                    min: thumb_min.to_string(), max: thumb_max.to_string(), step: "any", value: value.to_string(),
                                    "data-value": value.to_string(), style: "--_position:{position}",
                                    aria_label: thumb_name, aria_valuemin: thumb_min.to_string(), aria_valuemax: thumb_max.to_string(), aria_valuenow: value.to_string(),
                                    aria_orientation: if is_vertical { "vertical" } else { "horizontal" },
                                    aria_describedby: (!described_by.is_empty()).then(|| described_by.clone()),
                                    aria_valuetext: formatted[index].clone(),
                                    aria_invalid: (status_type == Some(InputStatusType::Error)).then_some("true"),
                                    oninput: move |event| {
                                        if !is_disabled && let Some(next) = scale.changed_values(index, event) && next != scale.values {
                                            on_change.call(next);
                                        }
                                    },
                                    onchange: move |event| {
                                        if !is_disabled && let Some(next) = scale.changed_values(index, event) {
                                            on_change_end.call(next);
                                        }
                                    },
                                }
                                span { class: "astryx-slider__thumb", style: "--_position:{position}", aria_hidden: "true",
                                    if value_display == SliderValueDisplay::Tooltip && disabled_reason.is_none() && !is_disabled {
                                        span { class: "astryx-slider__bubble", "{displays[index]}" }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(reason) = disabled_reason {
                        span { class: "astryx-slider__bubble astryx-slider__reason", id: reason_id, role: "tooltip", "{reason}" }
                    }
                }
                if let Some(caption) = caption.as_deref() {
                    span { class: "astryx-slider__value", aria_hidden: "true", "{caption}" }
                }
            }
        }
    }
}

fn position(progress: f64) -> String {
    format!("calc(var(--_thumb-radius) + {progress} * (100% - 2 * var(--_thumb-radius)))")
}
