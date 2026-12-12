use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, Calendar, CalendarConstraintDate, HStack, PlainDate,
    SpacingStep, StackCrossAlignment, Text, TextColor, TextType, TextWeight,
    UseCalendarConstraintsOptions, UseCalendarDaysOptions, VStack, use_calendar_constraints,
    use_calendar_days,
};

use self::use_calendar_days::UseCalendarDaysMonthGrid;
use self::use_calendar_navigation::{
    CalendarNavigationBrowserProbes, UseCalendarNavigationMonthPager,
};

#[path = "use_calendar_days.rs"]
mod use_calendar_days;
#[path = "use_calendar_navigation.rs"]
mod use_calendar_navigation;

#[component]
pub(super) fn CalendarExamples() -> Element {
    let mut selected = use_signal(|| Some("2026-04-15".to_owned()));
    rsx! {
        section { id: "calendar-examples",
            h2 { "Calendar" }
            Calendar { value: selected(),
                min: "2026-04-10", max: "2026-05-20",
                on_change: move |date| selected.set(Some(date)),
            }
            CalendarSingleExample {}
            CalendarControlledEmptyExample {}
            CalendarHotelBookingExample {}
            UseCalendarDaysMonthGrid {}
            UseCalendarNavigationMonthPager {}
            CalendarNavigationBrowserProbes {}
            div { id: "calendar-automatic", h3 { "Automatic opening with bounds" }
                Calendar { min: "2024-02-10", max: "2024-02-20" }
            }
            div { id: "calendar-leap-year", h3 { "Leap-year keyboard navigation" }
                Calendar { default_focused_date: "2024-02-29" }
            }
        }
    }
}

#[component]
fn CalendarControlledEmptyExample() -> Element {
    let mut selected = use_signal(|| None::<String>);
    let mut reported = use_signal(String::new);
    rsx! {
        div { id: "calendar-controlled-empty",
            h3 { "Controlled empty selection" }
            p { "The caller can record a selection without accepting it." }
            output { "data-reported": "true", "{reported}" }
            button {
                r#type: "button",
                onclick: move |_| selected.set(Some("2026-04-20".to_owned())),
                "Set April 20"
            }
            button {
                r#type: "button",
                onclick: move |_| selected.set(None),
                "Clear selection"
            }
            Calendar {
                default_focused_date: "2026-04-15",
                value: selected(),
                on_change: move |date| reported.set(date),
            }
        }
    }
}

#[component]
fn CalendarSingleExample() -> Element {
    let mut selected = use_signal(|| Some("2026-01-15".to_owned()));
    let summary = selected.with(|value| match value {
        Some(date) => format!("Selected: {date}"),
        None => "Pick a date".to_owned(),
    });
    rsx! {
        div { id: "calendar-single",
            h3 { "Calendar — Single" }
            VStack { gap: SpacingStep::Four, h_align: StackCrossAlignment::Center,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                    "{summary}"
                }
                Calendar { default_focused_date: "2026-01-01", value: selected(),
                    on_change: move |date| selected.set(Some(date)),
                }
            }
        }
    }
}

fn is_not_monday(date: CalendarConstraintDate) -> bool {
    date.get_day() != 1.0
}

#[component]
fn CalendarHotelBookingExample() -> Element {
    let mut check_in = use_signal(|| None::<PlainDate>);
    let mut check_out = use_signal(|| None::<PlainDate>);
    let predicates: &[&dyn Fn(CalendarConstraintDate) -> bool] = &[&is_not_monday];
    let Ok(constraints) = use_calendar_constraints(UseCalendarConstraintsOptions {
        min: Some("2026-06-05"),
        max: Some("2026-06-25"),
        max_range_span: Some(8),
        range_anchor: if check_out().is_some() {
            None
        } else {
            check_in()
        },
        date_constraints: predicates,
        ..UseCalendarConstraintsOptions::default()
    }) else {
        return rsx! { p { "Unable to configure the booking season." } };
    };
    let Ok(grid) = use_calendar_days(UseCalendarDaysOptions {
        has_variable_row_count: true,
        ..UseCalendarDaysOptions::new(2026, 6)
    }) else {
        return rsx! { p { "Unable to display June 2026." } };
    };
    let summary = match (check_in(), check_out()) {
        (Some(start), Some(end)) => format!("Booked: Jun {} – Jun {}", start.day, end.day),
        (Some(start), None) => format!("Check-in: Jun {} (pick check-out)", start.day),
        _ => "Pick a check-in date".to_owned(),
    };
    rsx! {
        div { id: "calendar-hotel-booking",
            h3 { "useCalendarConstraints — Hotel Booking Range" }
            VStack { gap: SpacingStep::Three,
                VStack { gap: SpacingStep::One,
                    Text { weight: TextWeight::Bold, "Hotel Booking — June 2026" }
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                        "Season: Jun 5 – Jun 25 · Max stay: 7 nights · Closed Mondays"
                    }
                }
                HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                    Text { text_type: TextType::SUPPORTING, "{summary}" }
                    if check_in().is_some() {
                        Button { label: "Reset", size: ButtonSize::Small, variant: ButtonVariant::Secondary,
                            onclick: move |_| { check_in.set(None); check_out.set(None); }
                        }
                    }
                }
                table { style: "table-layout:fixed;width:280px;max-width:100%",
                    thead { tr {
                        for (column, name) in grid.day_names.iter().enumerate() {
                            th { key: "{column}", scope: "col",
                                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{name}" }
                            }
                        }
                    } }
                    tbody {
                        for week in grid.weeks() {
                            tr { key: "{week[0].iso}",
                                for day in week {
                                    td { key: "{day.iso}", style: "text-align:center",
                                        if !day.is_outside {
                                            {
                                                let date = day.date;
                                                let is_disabled = constraints.is_date_disabled(date);
                                                let is_selected = check_in() == Some(date) || check_out() == Some(date);
                                                let border = if is_selected { "1px solid currentColor" } else { "none" };
                                                let opacity = if is_disabled { "0.35" } else { "1" };
                                                let cursor = if is_disabled { "not-allowed" } else { "pointer" };
                                                rsx! {
                                                    button { r#type: "button", disabled: is_disabled,
                                                        "data-date": day.iso.clone(), "aria-pressed": is_selected.to_string(),
                                                        "aria-label": format!("June {}", day.day_number),
                                                        style: "width:32px;height:32px;border-radius:6px;border:{border};background:transparent;opacity:{opacity};cursor:{cursor}",
                                                        onclick: move |_| {
                                                            if is_disabled { return; }
                                                            if check_in().is_none_or(|start| date.day <= start.day) || check_out().is_some() {
                                                                check_in.set(Some(date));
                                                                check_out.set(None);
                                                            } else {
                                                                check_out.set(Some(date));
                                                            }
                                                        },
                                                        Text { color: if is_disabled { TextColor::SECONDARY } else { TextColor::PRIMARY },
                                                            "{day.day_number}"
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
    }
}
