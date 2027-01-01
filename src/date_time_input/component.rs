use std::future::Future;
use std::pin::Pin;

use dioxus::core::{AttributeValue, current_scope_id};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Date;

use crate::date_input::is_valid_date;
use crate::field::input_clear_button::InputClearButton;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormOptionality};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_feedback_controller};
use crate::i18n::{use_locale, use_message};
use crate::time_input::is_valid_time;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{
    ElementSize, EntryErrorBehavior, Field, FieldStatusInput, FieldStatusPlacement,
    InputStatusType, SizeValue, Spinner, SpinnerSize, TimeInputHourFormat, VisuallyHidden,
    use_size,
};

use super::native_segment::{observe_edit, restore_value, use_native_display};

fn current_local_time() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let now = Date::new_0();
        Some(format!(
            "{:02}:{:02}:{:02}",
            now.get_hours(),
            now.get_minutes(),
            now.get_seconds()
        ))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Caller-owned async work run after a combined value has been requested.
pub type DateTimeInputChangeAction = Callback<Option<String>, Pin<Box<dyn Future<Output = ()>>>>;

/// An availability rule accepting a Gregorian `YYYY-MM-DD` date.
pub type DateTimeInputDateConstraint = Callback<String, bool>;

/// A controlled local date and time entered through separate native controls.
/// Values use `YYYY-MM-DDTHH:MM` or include seconds when enabled.
#[component]
pub fn DateTimeInput(
    label: String,
    #[props(default)] value: Option<String>,
    #[props(default)] on_change: Option<EventHandler<Option<String>>>,
    #[props(default)] change_action: Option<DateTimeInputChangeAction>,
    /// Accessible name of the time segment. Defaults to `<label> time`.
    #[props(default)]
    time_label: String,
    #[props(default)] id: Option<String>,
    #[props(default)] html_name: Option<String>,
    /// Describes both date and time controls.
    #[props(default)]
    description: Option<String>,
    #[props(default)] label_tooltip: Option<String>,
    /// Caller-owned feedback for the combined value, shown below the controls.
    #[props(default)]
    status: Option<FieldStatusInput>,
    #[props(default)] has_seconds: bool,
    /// Hour format of the resting time text. Defaults to the provider locale's hour cycle.
    /// The operating system still controls the native picker's format.
    #[props(default)]
    hour_format: Option<TimeInputHourFormat>,
    /// Inclusive lower bound in local ISO datetime format.
    #[props(default)]
    min: Option<String>,
    /// Inclusive upper bound in local ISO datetime format.
    #[props(default)]
    max: Option<String>,
    /// A date is unavailable if any rule refuses it.
    #[props(default)]
    date_constraints: Vec<DateTimeInputDateConstraint>,
    /// When to show an out-of-range time. Native date refusals always wait for Enter or blur.
    #[props(default)]
    entry_error_behavior: Option<EntryErrorBehavior>,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] is_optional: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    /// Explains why both segments are disabled.
    #[props(default)]
    disabled_message: Option<String>,
    /// Lock both segments during caller-owned work without excluding the form value.
    #[props(default)]
    is_loading: bool,
    /// Show a clear action when the combined value is set and the field is enabled.
    #[props(default)]
    has_clear: bool,
    /// Accessible clear button name. Defaults to `Clear {label}`.
    #[props(default)]
    clear_label: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] time_placeholder: Option<String>,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] width: Option<SizeValue>,
    /// Additional description IDs for the date input.
    #[props(default)]
    described_by: Option<String>,
    /// Additional class and CSS declarations for the segment row, not the input.
    #[props(default)]
    control_class: String,
    #[props(default)] control_style: String,
    /// Access the mounted date input.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] onfocus: Option<EventHandler<FocusEvent>>,
    #[props(default)] onblur: Option<EventHandler<FocusEvent>>,
    #[props(default)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
    #[props(default)] onchange: Option<EventHandler<FormEvent>>,
    /// Additional attributes for the date input.
    #[props(extends = GlobalAttributes)]
    date_attributes: Vec<Attribute>,
) -> Element {
    let owner = use_hook(|| format!("astryx-date-time-input-{}", current_scope_id().0));
    let date_id = id.unwrap_or_else(|| format!("{owner}-date"));
    let time_id = format!("{owner}-time");
    let size = use_size(size).as_str();
    let layout = try_consume_context::<FormLayoutContext>().map(|context| context());
    let is_effectively_required = is_required
        || (!is_optional
            && layout.is_some_and(|settings| {
                settings.default_optionality == Some(FormOptionality::Required)
            }));
    let entry_error_behavior = entry_error_behavior
        .or_else(|| layout.and_then(|settings| settings.default_entry_error_behavior))
        .unwrap_or(EntryErrorBehavior::Complete);
    let mut optimistic = use_signal(|| None::<Option<String>>);
    let mut time_draft = use_signal(|| None::<String>);
    let mut pending_date = use_signal(|| None::<String>);
    let mut date_node = use_signal(|| None::<MountedEvent>);
    let mut time_node = use_signal(|| None::<MountedEvent>);
    let mut last_date_edit = use_signal(|| None::<String>);
    let mut last_time_edit = use_signal(|| None::<String>);
    let mut is_mounted = use_signal(|| false);
    let mut refusal = use_signal(NativeRefusal::<DateRefusal>::default);
    let mut time_refusal = use_signal(NativeRefusal::<()>::default);
    let displayed = optimistic();
    let is_busy = is_loading || displayed.is_some();
    let is_locked = is_disabled || is_busy;
    let displayed = displayed.unwrap_or_else(|| value.clone());
    let parsed = parse_value(displayed.as_deref(), has_seconds);
    let bounds = Bounds::new(min.as_deref(), max.as_deref(), has_seconds);
    let (date, time) = parsed.as_ref().ok().and_then(Option::as_ref).map_or_else(
        || (String::new(), time_draft().unwrap_or_default()),
        |(date, time)| (date.clone(), time.clone()),
    );
    let locale = use_locale();
    let (date_text, time_text) =
        use_native_display(&date, &time, &locale, hour_format, is_mounted());
    let is_valid = parsed.is_ok() && bounds.is_ok();
    let bounds = bounds.unwrap_or_default();
    let report = use_callback(move |next: Option<String>| {
        if is_disabled || is_loading || optimistic.peek().is_some() || next == value {
            return;
        }
        if let Some(change) = on_change {
            change.call(next.clone());
        }
        if let Some(action) = change_action {
            optimistic.set(Some(next.clone()));
            spawn(async move {
                action.call(next).await;
                optimistic.set(None);
            });
        }
    });
    let clear = use_callback(move |()| {
        pending_date.set(None);
        time_draft.set(None);
        refusal.set(NativeRefusal::default());
        time_refusal.set(NativeRefusal::default());
        report.call(None);
    });
    let date_display = date.clone();
    let time_display = time.clone();
    let date_bounds = bounds.clone();
    let is_date_available =
        use_callback(move |next: String| date_bounds.check_date(&next, &date_constraints));
    let date_bounds = bounds.clone();
    let finish_date = use_callback(move |(next, time): (String, String)| {
        if !is_valid || is_locked || pending_date.peek().as_ref() != Some(&next) {
            return;
        }
        pending_date.set(None);
        if is_date_available.call(next.clone()).is_some() {
            return;
        }
        time_draft.set(None);
        let time = normalize_time(time, has_seconds);
        let time = date_bounds.clamp_time(&next, &time);
        report.call(Some(format!("{next}T{time}")));
    });
    let edit_date = use_callback(move |next: String| {
        if is_locked || optimistic.peek().is_some() {
            restore_value(date_node, &date_display);
        } else if next.is_empty() {
            clear.call(());
        } else if is_valid_date(&next) {
            if let Some(reason) = is_date_available.call(next.clone()) {
                pending_date.set(None);
                refusal.write().pending = Some(reason);
                return;
            }
            refusal.set(NativeRefusal::default());
            if next == date_display || pending_date.peek().as_ref() == Some(&next) {
                return;
            }
            pending_date.set(Some(next.clone()));
            if !time_display.is_empty() {
                finish_date.call((next, time_display.clone()));
            } else {
                spawn(async move {
                    match current_local_time() {
                        Some(time) => finish_date.call((next, time)),
                        None => {
                            if pending_date.peek().as_ref() == Some(&next) {
                                pending_date.set(None);
                            }
                        }
                    }
                });
            }
        }
    });
    let time_min = bounds.time_min(&date).map(str::to_owned);
    let time_max = bounds.time_max(&date).map(str::to_owned);
    let edit_time = {
        let date = date.clone();
        let time = time.clone();
        let time_min = time_min.clone();
        let time_max = time_max.clone();
        use_callback(move |next: String| {
            if is_locked || optimistic.peek().is_some() {
                restore_value(time_node, &time);
            } else if next.is_empty() {
                clear.call(());
            } else if is_valid_time(&next, has_seconds) {
                let next = normalize_time(next, has_seconds);
                if time_min.as_ref().is_some_and(|min| &next < min)
                    || time_max.as_ref().is_some_and(|max| &next > max)
                {
                    let mut refusal = time_refusal.write();
                    refusal.pending = Some(());
                    if entry_error_behavior == EntryErrorBehavior::Complete {
                        refusal.commit();
                    }
                    return;
                }
                time_refusal.set(NativeRefusal::default());
                let date_waiting_for_time = pending_date.peek().clone();
                if let Some(date) = date_waiting_for_time {
                    finish_date.call((date, next));
                } else if date.is_empty() {
                    time_draft.set(Some(next));
                } else if is_date_available.call(date.clone()).is_none() {
                    report.call(Some(format!("{date}T{next}")));
                }
            }
        })
    };
    use_effect(use_reactive(
        (&displayed, &is_locked),
        move |(displayed, _)| {
            // A stale date-first clock request must not commit over an external update.
            pending_date.set(None);
            refusal.set(NativeRefusal::default());
            time_refusal.set(NativeRefusal::default());
            if displayed.is_some() {
                time_draft.set(None);
            }
        },
    ));
    use_effect(use_reactive(
        (&date, &time, &is_locked),
        move |(date, time, _)| {
            restore_value(date_node, &date);
            restore_value(time_node, &time);
        },
    ));
    let disabled_message = disabled_message.filter(|text| is_disabled && !text.trim().is_empty());
    let disabled_anchor = format!("{owner}-disabled-reason");
    let mount_tooltip = use_feedback_controller(
        PressFeedbackConfig {
            id: disabled_anchor.clone(),
            label: label.clone(),
            tooltip: disabled_message.clone(),
            is_icon_only: false,
            is_loading: false,
            // The row is the tooltip anchor, not a disabled interaction target.
            is_disabled: false,
        },
        false,
        disabled_message.is_some(),
    );
    if !is_valid {
        return VNode::empty();
    }

    let time_label = if time_label.is_empty() {
        use_message("@astryx.dateTimeInput.timeSuffix", "{label} time").replace("{label}", &label)
    } else {
        time_label
    };
    let placeholder = placeholder
        .unwrap_or_else(|| use_message("@astryx.dateTimeInput.placeholder", "Select a date"));
    let time_placeholder = time_placeholder
        .unwrap_or_else(|| use_message("@astryx.dateTimeInput.timePlaceholder", "Select a time"));
    let description_id = description
        .as_ref()
        .filter(|text| !text.is_empty())
        .map(|_| format!("{date_id}-desc"));
    let disabled_id = disabled_message
        .as_ref()
        .map(|_| format!("{disabled_anchor}-tooltip"));
    let caller_severity = status.as_ref().map(|status| status.status_type);
    let shown_refusal = (!is_locked).then(|| refusal.read().shown).flatten();
    let is_time_refused = !is_locked && time_refusal.read().shown.is_some();
    let date_invalid = shown_refusal.is_some() || caller_severity == Some(InputStatusType::Error);
    let time_invalid = is_time_refused || caller_severity == Some(InputStatusType::Error);
    let time_error = is_time_refused.then(|| {
        use_message(
            "@astryx.timeInput.invalidTime",
            "Enter a time within the allowed range.",
        )
    });
    let has_caller_error = status.as_ref().is_some_and(|status| {
        status.status_type == InputStatusType::Error
            && status
                .message
                .as_ref()
                .is_some_and(|message| !message.is_empty())
    });
    let status = status_for_refusal(status, shown_refusal, time_error.clone(), has_caller_error);
    let status_id = status
        .as_ref()
        .filter(|status| status.message.as_ref().is_some_and(|text| !text.is_empty()))
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{date_id}-status"))
        });
    let dates_describe_status = has_caller_error || shown_refusal.is_some() || !is_time_refused;
    let times_describe_status = has_caller_error || shown_refusal.is_none();
    let hidden_time_error = time_error.filter(|_| !times_describe_status);
    let hidden_time_id = format!("{owner}-time-error");
    let time_description = join_ids([
        description_id.as_deref(),
        status_id.as_deref().filter(|_| times_describe_status),
        hidden_time_error.as_ref().map(|_| hidden_time_id.as_str()),
        disabled_id.as_deref(),
    ]);
    let caller_aria_description =
        date_attributes
            .iter()
            .find_map(|attr| match (attr.name, &attr.value) {
                ("aria-describedby", AttributeValue::Text(text)) => Some(text.as_str()),
                _ => None,
            });
    let date_description = join_ids([
        description_id.as_deref(),
        status_id.as_deref().filter(|_| dates_describe_status),
        disabled_id.as_deref(),
        described_by.as_deref(),
        caller_aria_description,
    ]);
    let has_date_text = date_text.is_some();
    let has_time_text = time_text.is_some();
    let should_show_clear = has_clear && displayed.is_some() && !is_locked;
    let clear_label = clear_label
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| format!("Clear {label}"));
    let date_attributes = date_attributes
        .into_iter()
        .filter(|attr| {
            attr.namespace != Some("style")
                && !matches!(
                    attr.name,
                    "id" | "class"
                        | "style"
                        | "disabled"
                        | "aria-describedby"
                        | "aria-busy"
                        | "aria-disabled"
                        | "aria-invalid"
                        | "data-empty"
                        | "data-has-display"
                        | "onmounted"
                        | "onfocus"
                        | "onblur"
                        | "onkeydown"
                        | "onclick"
                        | "oninput"
                        | "onchange"
                )
        })
        .collect::<Vec<_>>();
    rsx! {
        Field { class: "astryx-date-time-input", label, input_id: date_id.clone(), is_required, is_optional, is_label_hidden, is_disabled,
            width, label_tooltip, description, description_id, status, status_variant: FieldStatusPlacement::Detached,
            div { class: "astryx-date-time-input__segments {control_class}", style: control_style,
                "data-size": size, "data-locked": is_locked.then_some("true"),
                "data-astryx-feedback-id": disabled_anchor.clone(),
                "data-astryx-rendered-tooltip": "",
                onmounted: move |event| {
                    is_mounted.set(true);
                    mount_tooltip.call(event);
                },
                div { class: "astryx-date-time-input__segment",
                    "data-status": if date_invalid { Some("error") } else { caller_severity.map(InputStatusType::as_str) },
                    div { class: "astryx-date-time-input__entry",
                        input { id: date_id, class: "astryx-date-time-input__control", r#type: "date", value: date.clone(),
                            min: bounds.min.map(|(date, _)| date), max: bounds.max.map(|(date, _)| date),
                            required: is_effectively_required, readonly: is_locked, "aria-describedby": date_description,
                            "aria-busy": is_busy.then_some("true"), "aria-disabled": is_locked.then_some("true"),
                            "aria-invalid": date_invalid.then_some("true"),
                            "data-empty": date.is_empty().then_some("true"),
                            "data-has-display": has_date_text.then_some("true"),
                            onmounted: move |event: MountedEvent| {
                                date_node.set(Some(event.clone()));
                                if let Some(handler) = onmounted { handler.call(event); }
                            },
                            onfocus: move |event| { if let Some(handler) = onfocus { handler.call(event); } },
                            onblur: move |event| {
                                last_date_edit.set(None);
                                if !is_locked { refusal.write().commit(); }
                                if pending_date.peek().is_none() && optimistic.peek().is_none() {
                                    restore_value(date_node, &date);
                                }
                                if let Some(handler) = onblur { handler.call(event); }
                            },
                            onkeydown: move |event| {
                                if is_locked {
                                    if !matches!(event.key(), Key::Tab | Key::Escape) { event.prevent_default(); }
                                } else if event.key() == Key::Enter && refusal.peek().pending.is_some() {
                                    event.prevent_default();
                                    refusal.write().commit();
                                }
                                if let Some(handler) = onkeydown { handler.call(event); }
                            },
                            onclick: move |event| {
                                if is_locked { event.prevent_default(); }
                                if let Some(handler) = onclick { handler.call(event); }
                            },
                            oninput: move |event| {
                                observe_edit(last_date_edit, edit_date, event.value(), is_locked, true);
                                if let Some(handler) = oninput { handler.call(event); }
                            },
                            onchange: move |event| {
                                observe_edit(last_date_edit, edit_date, event.value(), is_locked, false);
                                if let Some(handler) = onchange { handler.call(event); }
                            },
                            ..date_attributes,
                        }
                        span { class: "astryx-date-time-input__display", "aria-hidden": "true", {date_text.unwrap_or(placeholder)} }
                    }
                    if is_busy {
                        span { class: "astryx-date-time-input__loading", Spinner { size: SpinnerSize::Small, is_decorative: true } }
                    }
                    if should_show_clear {
                        InputClearButton { label: clear_label, onclick: move |_| clear.call(()) }
                    }
                }
                div { class: "astryx-date-time-input__segment",
                    "data-status": if time_invalid { Some("error") } else { caller_severity.map(InputStatusType::as_str) },
                    div { class: "astryx-date-time-input__entry",
                        input { id: time_id, class: "astryx-date-time-input__control", r#type: "time", value: time.clone(),
                            "aria-label": time_label, min: time_min, max: time_max, step: if has_seconds { "1" } else { "60" },
                            required: is_effectively_required, readonly: is_locked, "aria-describedby": time_description,
                            "aria-busy": is_busy.then_some("true"), "aria-disabled": is_locked.then_some("true"),
                            "aria-invalid": time_invalid.then_some("true"),
                            "data-empty": time.is_empty().then_some("true"),
                            "data-has-display": has_time_text.then_some("true"),
                            onclick: move |event| { if is_locked { event.prevent_default(); } },
                            onkeydown: move |event| {
                                if is_locked {
                                    if !matches!(event.key(), Key::Tab | Key::Escape) { event.prevent_default(); }
                                } else if event.key() == Key::Enter && time_refusal.peek().pending.is_some() {
                                    event.prevent_default();
                                    time_refusal.write().commit();
                                }
                            },
                            onblur: move |_| {
                                last_time_edit.set(None);
                                if !is_locked { time_refusal.write().commit(); }
                                if optimistic.peek().is_none() { restore_value(time_node, &time); }
                            },
                            onmounted: move |event| time_node.set(Some(event)),
                            oninput: move |event| observe_edit(last_time_edit, edit_time, event.value(), is_locked, true),
                            onchange: move |event| observe_edit(last_time_edit, edit_time, event.value(), is_locked, false),
                        }
                        span { class: "astryx-date-time-input__display", "aria-hidden": "true", {time_text.unwrap_or(time_placeholder)} }
                    }
                }
            }
            VisuallyHidden { id: hidden_time_id, role: "alert",
                if let Some(message) = hidden_time_error { "{message}" }
            }
            {tooltip_element(&disabled_anchor, disabled_message.as_deref())}
            if let Some(name) = html_name {
                input { r#type: "hidden", name, value: displayed.unwrap_or_default(), disabled: is_disabled }
            }
        }
    }
}

