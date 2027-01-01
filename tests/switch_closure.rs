use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{IndicatorSize, Switch, SwitchLabelPosition, SwitchLabelSpacing};

#[path = "../examples/showcase/demo_async.rs"]
mod demo_async;
#[path = "../examples/showcase/switch.rs"]
mod showcase_switch;

use showcase_switch::SwitchExamples;

fn render_switch(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|element: Element| element, element);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn size_position_and_spacing_are_independent() {
    for (size, size_name) in [(IndicatorSize::Small, "sm"), (IndicatorSize::Medium, "md")] {
        for (label_position, position_name) in [
            (SwitchLabelPosition::Start, "start"),
            (SwitchLabelPosition::End, "end"),
        ] {
            for label_spacing in [SwitchLabelSpacing::Hug, SwitchLabelSpacing::Spread] {
                let html = render_switch(rsx! {
                    Switch { label: "Alerts", value: false, size, label_position, label_spacing }
                });
                assert!(
                    html.contains(&format!("data-size=\"{size_name}\"")),
                    "{html}"
                );
                assert!(
                    html.contains(&format!("data-position=\"{position_name}\"")),
                    "{html}"
                );
                assert_eq!(
                    html.contains("data-spread=\"true\""),
                    label_spacing == SwitchLabelSpacing::Spread,
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn optional_and_required_never_render_together() {
    for is_optional in [false, true] {
        for is_required in [false, true] {
            let html = render_switch(rsx! {
                Switch { label: "Alerts", value: false, is_optional, is_required }
            });
            assert_eq!(
                html.contains("Optional"),
                is_optional && !is_required,
                "{html}"
            );
            assert_eq!(html.contains("Required"), is_required, "{html}");
            assert_eq!(
                html.contains("aria-required=\"true\""),
                is_required,
                "{html}"
            );
        }
    }
}

#[test]
fn loading_and_disabled_are_independent_of_the_controlled_value() {
    for value in [false, true] {
        for is_loading in [false, true] {
            for is_disabled in [false, true] {
                let html = render_switch(rsx! {
                    Switch { id: "alerts", label: "Alerts", html_name: "alerts",
                        value, is_loading, is_disabled }
                });
                assert_eq!(html.contains(" checked"), value, "{html}");
                assert!(
                    html.contains(&format!("data-checked=\"{value}\"")),
                    "{html}"
                );
                assert_eq!(html.contains("aria-busy=\"true\""), is_loading, "{html}");
                assert_eq!(html.contains("astryx-spinner"), is_loading, "{html}");
                assert_eq!(
                    html.contains("aria-disabled=\"true\""),
                    is_disabled,
                    "{html}"
                );
                assert_eq!(html.contains("name=\"alerts\""), !is_disabled, "{html}");
            }
        }
    }
}

#[test]
fn hidden_label_suppresses_spread_without_removing_the_accessible_label() {
    let html = render_switch(rsx! {
        Switch { id: "alerts", label: "Hidden alerts", value: false,
            is_label_hidden: true, label_spacing: SwitchLabelSpacing::Spread }
    });
    assert!(html.contains("data-label-hidden=\"true\""), "{html}");
    assert!(html.contains("for=\"alerts\""), "{html}");
    assert!(html.contains("Hidden alerts"), "{html}");
    assert!(!html.contains("data-spread"), "{html}");
}

#[test]
fn with_status_recipe_renders_all_three_pinned_states() {
    let mut dom = VirtualDom::new(SwitchExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Switch — With Status"), "{html}");

    for (label, severity, message, is_checked, is_required) in [
        (
            "Accept terms and conditions",
            "error",
            "You must accept the terms to continue",
            false,
            true,
        ),
        (
            "Share usage data",
            "warning",
            "This data may be shared with partners",
            true,
            false,
        ),
        (
            "Two-factor authentication",
            "success",
            "Your account is now more secure",
            true,
            false,
        ),
    ] {
        let fields: Vec<_> = html
            .split("class=\"astryx-switch-field\"")
            .skip(1)
            .filter(|field| field.contains(label))
            .collect();
        assert_eq!(fields.len(), 1, "one field named {label}: {html}");
        let field = fields[0];
        assert!(field.contains("role=\"switch\""), "{field}");
        assert!(field.contains(message), "{field}");
        assert!(field.contains("data-variant=\"detached\""), "{field}");
        assert!(
            field.contains(&format!("data-type=\"{severity}\"")),
            "{field}"
        );
        assert_eq!(field.contains(" checked"), is_checked, "{field}");
        assert_eq!(field.contains(" required"), is_required, "{field}");
        assert_eq!(
            field.contains("aria-invalid=\"true\""),
            severity == "error",
            "{field}"
        );
        if severity == "warning" {
            assert!(
                field.contains("Help us improve by sharing anonymous usage statistics"),
                "{field}"
            );
        }
    }
}
