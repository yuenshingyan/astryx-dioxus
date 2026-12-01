use std::cell::Cell;

use astryx_dioxus::{
    CalendarConstraintDate, PlainDate, UseCalendarConstraintsError, UseCalendarConstraintsOptions,
    use_calendar_constraints,
};

fn date(year: i32, month: u8, day: u8) -> PlainDate {
    PlainDate { year, month, day }
}

#[test]
fn defaults_are_unbounded_and_explicit_bounds_are_inclusive() {
    let unconstrained = use_calendar_constraints(UseCalendarConstraintsOptions::default()).unwrap();
    assert_eq!(
        (unconstrained.min_date, unconstrained.max_date),
        (None, None)
    );
    assert!(!unconstrained.is_date_disabled(date(2025, 12, 31)));

    let bounded = use_calendar_constraints(UseCalendarConstraintsOptions {
        min: Some("2026-01-01"),
        max: Some("2026-06-30"),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(bounded.min_date, Some(date(2026, 1, 1)));
    assert_eq!(bounded.max_date, Some(date(2026, 6, 30)));
    assert!(bounded.is_date_disabled(date(2025, 12, 31)));
    assert!(!bounded.is_date_disabled(date(2026, 1, 1)));
    assert!(!bounded.is_date_disabled(date(2026, 6, 30)));
    assert!(bounded.is_date_disabled(date(2026, 7, 1)));
}

#[test]
fn spans_only_apply_after_anchoring_and_count_both_endpoints_in_both_directions() {
    let options = UseCalendarConstraintsOptions {
        min_range_span: Some(3),
        max_range_span: Some(4),
        ..Default::default()
    };
    let unanchored = use_calendar_constraints(options).unwrap();
    assert!(!unanchored.is_date_disabled(date(2024, 2, 26)));
    assert!(!unanchored.is_date_disabled(date(2024, 3, 2)));

    let anchored = use_calendar_constraints(UseCalendarConstraintsOptions {
        range_anchor: Some(date(2024, 3, 1)),
        ..options
    })
    .unwrap();
    for (candidate, is_disabled) in [
        (date(2024, 2, 26), true),
        (date(2024, 2, 27), false),
        (date(2024, 2, 28), false),
        (date(2024, 2, 29), true),
        (date(2024, 3, 1), false),
        (date(2024, 3, 2), true),
        (date(2024, 3, 3), false),
        (date(2024, 3, 4), false),
        (date(2024, 3, 5), true),
    ] {
        assert_eq!(
            anchored.is_date_disabled(candidate),
            is_disabled,
            "{candidate:?}"
        );
    }
}

#[test]
fn predicates_receive_civil_date_fields_and_short_circuit_after_the_first_rejection() {
    let calls = Cell::new(0);
    let not_sunday = |day: CalendarConstraintDate| day.get_day() != 0.0;
    let not_sold_out = |day: CalendarConstraintDate| {
        calls.set(calls.get() + 1);
        assert_eq!(day.get_full_year(), 2026.0);
        assert_eq!(day.get_month(), 1.0);
        day.get_date() != 3.0
    };
    let rules: [&dyn Fn(CalendarConstraintDate) -> bool; 2] = [&not_sunday, &not_sold_out];
    let view = use_calendar_constraints(UseCalendarConstraintsOptions {
        min: Some("2026-02-01"),
        max: Some("2026-02-28"),
        date_constraints: &rules,
        range_anchor: Some(date(2026, 2, 3)),
        min_range_span: Some(2),
        max_range_span: Some(3),
    })
    .unwrap();
    assert!(view.is_date_disabled(date(2026, 1, 31))); // Before min.
    assert!(view.is_date_disabled(date(2026, 2, 1))); // Sunday, within bounds and span.
    assert!(view.is_date_disabled(date(2026, 2, 6))); // After max span.
    assert_eq!(calls.get(), 0);
    assert!(!view.is_date_disabled(date(2026, 2, 2)));
    assert!(view.is_date_disabled(date(2026, 2, 3))); // The anchor can still fail a custom rule.
    assert_eq!(calls.get(), 2);
}

#[test]
fn malformed_options_are_errors_and_invalid_cell_dates_are_disabled() {
    for (options, error) in [
        (
            UseCalendarConstraintsOptions {
                min: Some("2026-2-01"),
                ..Default::default()
            },
            UseCalendarConstraintsError::MinDate,
        ),
        (
            UseCalendarConstraintsOptions {
                max: Some("2026-02-29"),
                ..Default::default()
            },
            UseCalendarConstraintsError::MaxDate,
        ),
        (
            UseCalendarConstraintsOptions {
                range_anchor: Some(date(2026, 0, 1)),
                ..Default::default()
            },
            UseCalendarConstraintsError::RangeAnchor,
        ),
    ] {
        assert_eq!(use_calendar_constraints(options).err(), Some(error));
    }
    let view = use_calendar_constraints(UseCalendarConstraintsOptions::default()).unwrap();
    assert!(view.is_date_disabled(date(2026, 2, 29)));
    assert!(!view.is_date_disabled(date(2024, 2, 29)));
}
