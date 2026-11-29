use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    FieldStatusInput, IndicatorSize, InputStatusType, Switch, SwitchLabelPosition,
    SwitchLabelSpacing,
};

fn render_switch(mut dom: VirtualDom) -> String {
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn disabled_switch_keeps_native_checked_state_without_a_form_name() {
    let html = render_switch(VirtualDom::new(|| {
        rsx! {
            Switch { id: "alerts", label: "Alerts", description: "Send updates.", value: true, html_name: "alerts", is_disabled: true }
        }
    }));
    for fragment in [
        "role=\"switch\"",
        "for=\"alerts\"",
        "aria-disabled=\"true\"",
        "aria-describedby=\"alerts-desc\"",
        " checked",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
    assert!(!html.contains("name=\"alerts\""), "{html}");
}

#[test]
fn defaults_and_hidden_label_keep_the_native_input_contract() {
    let defaults = render_switch(VirtualDom::new(
        || rsx! { Switch { label: "Alerts", value: false, html_name: "alerts" } },
    ));
    for fragment in [
        "data-size=\"md\"",
        "data-position=\"end\"",
        "name=\"alerts\"",
    ] {
        assert!(defaults.contains(fragment), "{defaults}");
    }
    for fragment in [
        "data-spread",
        "data-label-hidden",
        "aria-busy",
        "aria-disabled",
        "aria-required",
        "Optional",
        "Required",
    ] {
        assert!(!defaults.contains(fragment), "{defaults}");
    }

    let hidden = render_switch(VirtualDom::new(|| {
        rsx! {
            Switch { id: "alerts", label: "Alerts", value: true, size: IndicatorSize::Small,
                label_position: SwitchLabelPosition::Start, label_spacing: SwitchLabelSpacing::Spread,
                width: Some("16rem".into()), is_required: true, is_optional: true, is_label_hidden: true,
                description: "Send updates.", label_icon: rsx! { span { "Bell" } }, label_tooltip: "Choose how to be alerted.",
            }
        }
    }));
    for fragment in [
        "data-size=\"sm\"",
        "data-position=\"start\"",
        "width:16rem",
        "data-label-hidden=\"true\"",
        "for=\"alerts\"",
        "aria-describedby=\"alerts-desc\"",
        "aria-required=\"true\"",
        "Required",
        "Bell",
        "About Alerts",
    ] {
        assert!(hidden.contains(fragment), "{hidden}");
    }
    assert!(!hidden.contains("Optional"), "{hidden}");
}

fn status_case((status_type, message): (InputStatusType, Option<String>)) -> Element {
    rsx! {
        Switch { id: "alerts", value: false, label: "Alerts", description: "Send updates.",
            status: FieldStatusInput { status_type, message, message_id: None } }
    }
}

#[test]
fn status_sets_error_semantics_independent_of_the_detached_message() {
    for (severity, name) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        for message in [None, Some("Status detail".to_owned())] {
            let has_message = message.is_some();
            let html = render_switch(VirtualDom::new_with_props(status_case, (severity, message)));
            let description = if has_message {
                "alerts-desc alerts-status"
            } else {
                "alerts-desc"
            };
            assert!(
                html.contains(&format!("aria-describedby=\"{description}\"")),
                "{html}"
            );
            assert_eq!(
                html.contains("aria-invalid=\"true\""),
                severity == InputStatusType::Error,
                "{html}"
            );
            assert_eq!(html.contains("id=\"alerts-status\""), has_message, "{html}");
            assert_eq!(
                html.contains("data-variant=\"detached\""),
                has_message,
                "{html}"
            );
            assert_eq!(
                html.contains(&format!("data-type=\"{name}\"")),
                has_message,
                "{html}"
            );
        }
    }
}
