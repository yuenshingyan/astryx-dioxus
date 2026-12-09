use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{RadioIndicator, RadioIndicatorState};

#[component]
fn EmptyChild() -> Element {
    rsx! {}
}

#[test]
fn shallow_empty_scalars_preserve_the_state_mark() {
    let absent_text: Option<&str> = None;
    let absent_element: Option<Element> = None;
    let empty_text = String::new();
    // Raw booleans are not Dioxus children. Both boolean scalar values must be
    // normalized to absence, rather than wrapped as an empty-rendering element.
    let cases = [
        ("omitted / undefined", None),
        ("null element", absent_element),
        ("null scalar", Some(rsx! { {absent_text} })),
        ("false scalar", None),
        ("true scalar", None),
        ("static empty string", Some(rsx! { "" })),
        ("dynamic empty string", Some(rsx! { {empty_text} })),
    ];
    for (name, children) in cases {
        for state in [RadioIndicatorState::Checked, RadioIndicatorState::Unchecked] {
            let html = render_element(rsx! {
                RadioIndicator { state, children: children.clone() }
            });
            assert_eq!(
                html.matches("aria-hidden=\"true\"").count(),
                1,
                "{name}: {html}"
            );
            assert_eq!(
                html.matches("astryx-radio-indicator-dot").count(),
                usize::from(state == RadioIndicatorState::Checked),
                "{name}: {html}"
            );
        }
    }
}

#[test]
fn shallow_accepted_children_replace_the_mark_in_both_states() {
    let empty_fragment = rsx! {};
    let absent_text: Option<&str> = None;
    let zero = 0;
    let cases = [
        ("empty component", rsx! { EmptyChild {} }),
        ("retained empty fragment", rsx! { {empty_fragment} }),
        ("empty element", rsx! { span { "data-child": "empty" } }),
        (
            "element with null descendant",
            rsx! { span { {absent_text} } },
        ),
        ("numeric zero", rsx! { "{zero}" }),
        ("whitespace", rsx! { " " }),
        ("text", rsx! { "Pending" }),
    ];
    for (name, children) in cases {
        for state in [RadioIndicatorState::Checked, RadioIndicatorState::Unchecked] {
            let html = render_element(rsx! {
                RadioIndicator { state, children: children.clone() }
            });
            assert_eq!(
                html.matches("aria-hidden=\"true\"").count(),
                1,
                "{name}: {html}"
            );
            assert!(
                !html.contains("astryx-radio-indicator-dot"),
                "{name}: {html}"
            );
            match name {
                "empty element" => assert!(html.contains("data-child=\"empty\""), "{html}"),
                "element with null descendant" => {
                    assert_eq!(html.matches("<span").count(), 2, "{html}")
                }
                "numeric zero" => assert!(html.contains(">0</span>"), "{html}"),
                "whitespace" => assert!(html.contains("> </span>"), "{html}"),
                "text" => assert!(html.contains(">Pending</span>"), "{html}"),
                _ => {}
            }
        }
    }
}

#[test]
fn shallow_children_selection_precedes_legacy_replacement() {
    let html = render_element(rsx! {
        RadioIndicator {
            state: RadioIndicatorState::Checked,
            replacement: rsx! { "Legacy" },
            EmptyChild {}
        }
    });
    assert!(!html.contains("Legacy"), "{html}");
    assert!(!html.contains("astryx-radio-indicator-dot"), "{html}");

    let html = render_element(rsx! {
        RadioIndicator {
            state: RadioIndicatorState::Checked,
            replacement: rsx! { "Legacy" },
            ""
        }
    });
    assert!(html.contains(">Legacy</span>"), "{html}");
    assert!(!html.contains("astryx-radio-indicator-dot"), "{html}");
}
