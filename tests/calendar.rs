use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::Calendar;

#[test]
fn selected_day_button_name_includes_selection() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { default_focused_date: "2026-04-15", value: "2026-04-16" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("aria-label=\"Thursday, April 16, 2026, selected\""));
    assert!(html.contains("aria-label=\"Wednesday, April 15, 2026\""));
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    assert_eq!(html.matches(", selected\"").count(), 1);
}

#[test]
fn weekday_headers_use_three_letter_names_in_sunday_first_order() {
    let mut dom = VirtualDom::new(|| rsx! { Calendar { default_focused_date: "2026-04-15" } });
    dom.rebuild_in_place();
    let html = render(&dom);

    let mut remaining = html.as_str();
    for (short, full) in [
        ("Sun", "Sunday"),
        ("Mon", "Monday"),
        ("Tue", "Tuesday"),
        ("Wed", "Wednesday"),
        ("Thu", "Thursday"),
        ("Fri", "Friday"),
        ("Sat", "Saturday"),
    ] {
        let header = format!("abbr=\"{full}\">{short}</th>");
        let (_, next) = remaining.split_once(&header).expect(&header);
        remaining = next;
    }
}

#[test]
fn an_empty_selection_keeps_date_only_button_names() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { default_focused_date: "2026-04-15" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("aria-label=\"Wednesday, April 15, 2026\""));
    assert!(!html.contains("aria-selected=\"true\""));
    assert!(!html.contains(", selected\""));
}

#[test]
fn automatic_opening_focus_uses_the_selected_date_or_closest_bound() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar { value: "2026-04-15" }
            Calendar { value: "2026-03-15", min: "2026-05-10" }
            Calendar { value: "2026-07-15", max: "2026-06-20" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    for iso in ["2026-04-15", "2026-05-10", "2026-06-20"] {
        let date = format!("data-date=\"{iso}\"");
        let active_count = html
            .split('<')
            .filter(|tag| tag.starts_with("button "))
            .filter(|button| {
                // Dioxus SSR serializes integer attributes without quotes.
                button.contains(&date) && button.split([' ', '>']).any(|attr| attr == "tabindex=0")
            })
            .count();
        assert_eq!(active_count, 1, "{iso} should be the initial tab stop");
    }
}

#[test]
fn automatic_opening_without_selection_waits_for_client_today() {
    let mut dom = VirtualDom::new(|| rsx! { Calendar { min: "2026-01-01" } });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("aria-busy=\"true\""));
    assert!(!html.contains("role=\"grid\""));
}

#[test]
fn the_default_grid_has_six_rows_with_disabled_unselected_outside_days() {
    let mut dom = VirtualDom::new(|| {
        rsx! { Calendar { default_focused_date: "2024-03-01", value: "2024-02-29" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert_eq!(html.matches("role=\"gridcell\"").count(), 42);
    assert_eq!(html.matches("data-outside=\"true\"").count(), 11);
    assert!(!html.contains("aria-selected=\"true\""));
    assert!(!html.contains("scope=\"row\""));
    for iso in ["2024-02-29", "2024-04-06"] {
        let date = format!("data-date=\"{iso}\"");
        let button = html
            .split('<')
            .find(|tag| tag.starts_with("button ") && tag.contains(&date))
            .expect(&date);
        assert!(button.contains("data-outside=\"true\""));
        assert!(button.contains("disabled"));
        assert!(button.split([' ', '>']).any(|attr| attr == "tabindex=-1"));
    }
    assert!(html.contains("aria-label=\"Thursday, February 29, 2024\""));
}

#[test]
fn spillover_does_not_render_out_of_range_iso_years() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Calendar { default_focused_date: "0001-01-01" }
            Calendar { default_focused_date: "9999-12-31" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);

    assert_eq!(html.matches("role=\"gridcell\"").count(), 84);
    assert!(!html.contains("data-date=\"0000-"));
    assert!(!html.contains("data-date=\"10000-"));
}
