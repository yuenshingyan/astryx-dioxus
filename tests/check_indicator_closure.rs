use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CheckIndicator, CheckIndicatorState, IndicatorSize, RadioIndicator};

#[path = "../examples/showcase/check_indicator.rs"]
mod showcase;

use showcase::CheckIndicatorExamples;

#[test]
fn direct_radio_substitution_keeps_both_states_and_replacement_priority() {
    // This is the compatible visual contract, not theme registry installation.
    for state in [CheckIndicatorState::Unchecked, CheckIndicatorState::Checked] {
        for size in [IndicatorSize::Small, IndicatorSize::Medium] {
            for is_disabled in [false, true] {
                let html = render_element(rsx! {
                    RadioIndicator { state, size, is_disabled, id: "visual" }
                });
                assert!(html.starts_with("<span"), "{html}");
                assert!(html.contains("id=\"visual\""), "{html}");
                assert!(html.contains("aria-hidden=\"true\""), "{html}");
                assert_eq!(
                    html.contains("astryx-radio-indicator-dot"),
                    state == CheckIndicatorState::Checked,
                    "{html}"
                );
                assert_eq!(html.contains("data-disabled="), is_disabled, "{html}");
                let expected_size = match size {
                    IndicatorSize::Small => "data-size=\"sm\"",
                    IndicatorSize::Medium => "data-size=\"md\"",
                };
                assert!(html.contains(expected_size), "{html}");

                let check = render_element(rsx! {
                    CheckIndicator { state, size, is_disabled,
                        replacement: rsx! { span { "data-pending": "true" } },
                    }
                });
                let radio = render_element(rsx! {
                    RadioIndicator { state, size, is_disabled,
                        children: rsx! { span { "data-pending": "true" } },
                    }
                });
                for pending in [check, radio] {
                    assert_eq!(
                        pending.matches("data-pending=\"true\"").count(),
                        1,
                        "{pending}"
                    );
                    assert!(pending.contains("aria-hidden=\"true\""), "{pending}");
                    assert!(!pending.contains("<svg"), "{pending}");
                    assert!(!pending.contains("astryx-radio-indicator-dot"), "{pending}");
                    for unexpected in [" role=", " tabindex=", " aria-checked=", " aria-disabled="]
                    {
                        assert!(!pending.contains(unexpected), "{pending}");
                    }
                }
            }
        }
    }
}

#[test]
fn small_selection_source_example_renders_the_actual_showcase_host() {
    let mut dom = VirtualDom::new(|| rsx! { CheckIndicatorExamples {} });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let host_start = html.find("<button").unwrap();
    let host = html[host_start..].split_once("</button>").unwrap().0;
    let (attributes, content) = host.split_once('>').unwrap();
    for expected in [
        "id=\"check-example-host\"",
        "type=\"button\"",
        "aria-pressed=\"true\"",
        "aria-busy=\"false\"",
    ] {
        assert!(attributes.contains(expected), "missing {expected}: {host}");
    }
    assert!(content.starts_with("Select this option<span"), "{host}");
    let mark = content.split_once("<span").unwrap().1;
    let root = mark.split_once('>').unwrap().0;
    for expected in [
        "id=\"check-example-selection\"",
        "astryx-icon",
        "data-size=\"sm\"",
        "aria-hidden=\"true\"",
    ] {
        assert!(root.contains(expected), "missing {expected}: {host}");
    }
    assert!(mark.contains("<svg"), "{host}");
    assert!(!mark.contains("astryx-spinner"), "{host}");
    for unexpected in [" role=", " tabindex=", " aria-pressed=", " aria-busy="] {
        assert!(!root.contains(unexpected), "{host}");
    }
}

#[test]
fn recipe_examples_name_the_family_paths_without_claiming_theme_installation() {
    let mut dom = VirtualDom::new(|| rsx! { CheckIndicatorExamples {} });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    for expected in [
        "Restyle an indicator (the common path)",
        "href=\"#ci-restyle\"",
        "Replace an indicator with your own component",
        "href=\"#ci-star\"",
        "pending content priority over the star",
        "Use radio visuals for single selection",
        "indicators: { check: RadioIndicator }",
        "the Rust Theme does not install indicator replacements",
        "href=\"#radio-unchecked\"",
        "Hosts pass both states to the resolved visual",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
