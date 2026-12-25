use std::cell::Cell;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    CalendarConstraintDate, CalendarMonthCount, CalendarSystem, CalendarYearMonth,
    InternationalizationProvider, InternationalizationProviderProps, PlainDate,
    UseCalendarConstraintsOptions, UseCalendarDaysOptions, UseCalendarNavigationOptions,
    use_calendar_constraints, use_calendar_days, use_calendar_navigation,
};

#[test]
fn explicit_calendar_pager_and_grid_share_numbering_without_changing_locale_headers() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            InternationalizationProvider { locale: "zh-tw-u-ca-hebrew", calendar: CalendarSystem("roc"),
                CalendarProbe {}
            }
        }
    });
    dom.rebuild_in_place();
    assert!(render(&dom).contains("週一 2024-02-29"));
}

#[component]
fn CalendarProbe() -> Element {
    assert_eq!(
        InternationalizationProviderProps::use_calendar_system(None),
        CalendarSystem("roc"),
    );
    let calendar = CalendarSystem("buddhist");
    let nav = use_calendar_navigation(UseCalendarNavigationOptions {
        initial_value: Some("2024-02-29"),
        number_of_months: CalendarMonthCount::Two,
        calendar,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        nav.visible_calendar_months,
        [
            CalendarYearMonth {
                year: 2567,
                month: 2
            },
            CalendarYearMonth {
                year: 2567,
                month: 3
            },
        ],
    );
    let first = nav.visible_calendar_months[0];
    let grid = use_calendar_days(UseCalendarDaysOptions {
        calendar,
        week_starts_on: 1,
        has_variable_row_count: true,
        ..UseCalendarDaysOptions::new(first.year, first.month)
    })
    .unwrap();
    assert_eq!(
        grid.days().iter().find(|day| !day.is_outside).unwrap().date,
        nav.visible_months[0],
    );
    let leap = &grid.days()[31];
    assert!(!leap.is_outside);
    assert_eq!(leap.day_number, 29);
    let next_month = &grid.days()[32];
    assert!(next_month.is_outside);
    assert_eq!(next_month.day_number, 1);
    assert_eq!(next_month.date, nav.visible_months[1]);
    let header = &grid.day_names[0];
    let iso = &leap.iso;
    rsx! { output { "{header} {iso}" } }
}

#[test]
fn early_leap_date_keeps_local_predicate_fields_and_civil_span() {
    let received = Cell::new(None);
    let inspect = |date: CalendarConstraintDate| {
        received.set(Some((
            date.get_full_year(),
            date.get_month(),
            date.get_date(),
            date.get_day(),
        )));
        true
    };
    let predicates: [&dyn Fn(CalendarConstraintDate) -> bool; 1] = [&inspect];
    let date = |day| PlainDate {
        year: 96,
        month: 2,
        day,
    };
    let constraints = use_calendar_constraints(UseCalendarConstraintsOptions {
        min: Some("0096-02-27"),
        max: Some("0096-02-29"),
        min_range_span: Some(3),
        max_range_span: Some(3),
        range_anchor: Some(date(27)),
        date_constraints: &predicates,
    })
    .unwrap();
    assert!(constraints.is_date_disabled(date(28)));
    assert_eq!(received.get(), None);
    assert!(!constraints.is_date_disabled(date(29)));
    assert_eq!(received.get(), Some((96.0, 1.0, 29.0, 3.0)));
}
