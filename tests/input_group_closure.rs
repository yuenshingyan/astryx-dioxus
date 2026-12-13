use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, FieldStatusInput, InputGroup, InputGroupText, InputStatusType,
    SizeProvider, TextInput,
};

#[path = "../examples/showcase/input_group.rs"]
mod input_group_examples;

use input_group_examples::InputGroupExamples;

#[test]
fn named_catalog_examples_keep_currency_and_url_addons_static() {
    let mut dom = VirtualDom::new(|| rsx! { InputGroupExamples {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("InputGroup — Basic"), "{html}");
    for (id, prefix, placeholder, name, suffix) in [
        (
            "input-group-basic",
            "$",
            "0.00",
            "Price Amount in US dollars",
            Some("USD"),
        ),
        (
            "input-group-showcase-price",
            "$",
            "0.00",
            "Price Amount in US dollars",
            None,
        ),
        (
            "input-group-showcase-url",
            "https://",
            "example",
            "Website URL",
            Some(".com"),
        ),
    ] {
        let row = opening_tag(&html, &format!("id=\"{id}\""));
        assert_eq!(attribute(row, "role"), "group", "{html}");
        assert_eq!(attribute(row, "data-size"), "md", "{html}");
        let label_id = attribute(row, "aria-labelledby");
        assert!(html.contains(&format!("id=\"{label_id}\"")), "{html}");
        let (_, contents) = html
            .split_once(&format!("id=\"{id}\""))
            .expect("catalog row");
        let (before_input, after_input) = contents.split_once("<input").expect("catalog input");
        assert!(
            before_input.contains(&format!("<span dir=\"ltr\">{prefix}</span>")),
            "{html}"
        );
        let (input, after_input) = after_input.split_once('>').expect("input tag end");
        assert_eq!(attribute(input, "placeholder"), placeholder, "{html}");
        assert_eq!(attribute(input, "aria-label"), name, "{html}");
        assert!(
            !input.contains("disabled=") && !input.contains("readonly="),
            "{html}"
        );
        if let Some(suffix) = suffix {
            assert!(after_input.starts_with("<div"), "{html}");
            let (cell, _) = after_input.split_once("</div>").expect("suffix cell");
            assert!(cell.contains("data-astryx-input-group-item=\"\""), "{html}");
            assert!(
                cell.contains(&format!("<span dir=\"ltr\">{suffix}</span>")),
                "{html}"
            );
            assert!(
                !cell.contains("tabindex=") && !cell.contains("role="),
                "{html}"
            );
        } else {
            assert!(after_input.starts_with("</div>"), "prefix-only row: {html}");
        }
    }
}

fn opening_tag<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(marker))
        .unwrap_or_else(|| panic!("missing {marker}: {html}"))
}

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    tag.split_once(&format!("{name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(value, _)| value)
        .unwrap_or_else(|| panic!("missing {name}: {tag}"))
}

#[test]
fn static_text_and_icon_addons_surround_control_with_separate_button_action() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            InputGroup { id: "addon-row", label: "Weight",
                InputGroupText { id: "addon-prefix", "$" }
                input { id: "addon-control", "aria-label": "Amount" }
                InputGroupText { id: "addon-suffix",
                    svg { "aria-hidden": "true", view_box: "0 0 16 16",
                        path { d: "M2 8h12" }
                    }
                    "USD"
                }
                Button { id: "addon-action", label: "Convert", onclick: move |_| {} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let ids = [
        "addon-prefix",
        "addon-control",
        "addon-suffix",
        "addon-action",
    ];
    let positions: Vec<_> = ids
        .iter()
        .map(|id| {
            html.find(&format!("id=\"{id}\""))
                .expect("addon or control")
        })
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
    for id in ["addon-prefix", "addon-suffix"] {
        let tag = opening_tag(&html, &format!("id=\"{id}\""));
        assert!(tag.starts_with("div "), "{html}");
        assert!(tag.contains("data-astryx-input-group-item=\"\""), "{html}");
        assert!(
            !tag.contains("role=") && !tag.contains("tabindex="),
            "{html}"
        );
    }
    assert!(html.contains("<span dir=\"ltr\">$</span>"), "{html}");
    assert!(
        opening_tag(&html, "viewBox=").contains("aria-hidden=\"true\""),
        "{html}"
    );
    let button = opening_tag(&html, "id=\"addon-action\"");
    assert!(button.starts_with("button "), "{html}");
    assert_eq!(attribute(button, "type"), "button", "{html}");
    assert!(html.contains("Convert"), "{html}");
}

#[test]
fn size_precedence_reaches_inputs_and_preserves_child_override() {
    for (size, expected) in [
        (None, "lg"),
        (Some(ElementSize::Small), "sm"),
        (Some(ElementSize::Medium), "md"),
        (Some(ElementSize::Large), "lg"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |size: Option<ElementSize>| {
                rsx! {
                    SizeProvider { size: ElementSize::Large,
                        InputGroup { id: "closure-size", label: "Amount", size,
                            TextInput { id: "inherited-input", label: "Inherited", value: "" }
                            TextInput { id: "explicit-input", label: "Explicit", value: "", size: ElementSize::Small }
                        }
                    }
                }
            },
            size,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(
            attribute(opening_tag(&html, "id=\"closure-size\""), "data-size"),
            expected,
            "{html}"
        );
        // TextInput reflects size on its shell, not the native input.
        let shells: Vec<_> = html
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .filter(|tag| tag.contains("class=\"astryx-text-input\""))
            .collect();
        assert_eq!(shells.len(), 2, "{html}");
        assert_eq!(attribute(shells[0], "data-size"), expected, "{html}");
        assert_eq!(attribute(shells[1], "data-size"), "sm", "{html}");
    }
}

#[test]
fn flags_are_independent_and_hidden_label_still_names_children_group() {
    for flags in [
        (false, false, false, false),
        (true, false, false, false),
        (false, true, false, false),
        (false, false, true, false),
        (false, false, false, true),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(is_label_hidden, is_disabled, is_optional, is_required): (bool, bool, bool, bool)| {
                rsx! {
                    InputGroup { id: "closure-flags", label: "Account", is_label_hidden, is_disabled, is_optional, is_required,
                        Button { id: "closure-child", label: "Lookup" }
                    }
                }
            },
            flags,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let row = opening_tag(&html, "id=\"closure-flags\"");
        let label_id = attribute(row, "aria-labelledby");
        assert!(html.contains(&format!("id=\"{label_id}\"")), "{html}");
        let label_start = html.find(&format!("id=\"{label_id}\"")).expect("label");
        let label_content = html[label_start..]
            .split_once("</span>")
            .expect("label end")
            .0;
        assert!(label_content.contains("Account"), "{html}");
        assert_eq!(
            html.contains("data-label-hidden=\"true\""),
            flags.0,
            "{html}"
        );
        assert_eq!(row.contains("aria-disabled=\"true\""), flags.1, "{html}");
        assert_eq!(
            opening_tag(&html, "id=\"closure-child\"").contains("aria-disabled=\"true\""),
            flags.1,
            "{html}"
        );
        assert_eq!(html.contains("Optional</span>"), flags.2, "{html}");
        assert_eq!(html.contains("Required</span>"), flags.3, "{html}");
    }
}

#[test]
fn every_status_message_follows_row_and_resolves_after_helper_description() {
    for (status_type, name) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |status_type: InputStatusType| {
                rsx! {
                    InputGroup { id: "closure-status", label: "Account", description: "Use your work account",
                        label_tooltip: "Ask your administrator",
                        status: FieldStatusInput { status_type, message: Some("Validation detail".into()), message_id: None },
                        Button { label: "Lookup" }
                    }
                }
            },
            status_type,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let row = opening_tag(&html, "id=\"closure-status\"");
        assert_eq!(attribute(row, "data-status"), name, "{html}");
        let ids: Vec<_> = attribute(row, "aria-describedby")
            .split_ascii_whitespace()
            .collect();
        assert_eq!(ids.len(), 2, "{html}");
        let helper_pos = html.find(&format!("id=\"{}\"", ids[0])).expect("helper");
        let row_pos = html.find("id=\"closure-status\"").expect("row");
        let message_pos = html.find(&format!("id=\"{}\"", ids[1])).expect("message");
        assert!(helper_pos < row_pos && row_pos < message_pos, "{html}");
        let message = opening_tag(&html, &format!("id=\"{}\"", ids[1]));
        assert!(message.contains("data-variant=\"detached\""), "{html}");
        assert!(html.contains("Use your work account"), "{html}");
        assert!(html.contains("Validation detail"), "{html}");
        assert!(html.contains("aria-label=\"About Account\""), "{html}");
        assert!(html.contains("Ask your administrator"), "{html}");
    }
}
