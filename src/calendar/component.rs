use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::date_input::is_valid_date;

pub(super) const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub(super) const WEEKDAYS: [(&str, &str); 7] = [
    ("Sun", "Sunday"),
    ("Mon", "Monday"),
    ("Tue", "Tuesday"),
    ("Wed", "Wednesday"),
    ("Thu", "Thursday"),
    ("Fri", "Friday"),
    ("Sat", "Saturday"),
];

const LAST_MONTH: usize = 9999 * 12 - 1;
pub(super) type DateParts = (usize, usize, usize);

/// Single-date Gregorian calendar with one visible month and a controlled selection.
#[component]
pub fn Calendar(
    /// Initial focus as `YYYY-MM-DD`. Omit or pass an empty string to open on the
    /// selected date or, after mounting, the client's local today, within the bounds.
    #[props(default)]
    default_focused_date: String,
    /// Controlled selection, or `None` for no selection.
    #[props(default)]
    value: Option<String>,
    #[props(default)] on_change: Option<EventHandler<String>>,
    /// Earliest selectable date, inclusive (`YYYY-MM-DD`).
    #[props(default)]
    min: Option<String>,
    /// Latest selectable date, inclusive (`YYYY-MM-DD`).
    #[props(default)]
    max: Option<String>,
    #[props(default = "Previous month".to_owned())] previous_month_label: String,
    #[props(default = "Next month".to_owned())] next_month_label: String,
) -> Element {
    let grid_id = use_hook(|| format!("astryx-calendar-{}", current_scope_id().0));
    let lower = min.as_deref().and_then(parse_date);
    let upper = max.as_deref().and_then(parse_date);
    let has_automatic_focus = default_focused_date.is_empty();
    let initial = if has_automatic_focus {
        value
            .as_deref()
            .and_then(parse_date)
            .map(|date| clamp_date(date, lower, upper))
    } else {
        parse_date(&default_focused_date)
    };
    let mut view = use_signal(|| initial.map(month_index));
    let mut focused = use_signal(|| initial.map_or(1, |(_, _, day)| day));
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    if (!has_automatic_focus && initial.is_none())
        || [&value, &min, &max]
            .into_iter()
            .flatten()
            .any(|date| !is_valid_date(date))
        || min
            .as_ref()
            .zip(max.as_ref())
            .is_some_and(|(min, max)| min > max)
    {
        return VNode::empty();
    }
    // Keep the server and first client render identical while local today is unknown.
    let Some(index) = view() else {
        return rsx! {
            div { class: "astryx-calendar", "aria-busy": "true",
                onmounted: move |_| {
                    let eval = document::eval(include_str!("calendar_today.js"));
                    spawn(async move {
                        if let Ok(iso) = eval.join::<String>().await
                            && let Some(date) = parse_date(&iso)
                        {
                            let target @ (_, _, day) = clamp_date(date, lower, upper);
                            focused.set(day);
                            view.set(Some(month_index(target)));
                        }
                    });
                },
            }
        };
    };
    let first_month = lower.map_or(0, month_index);
    let last_month = upper.map_or(LAST_MONTH, month_index);
    let index = index.clamp(first_month, last_month);
    let (year, month) = year_month(index);
    let month_name = MONTHS[month - 1];
    let title = format!("{month_name} {year}");
    let month_start = first_weekday(year, month);
    let day_count = month_length(year, month);
    let previous = index.checked_sub(1).map(|index| {
        let (year, month) = year_month(index);
        (year, month, month_length(year, month))
    });
    let next = (index < LAST_MONTH).then(|| year_month(index + 1));
    let first_day = lower
        .filter(|&date| month_index(date) == index)
        .map_or(1, |(_, _, day)| day);
    let last_day = upper
        .filter(|&date| month_index(date) == index)
        .map_or(day_count, |(_, _, day)| day);
    let active = focused().clamp(first_day, last_day);
    let title_id = format!("{grid_id}-title");
    rsx! {
        div { class: "astryx-calendar",
            div { class: "astryx-calendar__header",
                button { r#type: "button", "aria-label": previous_month_label, "aria-disabled": (index == first_month).then_some("true"),
                    onclick: move |_| { if index > first_month { view.set(Some(index - 1)); } }, span { "aria-hidden": "true", "‹" } }
                div { id: title_id.clone(), "aria-live": "polite", "{title}" }
                button { r#type: "button", "aria-label": next_month_label, "aria-disabled": (index == last_month).then_some("true"),
                    onclick: move |_| { if index < last_month { view.set(Some(index + 1)); } }, span { "aria-hidden": "true", "›" } }
            }
            table { id: grid_id.clone(), role: "grid", "aria-labelledby": title_id,
                "data-min": min, "data-max": max, "data-month": index.to_string(),
                onmounted: move |_| {
                    if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                    let mut eval = document::eval(include_str!("calendar_focus.js"));
                    let _ = eval.send(grid_id.clone());
                    controller.set(Some(eval));
                    spawn(async move {
                        while let Ok(date) = eval.recv::<String>().await {
                            if let Some(target @ (_, _, day)) = parse_date(&date) {
                                focused.set(day);
                                view.set(Some(month_index(target)));
                            }
                        }
                    });
                },
                thead { tr {
                    for (short, long) in WEEKDAYS { th { scope: "col", abbr: long, "{short}" } }
                } }
                tbody {
                    for week in 0_usize..6 {
                        tr { key: "{week}",
                            for weekday in 0..7 {
                                {
                                    let slot = week * 7 + weekday;
                                    let date = if slot < month_start {
                                        previous.map(|(year, month, length)| {
                                            (year, month, length - (month_start - slot) + 1, true)
                                        })
                                    } else if slot < month_start + day_count {
                                        Some((year, month, slot - month_start + 1, false))
                                    } else {
                                        next.map(|(year, month)| (year, month, slot - month_start - day_count + 1, true))
                                    };
                                    if let Some((year, month, day, is_outside)) = date {
                                        let iso = format!("{year:04}-{month:02}-{day:02}");
                                        let is_selected = !is_outside && value.as_deref() == Some(iso.as_str());
                                        let is_disabled = is_outside || !(first_day..=last_day).contains(&day);
                                        // Focus lands on the button, not the cell carrying aria-selected.
                                        let selection_suffix = if is_selected { ", selected" } else { "" };
                                        let accessible_name = format!("{}, {} {day}, {year}{selection_suffix}", WEEKDAYS[weekday].1, MONTHS[month - 1]);
                                        rsx! {
                                            td { key: "{weekday}", role: "gridcell", "aria-selected": is_selected.to_string(),
                                                button { r#type: "button", "aria-label": accessible_name, disabled: is_disabled,
                                                    "data-day": (!is_outside).then(|| day.to_string()), "data-date": iso.clone(),
                                                    "data-outside": is_outside.then_some("true"),
                                                    tabindex: if !is_disabled && day == active { 0 } else { -1 },
                                                    onfocus: move |_| { if !is_disabled { focused.set(day); } },
                                                    onclick: move |_| {
                                                        if !is_disabled && let Some(change) = on_change {
                                                            change.call(iso.clone());
                                                        }
                                                    },
                                                    "{day}"
                                                }
                                            }
                                        }
                                    } else { rsx! { td { key: "{weekday}", role: "gridcell" } } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn clamp_date(date: DateParts, lower: Option<DateParts>, upper: Option<DateParts>) -> DateParts {
    if let Some(min) = lower
        && date < min
    {
        return min;
    }
    if let Some(max) = upper
        && date > max
    {
        return max;
    }
    date
}

fn year_month(index: usize) -> (usize, usize) {
    (index / 12 + 1, index % 12 + 1)
}

pub(super) fn month_length(year: usize, month: usize) -> usize {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap_year(year: usize) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

pub(super) fn parse_date(date: &str) -> Option<DateParts> {
    if !is_valid_date(date) {
        return None;
    }
    Some((
        date[..4].parse().ok()?,
        date[5..7].parse().ok()?,
        date[8..].parse().ok()?,
    ))
}

pub(super) fn month_index((year, month, _): (usize, usize, usize)) -> usize {
    (year - 1) * 12 + month - 1
}

pub(super) fn first_weekday(year: usize, month: usize) -> usize {
    // January 1 of Gregorian year 1 was a Monday.
    ((1 + gregorian_day_index(year, month, 1)) % 7) as usize
}

pub(super) fn gregorian_day_index(year: usize, month: usize, day: usize) -> u64 {
    let completed = year as u64 - 1;
    let before_year = 365 * completed + completed / 4 - completed / 100 + completed / 400;
    let before_month = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][month - 1];
    let leap_day = month > 2 && is_leap_year(year);
    before_year + before_month + u64::from(leap_day) + day as u64 - 1
}
