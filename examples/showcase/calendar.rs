use dioxus::prelude::*;

use astryx_dioxus::{
    Calendar, SpacingStep, StackCrossAlignment, Text, TextColor, TextType, VStack,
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
