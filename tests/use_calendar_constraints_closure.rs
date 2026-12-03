use std::cell::Cell;

use astryx_dioxus::{
    CalendarConstraintDate, PlainDate, UseCalendarConstraintsOptions, use_calendar_constraints,
};

fn date(year: i32, month: u8, day: u8) -> PlainDate {
    PlainDate { year, month, day }
}

#[test]
fn optional_bounds_parse_independently_and_include_their_endpoints() {
    let min_only = use_calendar_constraints(UseCalendarConstraintsOptions {
        min: Some("2026-06-10"),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(min_only.min_date, Some(date(2026, 6, 10)));
    assert_eq!(min_only.max_date, None);
    assert!(min_only.is_date_disabled(date(2026, 6, 9)));
    assert!(!min_only.is_date_disabled(date(2026, 6, 10)));
    assert!(!min_only.is_date_disabled(date(2027, 1, 1)));

    let max_only = use_calendar_constraints(UseCalendarConstraintsOptions {
        max: Some("2026-06-20"),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(max_only.min_date, None);
    assert_eq!(max_only.max_date, Some(date(2026, 6, 20)));
    assert!(!max_only.is_date_disabled(date(2025, 12, 31)));
    assert!(!max_only.is_date_disabled(date(2026, 6, 20)));
    assert!(max_only.is_date_disabled(date(2026, 6, 21)));
}

#[test]
fn clearing_anchor_deactivates_spans_without_removing_bounds_or_predicates() {
    let allow = |day: CalendarConstraintDate| day.get_date() != 14.0;
    let rules: [&dyn Fn(CalendarConstraintDate) -> bool; 1] = [&allow];
    let options = UseCalendarConstraintsOptions {
        min: Some("2026-06-01"),
        max: Some("2026-06-30"),
        min_range_span: Some(3),
        max_range_span: Some(4),
        range_anchor: Some(date(2026, 6, 10)),
        date_constraints: &rules,
    };
    let anchored = use_calendar_constraints(options).unwrap();
    let cleared = use_calendar_constraints(UseCalendarConstraintsOptions {
        range_anchor: None,
        ..options
    })
    .unwrap();
    for candidate in [date(2026, 6, 9), date(2026, 6, 11), date(2026, 6, 20)] {
        assert!(anchored.is_date_disabled(candidate), "{candidate:?}");
        assert!(!cleared.is_date_disabled(candidate), "{candidate:?}");
    }
    for candidate in [date(2026, 5, 31), date(2026, 6, 14), date(2026, 7, 1)] {
        assert!(cleared.is_date_disabled(candidate), "{candidate:?}");
    }
}

#[test]
fn anchor_exception_belongs_only_to_minimum_span() {
    let anchor = date(2026, 6, 10);
    let options = UseCalendarConstraintsOptions {
        range_anchor: Some(anchor),
        min_range_span: Some(3),
        max_range_span: Some(1),
        ..Default::default()
    };
    let view = use_calendar_constraints(options).unwrap();
    // Availability deliberately cannot enforce the caller's second-click policy:
    // the picked start must stay enabled even when a one-day range is forbidden.
    assert!(!view.is_date_disabled(anchor));
    assert!(view.is_date_disabled(date(2026, 6, 9)));
    assert!(view.is_date_disabled(date(2026, 6, 11)));

    let outside_bounds = use_calendar_constraints(UseCalendarConstraintsOptions {
        min: Some("2026-06-11"),
        ..options
    })
    .unwrap();
    assert!(outside_bounds.is_date_disabled(anchor));

    let reject = |_: CalendarConstraintDate| false;
    let rules: [&dyn Fn(CalendarConstraintDate) -> bool; 1] = [&reject];
    let rejected = use_calendar_constraints(UseCalendarConstraintsOptions {
        date_constraints: &rules,
        ..options
    })
    .unwrap();
    assert!(rejected.is_date_disabled(anchor));
}

#[test]
fn every_cell_check_runs_predicates_synchronously_against_current_caller_data() {
    let is_available = Cell::new(true);
    let calls = Cell::new(0);
    let allow = |day: CalendarConstraintDate| {
        assert_eq!(day.get_full_year(), 2026.0);
        assert_eq!(day.get_month(), 5.0);
        assert_eq!(day.get_date(), 15.0);
        calls.set(calls.get() + 1);
        is_available.get()
    };
    let rules: [&dyn Fn(CalendarConstraintDate) -> bool; 1] = [&allow];
    let view = use_calendar_constraints(UseCalendarConstraintsOptions {
        date_constraints: &rules,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(calls.get(), 0);
    assert!(!view.is_date_disabled(date(2026, 6, 15)));
    assert_eq!(calls.get(), 1);
    is_available.set(false);
    assert!(view.is_date_disabled(date(2026, 6, 15)));
    assert_eq!(calls.get(), 2);
    is_available.set(true);
    assert!(!view.is_date_disabled(date(2026, 6, 15)));
    assert_eq!(calls.get(), 3);
}
