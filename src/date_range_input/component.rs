use std::future::Future;
use std::pin::Pin;

use dioxus::core::{AttributeValue, ListenerCallback, current_scope_id};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use crate::calendar::RangeCalendar;
use crate::date_input::is_valid_date;
use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormLayoutDirection};
use crate::hooks::use_announce::use_announce;
use crate::hooks::use_press_feedback::PRESS_FEEDBACK_CONTROLLER;
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::tooltip::use_tooltip::{TOOLTIP_CONTROLLER, tooltip_element};
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::{
    ElementSize, Field, FieldStatusInput, FieldStatusPlacement, Icon, IconSize, InputStatusType,
    Popover, PopoverTriggerRenderProps, SizeValue, SpacingStep, Spinner, SpinnerSize,
    VisuallyHidden, use_size,
};

/// An inclusive Gregorian date range. Both endpoints use `YYYY-MM-DD`.
#[derive(Clone, PartialEq, Eq)]
pub struct DateRange {
    /// First day, inclusive.
    pub start: String,
    /// Last day, inclusive.
    pub end: String,
}

/// Caller-supplied quick-select option.
#[derive(Clone, PartialEq, Eq)]
pub struct DateRangePreset {
    /// Visible name of the option.
    pub label: String,
    /// Inclusive Gregorian range to apply.
    pub range: DateRange,
}

/// Starts the week on the chosen day (Sunday by default).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DateRangeWeekStart {
    #[default]
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl From<u8> for DateRangeWeekStart {
    fn from(day: u8) -> Self {
        match day {
            1 => Self::Monday,
            2 => Self::Tuesday,
            3 => Self::Wednesday,
            4 => Self::Thursday,
            5 => Self::Friday,
            6 => Self::Saturday,
            _ => Self::Sunday,
        }
    }
}

impl From<&str> for DateRangeWeekStart {
    fn from(day: &str) -> Self {
        match day.to_ascii_lowercase().as_str() {
            "mon" => Self::Monday,
            "tue" => Self::Tuesday,
            "wed" => Self::Wednesday,
            "thu" => Self::Thursday,
            "fri" => Self::Friday,
            "sat" => Self::Saturday,
            _ => Self::Sunday,
        }
    }
}

/// Presentation of the range field's validation message.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DateRangeStatusVariant {
    /// Attach a message box to the field.
    #[default]
    Attached,
    /// Space the message apart from the control.
    Detached,
    /// Reveal the message from a focusable help icon.
    Tooltip,
}

/// Caller-owned async work run after a range change request.
pub type DateRangeChangeAction = Callback<Option<DateRange>, Pin<Box<dyn Future<Output = ()>>>>;

/// A rule returning `true` for an allowed Gregorian `YYYY-MM-DD` date.
pub type DateRangeConstraint = Callback<String, bool>;

