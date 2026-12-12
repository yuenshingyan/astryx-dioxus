use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::Calendar;

#[test]
fn showcase_single_date_opens_on_value_without_emitting_a_change() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar {
                value: "2026-04-15",
                on_change: move |_| -> () {
                    panic!("rendering must not request a selection change");
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let selected = html
        .split('<')
        .find(|tag| tag.starts_with("button ") && tag.contains("data-date=\"2026-04-15\""))
        .expect("selected date button");

    assert!(html.contains("April 2026"));
    assert_eq!(html.matches("role=\"grid\"").count(), 1);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert!(selected.contains("aria-label=\"Wednesday, April 15, 2026, selected\""));
    assert!(selected.split([' ', '>']).any(|attr| attr == "tabindex=0"));
    assert!(!selected.contains("disabled"));
}

#[test]
fn named_single_example_keeps_january_first_focus_and_fifteenth_selection() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { default_focused_date: "2026-01-01", value: "2026-01-15" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let button = |iso: &str| {
        let date = format!("data-date=\"{iso}\"");
        html.split('<')
            .find(|tag| tag.starts_with("button ") && tag.contains(&date))
            .expect("January date button")
    };

    assert!(html.contains("January 2026"));
    assert_eq!(html.matches("role=\"grid\"").count(), 1);
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert!(
        button("2026-01-01")
            .split([' ', '>'])
            .any(|attr| attr == "tabindex=0")
    );
    assert!(button("2026-01-15").contains("Thursday, January 15, 2026, selected"));
    assert!(!button("2026-01-01").contains(", selected"));
}

#[test]
fn explicit_empty_controlled_selection_renders_one_unselected_month() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { default_focused_date: "2026-04-15", value: None::<String> } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert_eq!(html.matches("role=\"grid\"").count(), 1);
    assert_eq!(html.matches("aria-selected=\"false\"").count(), 42);
    assert!(!html.contains("aria-selected=\"true\""));
    assert!(html.contains("April 2026"));
}

#[test]
fn default_fixed_rows_do_not_shrink_for_four_or_five_week_months() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar { default_focused_date: "2026-02-15" }
            Calendar { default_focused_date: "2026-04-15" }
            Calendar { default_focused_date: "2026-05-15" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let bodies: Vec<_> = html.split("<tbody>").skip(1).collect();

    assert_eq!(bodies.len(), 3);
    for body in bodies {
        let (body, _) = body.split_once("</tbody>").expect("calendar body end");
        assert_eq!(body.matches("<tr").count(), 6);
        assert_eq!(body.matches("role=\"gridcell\"").count(), 42);
    }
    assert_eq!(html.matches("scope=\"col\"").count(), 21);
    assert!(!html.contains("scope=\"row\""));
    assert!(!html.contains("role=\"rowheader\""));
}

#[test]
fn inclusive_bounds_disable_only_dates_outside_the_window_including_leap_day() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar {
                default_focused_date: "2024-02-28",
                min: "2024-02-28",
                max: "2024-02-29",
                value: "2024-02-29",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("February 2024"));
    assert!(html.contains("data-min=\"2024-02-28\""));
    assert!(html.contains("data-max=\"2024-02-29\""));
    for (iso, is_disabled) in [
        ("2024-02-27", true),
        ("2024-02-28", false),
        ("2024-02-29", false),
        ("2024-03-01", true),
    ] {
        let date = format!("data-date=\"{iso}\"");
        let button = html
            .split('<')
            .find(|tag| tag.starts_with("button ") && tag.contains(&date))
            .expect(&date);
        assert_eq!(button.contains("disabled"), is_disabled, "{iso}");
    }
    assert!(html.contains("aria-label=\"Thursday, February 29, 2024, selected\""));
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
}

#[test]
fn equal_bounds_leave_exactly_one_enabled_date() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar {
                default_focused_date: "2026-04-15",
                min: "2026-04-15",
                max: "2026-04-15",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let enabled: Vec<_> = html
        .split('<')
        .filter(|tag| {
            tag.starts_with("button ") && tag.contains("data-date=") && !tag.contains("disabled")
        })
        .collect();

    assert_eq!(enabled.len(), 1);
    assert!(enabled[0].contains("data-date=\"2026-04-15\""));
    assert!(
        enabled[0]
            .split([' ', '>'])
            .any(|attr| attr == "tabindex=0")
    );
    assert!(!html.contains("aria-selected=\"true\""));
}

#[test]
fn automatic_opening_clamps_focus_without_selecting_the_bound() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { value: "2026-03-15", min: "2026-05-10", max: "2026-05-20" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let active = html
        .split('<')
        .find(|tag| tag.starts_with("button ") && tag.contains("data-date=\"2026-05-10\""))
        .expect("clamped opening day");

    assert!(active.split([' ', '>']).any(|attr| attr == "tabindex=0"));
    assert!(!active.contains("disabled"));
    assert!(!html.contains("aria-selected=\"true\""));
    assert!(!html.contains(", selected\""));
    assert!(html.contains("May 2026"));
}
