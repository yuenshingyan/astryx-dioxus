use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::component::{MONTHS, WEEKDAYS, first_weekday, month_index, parse_date};
use crate::DateRange;
use crate::date_input::is_valid_date;

#[component]
pub(crate) fn RangeCalendar(
    value: Option<DateRange>,
    min: Option<String>,
    max: Option<String>,
    number_of_months: usize,
    week_start: usize,
    start_label: String,
    end_label: String,
    rejection: Callback<String, Option<String>>,
    on_pick: EventHandler<String>,
    on_cancel: EventHandler<()>,
    anchor: Option<String>,
) -> Element {
    let id = use_hook(|| format!("astryx-range-calendar-{}", current_scope_id().0));
    let initial = value.as_ref().and_then(|range| parse_date(&range.start));
    let first_month = min.as_deref().and_then(parse_date).map_or(0, month_index);
    let last_month = max
        .as_deref()
        .and_then(parse_date)
        .map_or(9999 * 12 - 1, month_index);
    let count = number_of_months;
    let first_month = first_month.min(9999 * 12 - count);
    let last_view = (last_month + 1).saturating_sub(count).max(first_month);
    let mut view = use_signal(|| initial.map_or(first_month, month_index));
    let mut hover = use_signal(|| None::<String>);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let index = view().clamp(first_month, last_view);
    let hovered = hover();
    let preview = anchor
        .as_ref()
        .zip(hovered.as_ref())
        .filter(|(_, day)| rejection.call((*day).clone()).is_none());
    let choose_today = initial.is_none();
    let mount_id = id.clone();
    let has_anchor = anchor.is_some();
    let prompt = if has_anchor { end_label } else { start_label };
    rsx! {
        div { id, class: "astryx-calendar astryx-date-range-input__calendar", "data-min": min, "data-max": max,
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(include_str!("range_calendar.js"));
                let _ = eval.send((mount_id.clone(), choose_today, week_start));
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok(date) = eval.recv::<String>().await {
                        if let Some(date) = parse_date(&date) {
                            view.set(month_index(date));
                        }
                    }
                });
            },
            onmouseleave: move |_| hover.set(None),
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && has_anchor {
                    event.prevent_default();
                    event.stop_propagation();
                    on_cancel.call(());
                }
            },
            div { class: "astryx-calendar__header",
                button { r#type: "button", "aria-label": "Previous month", "aria-disabled": (index == first_month).then_some("true"),
                    onclick: move |_| if index > first_month { view.set(index - 1); hover.set(None); },
                    span { "aria-hidden": "true", "‹" }
                }
                div { "aria-live": "polite", "{prompt}" }
                button { r#type: "button", "aria-label": "Next month", "aria-disabled": (index == last_view).then_some("true"),
                    onclick: move |_| if index < last_view { view.set(index + 1); hover.set(None); },
                    span { "aria-hidden": "true", "›" }
                }
            }
            div { class: "astryx-date-range-input__months",
                for month in index..index + count {
                    {
                        let year = month / 12 + 1;
                        let month_number = month % 12 + 1;
                        let month_name = MONTHS[month_number - 1];
                        let offset = (first_weekday(year, month_number) + 7 - week_start) % 7;
                        let day_count = (28..=31).rev().find(|day| is_valid_date(&format!("{year:04}-{month_number:02}-{day:02}"))).unwrap_or(28);
                        let title = format!("{month_name} {year}");
                        rsx! {
                            table { key: "{month}", role: "grid", "aria-label": title.clone(), "aria-multiselectable": "true",
                                caption { "{title}" }
                                thead { tr {
                                    for i in 0..7 {
                                        {let (short, long) = WEEKDAYS[(i + week_start) % 7]; rsx! { th { scope: "col", abbr: long, "{short}" } }}
                                    }
                                } }
                                tbody {
                                    for week in 0..(offset + day_count).div_ceil(7) {
                                        tr { key: "{week}",
                                            for column in 0..7 {
                                                {
                                                    let day = (week * 7 + column + 1).checked_sub(offset).filter(|day| (1..=day_count).contains(day));
                                                    if let Some(day) = day {
                                                        let iso = format!("{year:04}-{month_number:02}-{day:02}");
                                                        let reason = rejection.call(iso.clone());
                                                        let is_disabled = reason.is_some();
                                                        let is_selected = anchor.as_ref().map_or_else(|| value.as_ref().is_some_and(|range| range.start <= iso && iso <= range.end), |start| start == &iso);
                                                        let is_preview = preview.is_some_and(|(a, b)| a.min(b) <= &iso && &iso <= a.max(b));
                                                        let weekday = WEEKDAYS[(column + week_start) % 7].1;
                                                        let suffix = if is_selected { ", selected" } else { "" };
                                                        let accessible_name = format!("{weekday}, {month_name} {day}, {year}{suffix}");
                                                        let picked = iso.clone();
                                                        let pointed = iso.clone();
                                                        rsx! {
                                                            td { key: "{column}", role: "gridcell", "aria-selected": is_selected.to_string(), "data-preview": is_preview.then_some("true"),
                                                                button { r#type: "button", tabindex: -1, "aria-label": accessible_name,
                                                                    "data-range-day": iso, "aria-disabled": is_disabled.then_some("true"), title: reason,
                                                                    onmouseenter: move |_| { if has_anchor && !is_disabled { hover.set(Some(pointed.clone())); } else { hover.set(None); } },
                                                                    onclick: move |_| if !is_disabled { on_pick.call(picked.clone()); }, "{day}"
                                                                }
                                                            }
                                                        }
                                                    } else { rsx! { td { key: "{column}", role: "gridcell" } } }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