/// Button-triggered, controlled date range picker. No text entry is exposed.
#[component]
pub fn DateRangeInput(
    label: String,
    on_change: EventHandler<Option<DateRange>>,
    #[props(default)] value: Option<DateRange>,
    #[props(default = "Start date".to_owned())] start_label: String,
    #[props(default = "End date".to_owned())] end_label: String,
    #[props(default = "Enter dates in order and within the allowed bounds.".to_owned())]
    invalid_range_message: String,
    #[props(default)] min: Option<String>,
    #[props(default)] max: Option<String>,
    /// Minimum inclusive span for new ranges (one day by default).
    #[props(default)]
    min_range_span: Option<u32>,
    /// Maximum inclusive span for new ranges.
    #[props(default)]
    max_range_span: Option<u32>,
    #[props(default = "Choose a range within the allowed number of days.".to_owned())]
    invalid_span_message: String,
    #[props(default)] is_disabled: bool,
    #[props(default)] is_loading: bool,
    #[props(default = true)] has_clear: bool,
    #[props(default)] clear_label: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_required: bool,
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: DateRangeStatusVariant,
    #[props(default)] placeholder: Option<String>,
    /// Number of visible months: one or two (default).
    #[props(default = 2)]
    number_of_months: usize,
    #[props(default, into)] week_starts_on: DateRangeWeekStart,
    #[props(default)] date_constraints: Vec<DateRangeConstraint>,
    #[props(default)] presets: Vec<DateRangePreset>,
    #[props(default)] change_action: Option<DateRangeChangeAction>,
    #[props(default)] disabled_message: Option<String>,
    #[props(default)] container_class: String,
    #[props(default)] container_style: String,
    #[props(default)] control_class: String,
    #[props(default)] control_style: String,
    #[props(default)] id: Option<String>,
    #[props(default)] aria_label: Option<String>,
    #[props(default)] aria_labelledby: Option<String>,
    #[props(default)] aria_describedby: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    /// Mounted reference to the real trigger button.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = button, extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let owner = use_hook(|| format!("astryx-date-range-input-{}", current_scope_id().0));
    let id = id
        .or_else(|| text_attribute(&attributes, "id"))
        .unwrap_or_else(|| owner.clone());
    let aria_label = aria_label.or_else(|| text_attribute(&attributes, "aria-label"));
    let aria_labelledby =
        aria_labelledby.or_else(|| text_attribute(&attributes, "aria-labelledby"));
    let aria_describedby =
        aria_describedby.or_else(|| text_attribute(&attributes, "aria-describedby"));
    let class = text_attribute(&attributes, "class").map_or_else(
        || "astryx-date-range-input__trigger".to_owned(),
        |class| format!("astryx-date-range-input__trigger {class}"),
    );
    let click_listeners = listeners(&attributes, "onclick");
    let mount_listeners = listeners(&attributes, "onmounted");
    let attributes = attributes
        .into_iter()
        .filter(|attribute| {
            !matches!(
                attribute.name,
                "class"
                    | "type"
                    | "id"
                    | "role"
                    | "disabled"
                    | "onclick"
                    | "onmounted"
                    | "aria-label"
                    | "aria-labelledby"
                    | "aria-describedby"
                    | "aria-disabled"
                    | "aria-busy"
                    | "aria-expanded"
                    | "aria-invalid"
                    | "aria-haspopup"
                    | "aria-controls"
                    | "aria-required"
                    | "data-placeholder"
            )
        })
        .collect::<Vec<_>>();
    let is_grouped = try_consume_context::<InputGroupInternalContext>().is_some();
    let is_horizontal = try_consume_context::<FormLayoutContext>()
        .is_some_and(|context| context().direction == FormLayoutDirection::HorizontalLabels);
    let conveys_required = use_resolved_required(is_required, is_optional);
    let mut draft_start = use_signal(|| None::<String>);
    let mut optimistic = use_signal(|| None::<Option<DateRange>>);
    let mut open = use_signal(|| false);
    let mut trigger_node = use_signal(|| None::<MountedEvent>);
    let tooltip_eval = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *tooltip_eval.peek() {
            let _ = eval.send(());
        }
    });
    use_effect(use_reactive((&value,), move |_| draft_start.set(None)));
    let is_busy = is_loading || optimistic().is_some();
    let announce = use_announce(&id);
    let loading_message = use_message("@astryx.spinner.loading", "Loading");
    use_effect(use_reactive(
        &(is_busy, loading_message),
        move |(is_busy, message)| {
            if is_busy {
                announce.call(message);
            }
        },
    ));
    let is_locked = is_disabled || is_busy;
    let is_open = open() && !is_locked;
    use_effect(use_reactive((&is_locked,), move |(locked,)| {
        if locked {
            open.set(false);
            draft_start.set(None);
        }
    }));

    if [&min, &max]
        .into_iter()
        .flatten()
        .any(|day| !is_valid_date(day))
        || min
            .as_ref()
            .zip(max.as_ref())
            .is_some_and(|(min, max)| min > max)
        || min_range_span == Some(0)
        || max_range_span == Some(0)
        || min_range_span
            .zip(max_range_span)
            .is_some_and(|(min, max)| min > max)
        || value.as_ref().is_some_and(|range| !is_ordered_range(range))
        || !matches!(number_of_months, 1 | 2)
    {
        return VNode::empty();
    }
    let size = use_size(size).as_str();
    let displayed = optimistic().unwrap_or_else(|| value.clone());
    let placeholder = placeholder
        .unwrap_or_else(|| use_message("@astryx.dateRangeInput.placeholder", "Select date range"));
    let has_value = displayed.is_some();
    let display = displayed.as_ref().map_or(placeholder, |range| {
        format!("{} – {}", range.start, range.end)
    });
    let clear_label = clear_label
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| {
            use_message("@astryx.dateInput.clear", "Clear {label}").replace("{label}", &label)
        });
    let trigger_name = aria_label.unwrap_or_else(|| format!("{label}: {display}"));
    let name_id = format!("{owner}-name");
    let labelled_by = aria_labelledby.map(|other| format!("{name_id} {other}"));
    let required_id = conveys_required.then(|| format!("{owner}-required"));
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{owner}-description"));
    let severity = status.as_ref().map(|status| status.status_type);
    let is_status_tooltip = status_variant == DateRangeStatusVariant::Tooltip;
    let status_tip_owner = format!("{owner}-status");
    let status_tip_id = format!("{status_tip_owner}-tooltip");
    let status = status.map(|mut status| {
        if status.message_id.is_none() {
            status.message_id = Some(if is_status_tooltip {
                status_tip_id.clone()
            } else {
                format!("{owner}-status")
            });
        }
        status
    });
    let status_text = status
        .as_ref()
        .and_then(|status| status.message.as_deref())
        .filter(|message| !message.is_empty());
    let status_id = status_text.and_then(|_| status.as_ref()?.message_id.clone());
    let disabled_message =
        disabled_message.filter(|message| is_disabled && !message.trim().is_empty());
    let disabled_id = disabled_message
        .as_ref()
        .map(|_| format!("{owner}-tooltip"));
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        required_id.as_deref(),
        disabled_id.as_deref(),
        aria_describedby.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let tooltip_status = status_text.filter(|_| is_status_tooltip).map(str::to_owned);
    let status_description_alias = status_id.filter(|id| id != &status_tip_id);
    let field_status = (!is_status_tooltip).then_some(status).flatten();
    let field_variant = if status_variant == DateRangeStatusVariant::Attached {
        FieldStatusPlacement::Attached
    } else {
        FieldStatusPlacement::Detached
    };

    let allows = {
        let min = min.clone();
        let max = max.clone();
        Callback::new(move |day: String| {
            is_valid_date(&day)
                && min.as_ref().is_none_or(|min| &day >= min)
                && max.as_ref().is_none_or(|max| &day <= max)
                && date_constraints.iter().all(|rule| rule.call(day.clone()))
        })
    };
    let spans = move |start: &str, end: &str| {
        is_within_span(start, end, min_range_span.unwrap_or(1), max_range_span)
    };
    let start = draft_start().filter(|day| allows.call(day.clone()));
    let rejection = {
        let start = start.clone();
        Callback::new(move |day: String| {
            if !allows.call(day.clone()) {
                return Some(invalid_range_message.clone());
            }
            start
                .as_ref()
                .filter(|start| *start != &day && !spans(start, &day))
                .map(|_| invalid_span_message.clone())
        })
    };
    let commit = Callback::new(move |next: Option<DateRange>| {
        if is_locked || optimistic.peek().is_some() {
            return;
        }
        draft_start.set(None);
        open.set(false);
        on_change.call(next.clone());
        if let Some(action) = change_action {
            optimistic.set(Some(next.clone()));
            spawn(async move {
                action.call(next).await;
                optimistic.set(None);
            });
        }
        if let Some(trigger) = trigger_node.peek().clone() {
            spawn(async move {
                let _ = trigger.data().set_focus(true).await;
            });
        }
    });
    let pick = Callback::new(move |day: String| {
        if is_locked || rejection.call(day.clone()).is_some() {
            return;
        }
        let Some(start) = draft_start
            .peek()
            .clone()
            .filter(|start| allows.call(start.clone()))
        else {
            draft_start.set(Some(day));
            return;
        };
        if spans(&start, &day) {
            let (start, end) = if start <= day {
                (start, day)
            } else {
                (day, start)
            };
            commit.call(Some(DateRange { start, end }));
        } else if start == day {
            draft_start.set(None);
        }
    });
    let presets = presets
        .into_iter()
        .enumerate()
        .map(|(index, preset)| {
            let active = value.as_ref() == Some(&preset.range);
            let disabled = is_locked
                || !is_ordered_range(&preset.range)
                || !allows.call(preset.range.start.clone())
                || !allows.call(preset.range.end.clone())
                || !spans(&preset.range.start, &preset.range.end);
            (index, preset, active, disabled)
        })
        .collect::<Vec<_>>();
    let dialog_label = use_message("@astryx.dateRangeInput.dialogLabel", "Choose a date range");
    let close_label = use_message("@astryx.dateInput.closeCalendar", "Close calendar");
    let presets_label = use_message(
        "@astryx.dateRangeInput.presetDateRanges",
        "Preset date ranges",
    );
    let content = rsx! {
        if is_open {
            div { class: "astryx-date-range-input__picker",
                if !presets.is_empty() {
                    div { class: "astryx-date-range-input__presets", role: "group", "aria-label": presets_label,
                        for (index, preset, active, disabled) in presets {
                            button { key: "{index}", class: "astryx-date-range-input__preset", r#type: "button",
                                "aria-current": active.then_some("true"), "aria-disabled": disabled.then_some("true"),
                                onclick: move |_| if !disabled { commit.call(Some(preset.range.clone())); }, "{preset.label}"
                            }
                        }
                    }
                }
                RangeCalendar { value: displayed, min, max, number_of_months, week_start: week_starts_on as usize,
                    start_label, end_label, rejection, on_pick: pick, anchor: start,
                    on_cancel: move |_| draft_start.set(None),
                }
            }
        }
    };
    let input_id = id.clone();
    let field_disabled = disabled_message.clone();
    let field_owner = owner.clone();
    let disabled_tip = tooltip_element(&owner, disabled_message.as_deref());
    let mount = AttributeValue::listener(move |event: Event<PlatformEventData>| {
        let mounted = event.clone().map(|data| MountedData::from(data));
        trigger_node.set(Some(mounted.clone()));
        replace_tooltip_controller(tooltip_eval, &owner, false);
        if let Some(handler) = onmounted {
            handler.call(mounted);
        }
        for listener in &mount_listeners {
            listener.call(event.clone().into_any());
        }
    });
    let on_open_change = move |next| {
        open.set(next && !is_locked);
        draft_start.set(None);
    };
    let toggle = move |next| {
        if !is_locked && optimistic.peek().is_none() {
            open.set(next);
            draft_start.set(None);
        }
    };
    let (container_class, container_style) = if is_horizontal || is_grouped {
        ("astryx-date-range-input-field".to_owned(), String::new())
    } else {
        (
            format!("astryx-date-range-input-field {container_class}"),
            container_style,
        )
    };
    rsx! {
        Field { label, input_id, description, description_id, label_tooltip, is_label_hidden, is_optional, is_required,
            is_disabled: is_locked, status: field_status, status_variant: field_variant, width,
            class: container_class, style: container_style,
            Popover { label: dialog_label, class: "astryx-date-range-input__popover", padding: SpacingStep::Zero,
                is_open, on_open_change, content, close_button_label: close_label,
                trigger: move |props: PopoverTriggerRenderProps| {
                    let disable_text = field_disabled.clone();
                    let mut toggle_icon = toggle;
                    let mut toggle = toggle;
                    let is_expanded = props.is_expanded;
                    let click_listeners = click_listeners.clone();
                    let mut trigger_attributes = attributes.clone();
                    trigger_attributes.push(Attribute::new("onmounted", mount.clone(), None, false));
                    trigger_attributes.push(Attribute::new("onclick", AttributeValue::listener(move |event: Event<PlatformEventData>| {
                        if !is_locked && optimistic.peek().is_none() {
                            toggle(!is_expanded);
                            if let Some(handler) = onclick {
                                handler.call(event.clone().map(|data| MouseData::from(data)));
                            }
                            for listener in &click_listeners {
                                listener.call(event.clone().into_any());
                            }
                        }
                    }), None, false));
                    rsx! {
                        div { id: props.anchor_id, class: "astryx-date-range-input {control_class}", style: control_style.clone(),
                            "data-size": size, "data-status": severity.map(InputStatusType::as_str),
                            "data-locked": is_locked.then_some("true"), "data-range-owner": field_owner.clone(),
                            "data-range-tooltip": disable_text, "data-astryx-rendered-tooltip": "",
                            button { class: class.clone(), r#type: "button", id: id.clone(),
                                "data-placeholder": (!has_value).then_some("true"), "aria-label": trigger_name.clone(), "aria-labelledby": labelled_by.clone(),
                                "aria-describedby": (!described_by.is_empty()).then(|| described_by.clone()),
                                "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                                "aria-expanded": is_expanded.to_string(), "aria-haspopup": "dialog", "aria-controls": is_expanded.then_some(props.controls),
                                "aria-disabled": is_locked.then_some("true"), "aria-busy": is_busy.then_some("true"),
                                ..trigger_attributes,
                                "{display}"
                            }
                            button { class: "astryx-date-range-input__calendar-icon", r#type: "button", tabindex: -1,
                                "aria-disabled": is_locked.then_some("true"),
                                "aria-label": if is_expanded { use_message("@astryx.dateInput.toggleCalendarClose", "Close calendar") }
                                    else { use_message("@astryx.dateInput.openCalendar", "Open calendar") },
                                onclick: move |_| toggle_icon(!is_expanded),
                                Icon { icon: "calendar", size: IconSize::Small }
                            }
                            if labelled_by.is_some() { VisuallyHidden { id: name_id.clone(), "{trigger_name}" } }
                            if has_clear && has_value && !is_locked {
                                InputClearButton { label: clear_label.clone(), onclick: move |event: MouseEvent| { event.stop_propagation(); commit.call(None); } }
                            }
                            if is_busy { Spinner { size: SpinnerSize::Small, is_decorative: true } }
                            if let Some(severity) = severity {
                                if let Some(message) = tooltip_status.clone() {
                                    RangeStatusTooltip { owner: status_tip_owner.clone(), severity, message: message.clone() }
                                    if let Some(alias) = status_description_alias.clone() {
                                        VisuallyHidden { id: alias, "{message}" }
                                    }
                                } else if status_variant != DateRangeStatusVariant::Detached {
                                    Icon { icon: status_icon(severity), size: IconSize::Small, color: "var(--_date-range-border)" }
                                }
                            }
                        }
                    }
                },
            }
            if let Some(id) = required_id { VisuallyHidden { id, {use_message("@astryx.field.required", "Required")} } }
            {disabled_tip}
        }
    }
}

