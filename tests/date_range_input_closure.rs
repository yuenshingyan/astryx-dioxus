use dioxus::prelude::*;

use astryx_dioxus::{DateRange, DateRangeInput};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn reject_rendered_change(_: Option<DateRange>) {
    panic!("rendering must not request a change");
}

#[test]
fn loading_keeps_the_trigger_focusable_and_replaces_clear_with_spinner() {
    let html = render(|| {
        rsx! {
            DateRangeInput {
                id: "pending-range", label: "Report", is_loading: true,
                value: DateRange { start: "2026-06-01".into(), end: "2026-06-30".into() },
                on_change: reject_rendered_change,
            }
        }
    });
    let trigger = html
        .split('<')
        .find(|tag| tag.starts_with("button ") && tag.contains("id=\"pending-range\""))
        .and_then(|tag| tag.split_once('>').map(|(attributes, _)| attributes))
        .unwrap_or_default();
    for attribute in [
        "type=\"button\"",
        "aria-disabled=\"true\"",
        "aria-busy=\"true\"",
        "aria-expanded=\"false\"",
    ] {
        assert!(trigger.contains(attribute), "{attribute}: {html}");
    }
    assert!(!trigger.contains(" disabled="), "{html}");
    assert!(!trigger.contains("tabindex=\"-1\""), "{html}");
    assert!(html.contains("2026-06-01 – 2026-06-30"), "{html}");
    assert!(html.contains("astryx-spinner"), "{html}");
    assert!(!html.contains("astryx-input-clear-button"), "{html}");
    assert!(!html.contains("data-range-day="), "{html}");
}

#[test]
fn container_and_control_styles_do_not_leak_to_the_native_trigger() {
    let html = render(|| {
        rsx! {
            DateRangeInput {
                id: "styled-range", label: "Report", "data-report": "quarterly",
                container_class: "closure-field", container_style: "margin:3px",
                control_class: "closure-box", control_style: "padding:5px",
                style: "letter-spacing:1px", title: "Choose reporting dates",
                on_change: |_| {},
            }
        }
    });
    let tag_with = |needle: &str| {
        html.split('<')
            .find(|tag| tag.contains(needle))
            .and_then(|tag| tag.split_once('>').map(|(attributes, _)| attributes))
            .unwrap_or_default()
    };
    let trigger = tag_with("id=\"styled-range\"");
    assert!(trigger.starts_with("button "), "{html}");
    assert!(trigger.contains("data-report=\"quarterly\""), "{html}");
    assert!(
        trigger.contains("title=\"Choose reporting dates\""),
        "{html}"
    );
    assert!(trigger.contains("letter-spacing:1px"), "{html}");
    for token in ["closure-field", "closure-box", "margin:3px", "padding:5px"] {
        assert!(!trigger.contains(token), "{token}: {html}");
    }
    let field = tag_with("closure-field");
    assert!(field.starts_with("div "), "{html}");
    assert!(field.contains("astryx-date-range-input-field"), "{html}");
    assert!(field.contains("margin:3px"), "{html}");
    let control = tag_with("closure-box");
    assert!(control.starts_with("div "), "{html}");
    assert!(
        control.contains("astryx-date-range-input closure-box"),
        "{html}"
    );
    assert!(control.contains("padding:5px"), "{html}");
}
