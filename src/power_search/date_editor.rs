use dioxus::prelude::*;

use super::date_zone::{
    PowerSearchDateContext, RelativeDirection, now_seconds, parse_relative_key,
};
use super::{
    PowerSearchDateRange, PowerSearchDateRangePreset, PowerSearchFilterValue, PowerSearchRangePart,
};
use crate::calendar::RangeCalendar;
use crate::{
    DateInput, DateInputPresentation, DateRange, DateRangeInput, DateTimeInput, PowerSearchChoice,
};

#[component]
pub(super) fn AbsoluteDateEditor(
    context: PowerSearchDateContext,
    is_date_only: bool,
    is_staged: bool,
    seconds: Option<i64>,
    on_change: EventHandler<Option<PowerSearchFilterValue>>,
) -> Element {
    let value = seconds.and_then(|seconds| context.wall_time(seconds, is_date_only));
    let update = move |value: Option<String>| {
        on_change.call(
            value
                .and_then(|value| context.instant(&value, is_date_only))
                .map(|unix_seconds| PowerSearchFilterValue::DateAbsolute { unix_seconds }),
        );
    };
    if is_date_only {
        let presentation = if is_staged {
            DateInputPresentation::BottomSheet
        } else {
            DateInputPresentation::Popover
        };
        rsx! { DateInput { label: "Date", value, presentation, on_change: update, is_label_hidden: true } }
    } else {
        rsx! { DateTimeInput { label: "Date and time", value, on_change: update, is_label_hidden: true } }
    }
}

#[component]
pub(super) fn RelativeDateEditor(
    is_past_allowed: bool,
    is_future_allowed: bool,
    value: Option<String>,
    on_change: EventHandler<Option<PowerSearchFilterValue>>,
) -> Element {
    let choices = [
        ('d', "day", &[1, 3, 7, 14, 30][..]),
        ('w', "week", &[1, 2, 4][..]),
        ('m', "month", &[1, 3, 6, 12][..]),
    ]
    .into_iter()
    .flat_map(|(abbr, unit, amounts)| {
        amounts.iter().flat_map(move |amount| {
            let plural = if *amount == 1 { "" } else { "s" };
            [
                is_past_allowed.then(|| {
                    (
                        format!("{amount}{abbr}_ago"),
                        format!("{amount} {unit}{plural} ago"),
                    )
                }),
                is_future_allowed.then(|| {
                    (
                        format!("{amount}{abbr}_from_now"),
                        format!("{amount} {unit}{plural} from now"),
                    )
                }),
            ]
            .into_iter()
            .flatten()
        })
    })
    .collect::<Vec<_>>();
    let entries = choices.clone();
    let selected = value.and_then(|value| entries.iter().position(|(key, _)| *key == value));
    rsx! {
        select { "aria-label": "Relative date", value: selected.map(|index| index.to_string()).unwrap_or_default(),
            onchange: move |event| {
                let selected = event.value().parse::<usize>().ok().and_then(|index| entries.get(index));
                on_change.call(selected.map(|(key, _)| PowerSearchFilterValue::DateRelative(key.clone())));
            },
            option { value: "", disabled: true, selected: selected.is_none(), "Select a relative date" }
            for (index, (key, label)) in choices.iter().enumerate() {
                option { key: "{key}", value: "{index}", selected: selected == Some(index), "{label}" }
            }
        }
    }
}

#[component]
pub(super) fn SearchDateRangeEditor(
    context: PowerSearchDateContext,
    is_staged: bool,
    value: Option<PowerSearchDateRange>,
    interval_presets: Vec<PowerSearchDateRangePreset>,
    relative_presets: Vec<PowerSearchChoice>,
    on_change: EventHandler<Option<PowerSearchFilterValue>>,
) -> Element {
    let now = use_hook(now_seconds);
    let mut anchor = use_signal(|| None::<String>);
    let displayed = value.and_then(|range| {
        Some(DateRange {
            start: context.wall_time(range.start.resolve(now), true)?,
            end: context.wall_time(range.end.resolve(now), true)?,
        })
    });
    let update = use_callback(move |range: Option<DateRange>| {
        on_change.call(range.and_then(|range| {
            Some(PowerSearchFilterValue::DateRange(PowerSearchDateRange {
                start: PowerSearchRangePart::Absolute {
                    unix_seconds: context.instant(&range.start, true)?,
                },
                end: PowerSearchRangePart::Absolute {
                    unix_seconds: context.instant(&range.end, true)?,
                },
            }))
        }));
    });
    let apply_preset = use_callback(move |range: PowerSearchDateRange| {
        anchor.set(None);
        on_change.call(Some(PowerSearchFilterValue::DateRange(range)));
    });
    let presets = interval_presets
        .into_iter()
        .chain(relative_presets.into_iter().filter_map(|preset| {
            Some(PowerSearchDateRangePreset {
                label: preset.label,
                value: parse_relative_preset(&preset.value)?,
            })
        }));
    rsx! {
        for (index, preset) in presets.enumerate() {
            button { key: "{index}", r#type: "button", onclick: move |_| apply_preset.call(preset.value.clone()), "{preset.label}" }
        }
        if is_staged {
            RangeCalendar { value: displayed, min: None::<String>, max: None::<String>, number_of_months: 1, week_start: 0,
                start_label: "Choose start date", end_label: "Choose end date", rejection: move |_| None,
                anchor: anchor(), on_cancel: move |()| anchor.set(None),
                on_pick: move |day: String| {
                    if let Some(start) = anchor() {
                        anchor.set(None);
                        let (start, end) = if start <= day { (start, day) } else { (day, start) };
                        update.call(Some(DateRange { start, end }));
                    } else {
                        anchor.set(Some(day));
                    }
                },
            }
        } else {
            DateRangeInput { label: "Date range", value: displayed, is_label_hidden: true, has_clear: false, on_change: update }
        }
    }
}

// Relative presets use the same offset keys as the relative-date selector.
fn parse_relative_preset(key: &str) -> Option<PowerSearchDateRange> {
    let (value, unit, direction) = parse_relative_key(key)?;
    let part = |back_value| PowerSearchRangePart::Relative {
        back_value,
        unit,
        anchor_key: None,
    };
    let (start, end) = match direction {
        RelativeDirection::Past => (part(value), PowerSearchRangePart::Now),
        RelativeDirection::Future => (PowerSearchRangePart::Now, part(-value)),
    };
    Some(PowerSearchDateRange { start, end })
}