fn text_attribute(attributes: &[Attribute], name: &str) -> Option<String> {
    attributes.iter().rev().find_map(|attribute| {
        if attribute.name == name
            && let AttributeValue::Text(value) = &attribute.value
        {
            return Some(value.clone());
        }
        None
    })
}

fn listeners(attributes: &[Attribute], name: &str) -> Vec<ListenerCallback> {
    attributes
        .iter()
        .filter_map(|attribute| {
            if attribute.name == name
                && let AttributeValue::Listener(callback) = &attribute.value
            {
                return Some(callback.clone());
            }
            None
        })
        .collect()
}

fn replace_tooltip_controller(
    mut controller: Signal<Option<document::Eval>>,
    owner: &str,
    is_status: bool,
) {
    if let Some(eval) = *controller.peek() {
        let _ = eval.send(());
    }
    let eval = document::eval(&format!(
        "{INPUT_STREAM_CONTROLLER}\n{TOOLTIP_CONTROLLER}\n{PRESS_FEEDBACK_CONTROLLER}\n{}",
        include_str!("tooltip.js")
    ));
    let _ = eval.send((owner, is_status));
    controller.set(Some(eval));
}

#[component]
fn RangeStatusTooltip(owner: String, severity: InputStatusType, message: String) -> Element {
    let controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let (key, label) = match severity {
        InputStatusType::Error => ("@astryx.input.statusButton.error", "Error"),
        InputStatusType::Warning => ("@astryx.input.statusButton.warning", "Warning"),
        InputStatusType::Success => ("@astryx.input.statusButton.success", "Success"),
    };
    let label = use_message(key, label);
    let tip = tooltip_element(&owner, Some(&message));
    rsx! {
        button { class: "astryx-date-range-input__status-button", r#type: "button",
            "aria-label": label, "aria-describedby": format!("{owner}-tooltip"),
            "data-range-owner": owner.clone(), "data-range-tooltip": message,
            "data-astryx-rendered-tooltip": "",
            onmounted: move |_| replace_tooltip_controller(controller, &owner, true),
            Icon { icon: status_icon(severity), size: IconSize::Small, color: "var(--_date-range-border)" }
        }
        {tip}
    }
}