fn join_ids<const N: usize>(ids: [Option<&str>; N]) -> Option<String> {
    let ids = ids
        .into_iter()
        .flatten()
        .flat_map(str::split_ascii_whitespace)
        .collect::<Vec<_>>()
        .join(" ");
    (!ids.is_empty()).then_some(ids)
}

#[derive(Clone, Copy)]
enum DateRefusal {
    OutOfRange,
    Unavailable,
}

struct NativeRefusal<T> {
    pending: Option<T>,
    shown: Option<T>,
}

impl<T> Default for NativeRefusal<T> {
    fn default() -> Self {
        Self {
            pending: None,
            shown: None,
        }
    }
}

impl<T> NativeRefusal<T> {
    fn commit(&mut self) {
        if let Some(next) = self.pending.take() {
            self.shown = Some(next);
        }
    }
}

fn status_for_refusal(
    status: Option<FieldStatusInput>,
    date_refusal: Option<DateRefusal>,
    time_error: Option<String>,
    has_caller_error: bool,
) -> Option<FieldStatusInput> {
    if has_caller_error {
        return status;
    }
    let message = date_refusal
        .map(|refusal| match refusal {
            DateRefusal::OutOfRange => use_message(
                "@astryx.dateInput.outOfRange",
                "Enter a date within the allowed range.",
            ),
            DateRefusal::Unavailable => {
                use_message("@astryx.dateInput.unavailable", "This date is unavailable.")
            }
        })
        .or(time_error);
    message.map_or(status, |message| {
        Some(FieldStatusInput {
            status_type: InputStatusType::Error,
            message: Some(message),
            message_id: None,
        })
    })
}

