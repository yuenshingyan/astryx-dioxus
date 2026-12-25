use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[path = "../src/toast/pattern.rs"]
mod pattern;

use pattern::{DemoToastViewport, use_demo_toasts};

#[component]
fn OverflowingDemo() -> Element {
    let toasts = use_demo_toasts();
    use_hook(move || {
        for message in [
            "Oldest message",
            "Same message",
            "Later message",
            "Same message",
            "Fourth message",
            "Newest message",
        ] {
            toasts.show(message);
        }
    });
    rsx! { DemoToastViewport { toasts, label: "Messages", dismiss_label: "Close message" } }
}

#[test]
fn demo_ssr_keeps_the_latest_five_in_order_without_browser_phase_attributes() {
    let html = render_element(rsx! { OverflowingDemo {} });
    assert!(!html.contains("Oldest message"));
    assert_eq!(html.matches("data-toast-id=").count(), 5);
    assert_eq!(html.matches("Same message").count(), 2);
    assert_eq!(html.matches("aria-label=\"Close message\"").count(), 5);
    let positions: Vec<_> = (2..=6)
        .map(|id| {
            html.find(&format!("data-toast-id=\"{id}\""))
                .expect("visible row")
        })
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(!html.contains("data-settled"));
    assert!(!html.contains("data-exiting"));
    assert!(!html.contains("data-astryx-media"));
    // Dismiss buttons retain their existing status slots; Toast must not add
    // a server-rendered live region of its own.
    assert_eq!(html.matches("role=\"status\"").count(), 5);
    assert_eq!(
        html.matches("class=\"astryx-button__status\" role=\"status\"")
            .count(),
        5
    );
}