fn is_ordered_range(range: &DateRange) -> bool {
    is_valid_date(&range.start) && is_valid_date(&range.end) && range.start <= range.end
}

fn is_within_span(start: &str, end: &str, min: u32, max: Option<u32>) -> bool {
    day_ordinal(start)
        .zip(day_ordinal(end))
        .is_some_and(|(a, b)| {
            let days = a.abs_diff(b) + 1;
            days >= min && max.is_none_or(|max| days <= max)
        })
}

// Count civil days without a time zone or daylight-saving transitions.
fn day_ordinal(date: &str) -> Option<u32> {
    let year = date.get(..4)?.parse::<u32>().ok()?;
    let month = date.get(5..7)?.parse::<usize>().ok()?;
    let day = date.get(8..10)?.parse::<u32>().ok()?;
    let completed = year.checked_sub(1)?;
    let before_month = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    Some(
        365 * completed + completed / 4 - completed / 100
            + completed / 400
            + before_month.get(month.checked_sub(1)?)?
            + u32::from(leap && month > 2)
            + day,
    )
}

#[cfg(test)]
mod tests {
    use super::is_within_span;

    #[test]
    fn span_counts_both_endpoints_across_leap_days_and_years() {
        for (start, end) in [("2024-02-28", "2024-03-01"), ("2025-12-30", "2026-01-01")] {
            assert!(is_within_span(start, end, 3, Some(3)));
        }
        assert!(!is_within_span("2100-02-28", "2100-03-01", 3, Some(3)));
        assert!(!is_within_span("2024-02-28", "2024-03-02", 3, Some(3)));
    }
}
