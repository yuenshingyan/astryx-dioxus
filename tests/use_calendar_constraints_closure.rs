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
fn scheduling_rules_combine_recurring_closures_with_exact_unavailable_dates() {
    let holidays = [(2026.0, 5.0, 19.0)];
    let blackouts = [(2026.0, 5.0, 20.0)];
    let sold_out = [(2026.0, 5.0, 23.0)];
    let is_open_weekday = |day: CalendarConstraintDate| day.get_day() != 1.0;
    let is_available = |day: CalendarConstraintDate| {
        let key = (day.get_full_year(), day.get_month(), day.get_date());
        !holidays.contains(&key) && !blackouts.contains(&key) && !sold_out.contains(&key)
    };
    let rules: [&dyn Fn(CalendarConstraintDate) -> bool; 2] = [&is_open_weekday, &is_available];
    let view = use_calendar_constraints(UseCalendarConstraintsOptions {
        date_constraints: &rules,
        ..Default::default()
    })
    .unwrap();

    for candidate in [
        date(2026, 6, 1),
        date(2026, 6, 8),
        date(2026, 6, 15),
        date(2026, 6, 22),
        date(2026, 6, 29),
        date(2026, 6, 19), // Holiday.
        date(2026, 6, 20), // Blackout.
        date(2026, 6, 23), // Sold out.
    ] {
        assert!(view.is_date_disabled(candidate), "{candidate:?}");
    }
    for candidate in [
        date(2026, 6, 18),
        date(2026, 6, 21),
        date(2026, 6, 24),
        date(2026, 7, 19), // Same day number, different month.
        date(2027, 6, 19), // Same month/day, different year.
    ] {
        assert!(!view.is_date_disabled(candidate), "{candidate:?}");
    }
}

#[test]
fn bespoke_range_availability_combines_season_span_and_weekly_closures() {
    let is_open_weekday = |day: CalendarConstraintDate| day.get_day() != 1.0;
    let rules: [&dyn Fn(CalendarConstraintDate) -> bool; 1] = [&is_open_weekday];
    let options = UseCalendarConstraintsOptions {
        min: Some("2026-06-05"),
        max: Some("2026-06-25"),
        max_range_span: Some(8), // Seven nights, counting both endpoints.
        date_constraints: &rules,
        ..Default::default()
    };
    let choosing_start = use_calendar_constraints(options).unwrap();
    let choosing_end = use_calendar_constraints(UseCalendarConstraintsOptions {
        range_anchor: Some(date(2026, 6, 10)),
        ..options
    })
    .unwrap();
    let completed_or_cancelled = use_calendar_constraints(options).unwrap();

    assert!(!choosing_start.is_date_disabled(date(2026, 6, 25)));
    assert!(!choosing_end.is_date_disabled(date(2026, 6, 17)));
    assert!(choosing_end.is_date_disabled(date(2026, 6, 18)));
    assert!(choosing_end.is_date_disabled(date(2026, 6, 15))); // Closed Monday.
    assert!(!choosing_end.is_date_disabled(date(2026, 6, 16))); // Endpoint-only rule.
    assert!(!completed_or_cancelled.is_date_disabled(date(2026, 6, 25)));
    for view in [&choosing_start, &choosing_end, &completed_or_cancelled] {
        assert!(view.is_date_disabled(date(2026, 6, 4)));
        assert!(view.is_date_disabled(date(2026, 6, 26)));
        assert!(view.is_date_disabled(date(2026, 6, 8)));
    }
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
