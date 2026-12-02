use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, CalendarMonthCount, CalendarNavigation, CalendarSystem,
    HStack, InternationalizationProvider, PlainDate, SpacingStep, StackCrossAlignment,
    StackMainAlignment, Text, TextColor, TextType, TextWeight, UseCalendarDaysOptions,
    UseCalendarNavigationOptions, VStack, use_calendar_days, use_calendar_navigation,
};

// The headless outputs can be checked in Wasm without modifying the named pager.
#[component]
pub(super) fn CalendarNavigationBrowserProbes() -> Element {
    if !is_probe_requested() {
        return rsx! {};
    }
    rsx! {
        div { id: "calendar-navigation-browser-probes", hidden: true,
            InternationalizationProvider { locale: "fr-u-ca-hebrew", calendar: CalendarSystem("buddhist"),
                NavigationProbe { id: "default", initial: "2026-06-18" }
            }
            InternationalizationProvider { locale: "en",
                NavigationProbe { id: "persian", initial: "2024-03-25", calendar: CalendarSystem("persian") }
                NavigationProbe { id: "hebrew", initial: "2024-09-19", calendar: CalendarSystem("hebrew") }
            }
        }
    }
}

fn is_probe_requested() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.location().search().ok())
            .is_some_and(|search| {
                search
                    .trim_start_matches('?')
                    .split('&')
                    .any(|parameter| parameter == "calendar-navigation-probes=1")
            })
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}

#[component]
fn NavigationProbe(
    id: &'static str,
    initial: &'static str,
    #[props(default)] calendar: Option<CalendarSystem<'static>>,
) -> Element {
    let mut options = UseCalendarNavigationOptions {
        initial_value: Some(initial),
        ..Default::default()
    };
    if let Some(calendar) = calendar {
        options.calendar = calendar;
        options.number_of_months = CalendarMonthCount::Two;
    }
    let Ok(nav) = use_calendar_navigation(options) else {
        return rsx! { output { "Unable to resolve calendar probe" } };
    };
    let iso = |PlainDate { year, month, day }| format!("{year:04}-{month:02}-{day:02}");
    let visible = nav
        .visible_months
        .iter()
        .copied()
        .map(iso)
        .collect::<Vec<_>>()
        .join(",");
    let calendar_months = nav
        .visible_calendar_months
        .iter()
        .map(|pair| format!("{}-{:02}", pair.year, pair.month))
        .collect::<Vec<_>>()
        .join(",");
    rsx! {
        output {
            "data-probe": id,
            "data-base-month": iso(nav.base_month),
            "data-visible-months": visible,
            "data-calendar-months": calendar_months,
            "{nav.month_year_label}"
        }
    }
}

