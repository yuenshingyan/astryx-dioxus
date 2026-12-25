use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    CheckboxIndicatorState, CheckboxInput, CheckboxList, CheckboxListItem, FieldStatusInput,
    InputStatusType, Switch, TextInput,
};

fn element_with_id<'a>(html: &'a str, tag: &str, id: &str) -> &'a str {
    let start = format!("<{tag} ");
    let id = format!(" id=\"{id}\"");
    html.split(&start)
        .skip(1)
        .filter_map(|tail| tail.split_once('>').map(|(attributes, _)| attributes))
        .find(|attributes| format!(" {attributes}").contains(&id))
        .unwrap_or_else(|| panic!("missing {tag} with{id} in {html}"))
}

fn description_id(attributes: &str) -> &str {
    attributes
        .split_once("aria-describedby=\"")
        .and_then(|(_, tail)| tail.split('"').next())
        .expect("expected an accessible description reference")
}

#[test]
fn disabled_controls_keep_focusable_native_semantics_and_render_distinct_reasons() {
    let html = render_element(rsx! {
        form {
            CheckboxInput { id: "review", label: "Review", value: CheckboxIndicatorState::Indeterminate,
                is_disabled: true, html_name: "review", disabled_message: "Review is managed" }
            Switch { id: "alerts", label: "Alerts", value: true,
                is_disabled: true, html_name: "alerts", disabled_message: "Alerts are managed" }
            TextInput { id: "account", label: "Account", value: "Business",
                is_disabled: true, html_name: "account", disabled_message: "Account is managed" }
        }
    });
    let checkbox = element_with_id(&html, "input", "review");
    let switch = element_with_id(&html, "input", "alerts");
    let text = element_with_id(&html, "input", "account");
    assert!(checkbox.contains("aria-checked=\"mixed\""), "{html}");
    assert!(switch.contains("role=\"switch\""), "{html}");
    assert!(switch.contains("data-checked=\"true\""), "{html}");
    assert!(text.contains("readonly"), "{html}");
    assert!(text.contains("value=\"Business\""), "{html}");
    for (attributes, reason) in [
        (checkbox, "Review is managed"),
        (switch, "Alerts are managed"),
        (text, "Account is managed"),
    ] {
        assert!(attributes.contains("aria-disabled=\"true\""), "{html}");
        assert!(!attributes.contains(" disabled"), "{html}");
        assert!(!attributes.contains("name="), "{html}");
        let tip_id = description_id(attributes);
        let tip = element_with_id(&html, "div", tip_id);
        assert!(tip.contains("role=\"tooltip\""), "{html}");
        let (_, tail) = html.split_once(tip).expect("tooltip attributes");
        assert!(tail.starts_with(&format!(">{reason}</div>")), "{html}");
    }
    assert_ne!(description_id(checkbox), description_id(switch));
    assert_ne!(description_id(switch), description_id(text));
}

#[test]
fn required_group_marks_its_label_and_excludes_readonly_row_delegation() {
    let html = render_element(rsx! {
        CheckboxList { label: "Delivery", is_required: true,
            CheckboxListItem { label: "Locked option", is_read_only: true }
            CheckboxListItem { label: "Editable option" }
        }
    });
    assert!(html.contains("role=\"group\""), "{html}");
    assert_eq!(
        html.matches("data-astryx-checkbox-list-input=").count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.matches("data-astryx-checkbox-delegates=\"true\"")
            .count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches("aria-readonly=\"true\"").count(), 1, "{html}");
    assert!(html.contains("Delivery"), "{html}");
}

#[test]
fn text_status_button_and_input_share_the_rendered_description() {
    let html = render_element(rsx! {
        TextInput { id: "quota", label: "Quota", value: "10", has_status_tooltip: true,
            status: FieldStatusInput { status_type: InputStatusType::Warning,
                message: Some("Near the limit".to_owned()), message_id: None } }
    });
    let input = element_with_id(&html, "input", "quota");
    let status_id = description_id(input);
    let button = html
        .split("<button ")
        .skip(1)
        .filter_map(|tail| tail.split_once('>').map(|(attributes, _)| attributes))
        .find(|attributes| attributes.contains("astryx-text-input__status-button"))
        .expect("status button");
    assert!(button.contains("type=\"button\""), "{html}");
    assert_eq!(description_id(button), status_id);
    assert!(button.contains("aria-label=\"Warning\""), "{html}");
    let tip = element_with_id(&html, "div", status_id);
    assert!(tip.contains("role=\"tooltip\""), "{html}");
    assert!(html.contains(">Near the limit</div>"), "{html}");
}
