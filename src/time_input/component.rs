use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::field::input_clear_button::InputClearButton;
use crate::form_layout::form_layout_context::FormLayoutContext;
use crate::hooks::use_announce::use_announce;
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::{
    EntryErrorBehavior, Field, FieldStatusInput, FieldStatusPlacement, InputStatusType, SizeValue,
    Spinner, SpinnerSize,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum NativeRejection {
    #[default]
    None,
    Held,
    Shown,
}

/// Native time-of-day field for the browser picker presentation.
/// Values and bounds use `HH:MM` or `HH:MM:SS` without a date or time zone.
/// Native edits outside the inclusive bounds are not reported through `on_change`.
#[component]
pub fn TimeInput(
    label: String,
    #[props(default)] value: Option<String>,
    #[props(default)] on_change: Option<EventHandler<Option<String>>>,
    #[props(default)] min: Option<String>,
    #[props(default)] max: Option<String>,
    #[props(default)] has_seconds: bool,
    #[props(default)] description: Option<String>,
    /// Caller-owned feedback, independent of native time constraints.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Placement of the validation message.
    #[props(default)]
    status_variant: FieldStatusPlacement,
    #[props(default)] html_name: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    /// Show progress for caller-owned work without locking the native time control.
    #[props(default)]
    is_loading: bool,
    #[props(default)] is_optional: bool,
    /// Show a clear action when a time is set and the field is enabled.
    #[props(default)]
    has_clear: bool,
    /// Accessible clear button name. Defaults to `Clear {label}`.
    #[props(default)]
    clear_label: Option<String>,
    #[props(default)] is_label_hidden: bool,
) -> Element {
    let id = use_hook(|| format!("astryx-time-input-{}", current_scope_id().0));
    let mut rejection = use_signal(NativeRejection::default);
    use_effect(use_reactive(
        (&value, &min, &max, &has_seconds, &is_disabled),
        move |_| rejection.set(NativeRejection::None),
    ));
    if [&value, &min, &max]
        .into_iter()
        .flatten()
        .any(|time| !is_valid_time(time, has_seconds))
    {
        return VNode::empty();
    }
    let is_effectively_required = use_resolved_required(is_required, is_optional);
    let entry_error_behavior = try_consume_context::<FormLayoutContext>()
        .and_then(|context| context().default_entry_error_behavior)
        .unwrap_or(EntryErrorBehavior::Complete);
    let is_rejected = !is_disabled
        && match rejection() {
            NativeRejection::None => false,
            NativeRejection::Held => entry_error_behavior == EntryErrorBehavior::Complete,
            NativeRejection::Shown => true,
        };
    let has_caller_error_message = status.as_ref().is_some_and(|status| {
        status.status_type == InputStatusType::Error
            && status.message.as_ref().is_some_and(|text| !text.is_empty())
    });
    let rejection_message = use_message("@astryx.timeInput.invalidTime", "Enter a valid time.");
    let announce = use_announce(&id);
    let should_announce_rejection = is_rejected && has_caller_error_message;
    // FieldStatus announces its own message; announce separately only when
    // the existing caller error occupies that slot.
    use_effect(use_reactive(
        (&should_announce_rejection, &rejection_message),
        move |(should_announce, message)| {
            if should_announce {
                announce.call(message);
            }
        },
    ));
    let status = if is_rejected && !has_caller_error_message {
        Some(FieldStatusInput {
            status_type: InputStatusType::Error,
            message: Some(rejection_message),
            message_id: None,
        })
    } else {
        status
    };
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-description"));
    let severity = status.as_ref().map(|status| status.status_type);
    let status_id = status
        .as_ref()
        .filter(|status| {
            status
                .message
                .as_ref()
                .is_some_and(|message| !message.is_empty())
        })
        .map(|status| {
            status
                .message_id
                .clone()
                .unwrap_or_else(|| format!("{id}-status"))
        });
    let described_by = [description_id.as_deref(), status_id.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let should_show_clear = has_clear && value.is_some() && !is_disabled;
    let clear_label = clear_label
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| format!("Clear {label}"));
    let track_rejection = {
        let min = min.clone();
        let max = max.clone();
        use_callback(move |time: String| {
            if is_disabled {
                return;
            }
            let current = *rejection.peek();
            let next = if time.is_empty()
                || is_selectable_time(&time, has_seconds, min.as_deref(), max.as_deref())
            {
                NativeRejection::None
            } else if current == NativeRejection::Shown
                || entry_error_behavior == EntryErrorBehavior::Complete
            {
                NativeRejection::Shown
            } else {
                NativeRejection::Held
            };
            if current != next {
                rejection.set(next);
            }
        })
    };
    let commit_rejection = use_callback(move |()| {
        if !is_disabled && *rejection.peek() == NativeRejection::Held {
            rejection.set(NativeRejection::Shown);
        }
    });
    let handle_change = {
        let min = min.clone();
        let max = max.clone();
        move |event: FormEvent| {
            if is_disabled {
                return;
            }
            let time = event.value();
            track_rejection.call(time.clone());
            let Some(handler) = on_change else {
                return;
            };
            report_time_change(time, has_seconds, min.as_deref(), max.as_deref(), |value| {
                handler.call(value)
            });
        }
    };
    rsx! {
        Field { class: "astryx-time-input", label, input_id: id.clone(), is_label_hidden, is_disabled, is_required, is_optional,
            width, description, description_id, status, status_variant,
            div { class: "astryx-time-input__entry", "data-has-clear": should_show_clear.then_some("true"), "data-loading": is_loading.then_some("true"),
            input { class: "astryx-time-input__control", id, r#type: "time", name: html_name,
                value: value.unwrap_or_default(), min, max, step: if has_seconds { "1" } else { "60" },
                required: is_required, disabled: is_disabled,
                "aria-required": is_effectively_required.then_some("true"),
                "aria-describedby": (!described_by.is_empty()).then_some(described_by),
                "aria-busy": is_loading.then_some("true"),
                "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                "data-status": severity.map(InputStatusType::as_str),
                oninput: move |event| track_rejection.call(event.value()),
                onchange: handle_change,
                onblur: move |_| commit_rejection.call(()),
                onkeydown: move |event| {
                    if event.key() == Key::Enter && !event.is_composing() {
                        commit_rejection.call(());
                    }
                },
            }
            if is_loading { Spinner { size: SpinnerSize::Small, is_decorative: true } }
            if should_show_clear {
                InputClearButton { label: clear_label, onclick: move |_| {
                    // Focusing the native time input can reopen the picker on iOS.
                    rejection.set(NativeRejection::None);
                    if let Some(handler) = on_change { handler.call(None); }
                } }
            }
            }
        }
    }
}

fn report_time_change(
    mut time: String,
    has_seconds: bool,
    min: Option<&str>,
    max: Option<&str>,
    report: impl FnOnce(Option<String>),
) {
    if time.is_empty() {
        report(None);
    } else if is_selectable_time(&time, has_seconds, min, max) {
        if has_seconds && time.len() == 5 {
            time.push_str(":00");
        }
        report(Some(time));
    }
}

fn is_selectable_time(time: &str, has_seconds: bool, min: Option<&str>, max: Option<&str>) -> bool {
    fn time_key(time: &str) -> (&str, &str) {
        // All inputs have been checked for fixed-width ASCII time syntax.
        (&time[..5], time.get(6..).unwrap_or("00"))
    }

    if !is_valid_time(time, has_seconds) {
        return false;
    }
    let time = time_key(time);
    let min = min.map(time_key);
    let max = max.map(time_key);
    match (min, max) {
        // Preserve the browser's overnight range when min is later than max.
        (Some(min), Some(max)) if min > max => time >= min || time <= max,
        _ => min.is_none_or(|min| time >= min) && max.is_none_or(|max| time <= max),
    }
}

pub(crate) fn is_valid_time(value: &str, has_seconds: bool) -> bool {
    fn pair(first: u8, second: u8, upper: u8) -> bool {
        first.is_ascii_digit()
            && second.is_ascii_digit()
            && (first - b'0') * 10 + second - b'0' < upper
    }
    match *value.as_bytes() {
        [a, b, b':', c, d] => pair(a, b, 24) && pair(c, d, 60),
        [a, b, b':', c, d, b':', e, f] if has_seconds => {
            pair(a, b, 24) && pair(c, d, 60) && pair(e, f, 60)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::report_time_change;

    fn assert_changes(
        min: Option<&str>,
        max: Option<&str>,
        has_seconds: bool,
        cases: &[(&str, &[Option<&str>])],
    ) {
        for &(time, expected) in cases {
            let mut changes = Vec::new();
            report_time_change(time.to_owned(), has_seconds, min, max, |value| {
                changes.push(value);
            });
            let actual = changes.iter().map(Option::as_deref).collect::<Vec<_>>();
            assert_eq!(actual, expected, "native edit {time:?}, {min:?}..={max:?}");
        }
    }

    #[test]
    fn native_changes_commit_only_within_inclusive_bounds() {
        assert_changes(
            Some("09:00"),
            Some("17:00"),
            false,
            &[
                ("08:59", &[]),
                ("09:00", &[Some("09:00")]),
                ("17:00", &[Some("17:00")]),
                ("17:01", &[]),
                ("", &[None]),
            ],
        );
    }

    #[test]
    fn native_changes_compare_mixed_precision_with_one_sided_bounds() {
        assert_changes(
            Some("09:00:30"),
            None,
            true,
            &[
                ("09:00", &[]),
                ("09:00:30", &[Some("09:00:30")]),
                ("09:01", &[Some("09:01:00")]),
            ],
        );
        assert_changes(
            None,
            Some("17:00"),
            true,
            &[("17:00:00", &[Some("17:00:00")]), ("17:00:01", &[])],
        );
    }

    #[test]
    fn native_changes_preserve_overnight_ranges() {
        assert_changes(
            Some("23:00"),
            Some("02:00"),
            false,
            &[
                ("22:59", &[]),
                ("23:00", &[Some("23:00")]),
                ("00:00", &[Some("00:00")]),
                ("02:00", &[Some("02:00")]),
                ("02:01", &[]),
            ],
        );
    }
}