#[component]
pub(super) fn UseCalendarNavigationMonthPager() -> Element {
    let mut focus_date = use_signal(|| "2026-06-01".to_owned());
    let iso = focus_date();
    let nav = use_calendar_navigation(UseCalendarNavigationOptions {
        focus_date: Some(&iso),
        on_focus_date_change: Some(use_callback(move |iso| focus_date.set(iso))),
        ..Default::default()
    });
    let focus_request = nav
        .as_ref()
        .ok()
        .and_then(|nav| nav.pending_focus.clone().map(|iso| (nav.base_month, iso)));
    use_effect(use_reactive!(|focus_request| {
        if let Some((_, iso)) = focus_request {
            focus_day(&iso);
        }
    }));
    let grid_options = nav.as_ref().map_or_else(
        |_| UseCalendarDaysOptions::new(2026, 6),
        |nav| {
            let month = nav.visible_calendar_months[0];
            UseCalendarDaysOptions::new(month.year, month.month)
        },
    );
    let grid = use_calendar_days(UseCalendarDaysOptions {
        has_variable_row_count: true,
        ..grid_options
    });
    let (Ok(nav), Ok(grid)) = (nav, grid) else {
        return rsx! { p { "Unable to display the requested month." } };
    };
    let days: Rc<[String]> = grid
        .days()
        .iter()
        .filter(|day| !day.is_outside)
        .map(|day| day.iso.clone())
        .collect();
    let nav = Rc::new(nav);
    let previous = Rc::clone(&nav);
    let next = Rc::clone(&nav);

    rsx! {
        div { id: "use-calendar-navigation-month-pager",
            h3 { "useCalendarNavigation — Month Pager" }
            VStack { class: "astryx-calendar-month-pager", gap: SpacingStep::Three,
                HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center, h_align: StackMainAlignment::Between,
                    Button { label: "Previous", size: ButtonSize::Small, variant: ButtonVariant::Secondary,
                        aria_label: "Previous month", onclick: move |_| { let _ = previous.navigate_month(-1, None, None); } }
                    div { id: "calendar-month-pager-label", "aria-live": "polite",
                        Text { weight: TextWeight::Bold, "{nav.month_year_label}" }
                    }
                    Button { label: "Next", size: ButtonSize::Small, variant: ButtonVariant::Secondary,
                        aria_label: "Next month", onclick: move |_| { let _ = next.navigate_month(1, None, None); } }
                }
                table { "aria-labelledby": "calendar-month-pager-label",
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
                                    {
                                        let is_outside = day.is_outside;
                                        let number = day.day_number;
                                        let iso = day.iso.clone();
                                        let key_iso = iso.clone();
                                        let focus_nav = Rc::clone(&nav);
                                        let key_nav = Rc::clone(&nav);
                                        let dates = Rc::clone(&days);
                                        rsx! {
                                            td { key: "{day.iso}",
                                                button { r#type: "button", "data-date": day.iso.clone(),
                                                    disabled: is_outside,
                                                    "aria-hidden": is_outside.then_some("true"),
                                                    "aria-label": (!is_outside).then(|| format!("{} {number}", nav.month_year_label)),
                                                    tabindex: if is_outside { -1 } else { 0 },
                                                    onfocus: move |_| {
                                                        if focus_nav.pending_focus.as_deref() == Some(iso.as_str()) {
                                                            focus_nav.clear_pending_focus();
                                                        }
                                                    },
                                                    onkeydown: move |event| {
                                                        if !is_outside {
                                                            handle_day_key(event, &key_iso, number, &dates, &key_nav);
                                                        }
                                                    },
                                                    Text { color: if is_outside { TextColor::SECONDARY } else { TextColor::PRIMARY }, "{number}" }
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

fn handle_day_key(
    event: KeyboardEvent,
    iso: &str,
    number: u8,
    dates: &[String],
    nav: &CalendarNavigation,
) {
    let (step, offset) = match event.key() {
        Key::ArrowLeft => (if is_rtl(iso) { 1 } else { -1 }, 1),
        Key::ArrowRight => (if is_rtl(iso) { -1 } else { 1 }, 1),
        Key::ArrowUp => (-1, 7),
        Key::ArrowDown => (1, 7),
        _ => return,
    };
    event.prevent_default();
    let index = i32::from(number) - 1 + step * offset;
    if let Some(target) = usize::try_from(index)
        .ok()
        .and_then(|index| dates.get(index))
    {
        focus_day(target);
    } else {
        let _ = nav.navigate_month(step, Some(iso), (offset == 1).then_some(offset));
    }
}

#[cfg(target_arch = "wasm32")]
fn day_button(iso: &str) -> Option<web_sys::HtmlElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id("use-calendar-navigation-month-pager")?
        .query_selector(&format!("button[data-date=\"{iso}\"]:enabled"))
        .ok()??
        .dyn_into()
        .ok()
}

fn focus_day(_iso: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(button) = day_button(_iso) {
        let _ = button.focus();
    }
}

fn is_rtl(_iso: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        day_button(_iso).is_some_and(|button| button.matches(":dir(rtl)").unwrap_or(false))
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}