type DateTimeParts = (String, String);

#[derive(Clone, Default)]
struct Bounds {
    min: Option<DateTimeParts>,
    max: Option<DateTimeParts>,
}

impl Bounds {
    fn new(min: Option<&str>, max: Option<&str>, has_seconds: bool) -> Result<Self, ()> {
        let min = parse_value(min, has_seconds)?;
        let max = parse_value(max, has_seconds)?;
        if min
            .as_ref()
            .zip(max.as_ref())
            .is_some_and(|(min, max)| min > max)
        {
            return Err(());
        }
        Ok(Self { min, max })
    }

    fn check_date(
        &self,
        date: &str,
        constraints: &[DateTimeInputDateConstraint],
    ) -> Option<DateRefusal> {
        if self
            .min
            .as_ref()
            .is_some_and(|(min, _)| date < min.as_str())
            || self
                .max
                .as_ref()
                .is_some_and(|(max, _)| date > max.as_str())
        {
            Some(DateRefusal::OutOfRange)
        } else if constraints.iter().any(|rule| !rule.call(date.to_owned())) {
            Some(DateRefusal::Unavailable)
        } else {
            None
        }
    }

    fn time_min(&self, date: &str) -> Option<&str> {
        bound_time(self.min.as_ref(), date)
    }

    fn time_max(&self, date: &str) -> Option<&str> {
        bound_time(self.max.as_ref(), date)
    }

    fn clamp_time<'a>(&'a self, date: &str, time: &'a str) -> &'a str {
        let time = self.time_min(date).map_or(time, |min| time.max(min));
        self.time_max(date).map_or(time, |max| time.min(max))
    }
}

fn parse_value(value: Option<&str>, has_seconds: bool) -> Result<Option<DateTimeParts>, ()> {
    value
        .map(|value| {
            let (date, time) = value.split_once('T').ok_or(())?;
            if !is_valid_date(date) || !is_valid_time(time, has_seconds) {
                return Err(());
            }
            Ok((
                date.to_owned(),
                normalize_time(time.to_owned(), has_seconds),
            ))
        })
        .transpose()
}

fn bound_time<'a>(bound: Option<&'a DateTimeParts>, date: &str) -> Option<&'a str> {
    bound
        .filter(|(bound_date, _)| bound_date == date)
        .map(|(_, time)| time.as_str())
}

fn normalize_time(mut time: String, has_seconds: bool) -> String {
    if has_seconds && time.len() == 5 {
        time.push_str(":00");
    }
    if !has_seconds {
        time.truncate(5);
    }
    time
}
