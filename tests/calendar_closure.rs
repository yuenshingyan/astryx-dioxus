use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::Calendar;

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
