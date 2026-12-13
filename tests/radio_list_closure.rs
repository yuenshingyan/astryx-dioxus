use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    FieldStatusInput, IndicatorSize, InputStatusType, RadioList, RadioListItem,
    RadioListOrientation,
};

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

fn group_tag(html: &str) -> &str {
    html.split('>')
        .find(|tag| tag.contains("role=\"radiogroup\""))
        .unwrap()
}

fn inputs(html: &str) -> Vec<&str> {
    html.split("<input ")
        .skip(1)
        .map(|tail| tail.split('>').next().unwrap())
        .collect()
}

#[test]
fn explicit_and_generated_names_group_every_radio_without_cross_group_collisions() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RadioList { label: "Named", html_name: "delivery-method", value: "express", on_change: |_| {},
                RadioListItem { label: "Standard", value: "standard" }
                RadioListItem { label: "Express", value: "express" }
            }
            RadioList { label: "Generated first", value: "express", on_change: |_| {},
                RadioListItem { label: "Standard", value: "standard" }
                RadioListItem { label: "Express", value: "express" }
            }
            RadioList { label: "Generated second", value: "standard", on_change: |_| {},
                RadioListItem { label: "Standard", value: "standard" }
                RadioListItem { label: "Express", value: "express" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let radios = inputs(&html);
    assert_eq!(radios.len(), 6);
    let names: Vec<_> = radios
        .iter()
        .map(|radio| attribute(radio, "name").unwrap())
        .collect();
    assert_eq!(&names[..2], &["delivery-method", "delivery-method"]);
    for pair in names.as_chunks::<2>().0 {
        assert!(!pair[0].trim().is_empty());
        assert_eq!(pair[0], pair[1]);
    }
    assert_ne!(names[0], names[2]);
    assert_ne!(names[0], names[4]);
    assert_ne!(names[2], names[4]);
    for (index, radio) in radios.iter().enumerate() {
        assert_eq!(attribute(radio, "type"), Some("radio"));
        assert_eq!(radio.contains(" checked"), [1, 3, 4].contains(&index));
        assert_eq!(attribute(radio, "tabindex"), None);
    }
}

#[test]
fn omitted_flags_are_false_and_default_layout_is_vertical_medium() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RadioList { label: "Delivery", value: "express", on_change: |_| {},
                RadioListItem { label: "Standard", value: "standard" }
                RadioListItem { label: "Express", value: "express" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let group = group_tag(&html);
    assert_eq!(attribute(group, "data-orientation"), Some("vertical"));
    assert_eq!(attribute(group, "data-size"), Some("md"));
    assert_eq!(attribute(group, "aria-required"), None);
    assert_eq!(attribute(group, "aria-disabled"), None);
    for absent in ["data-label-hidden=", ">Optional</span>", ">Required</span>"] {
        assert!(!html.contains(absent), "{html}");
    }
    let radios = inputs(&html);
    assert_eq!(radios.len(), 2);
    for radio in &radios {
        assert_eq!(attribute(radio, "type"), Some("radio"));
        assert!(!radio.contains(" disabled"), "{radio}");
        assert!(!radio.contains(" required"), "{radio}");
    }
    assert!(!radios[0].contains(" checked"));
    assert!(radios[1].contains(" checked"));
    let label_id = attribute(group, "aria-labelledby").unwrap();
    assert!(html.contains(&format!("id=\"{label_id}\">Delivery</span>")));
}

#[test]
fn both_orientations_and_sizes_propagate_to_every_control() {
    for orientation in [
        RadioListOrientation::Vertical,
        RadioListOrientation::Horizontal,
    ] {
        for size in [IndicatorSize::Small, IndicatorSize::Medium] {
            let mut dom = VirtualDom::new_with_props(
                |(orientation, size)| {
                    rsx! {
                        RadioList { label: "Delivery", value: "express", on_change: |_| {}, orientation, size,
                            RadioListItem { label: "Standard", value: "standard" }
                            RadioListItem { label: "Express", value: "express" }
                        }
                    }
                },
                (orientation, size),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let orientation_name = match orientation {
                RadioListOrientation::Vertical => "vertical",
                RadioListOrientation::Horizontal => "horizontal",
            };
            let size_name = match size {
                IndicatorSize::Small => "sm",
                IndicatorSize::Medium => "md",
            };
            assert_eq!(
                attribute(group_tag(&html), "data-orientation"),
                Some(orientation_name)
            );
            assert_eq!(attribute(group_tag(&html), "data-size"), Some(size_name));
            let rows: Vec<_> = html
                .split("class=\"astryx-item astryx-radio-list-item ")
                .skip(1)
                .collect();
            assert_eq!(rows.len(), 2);
            for row in rows {
                assert_eq!(
                    attribute(row.split('>').next().unwrap(), "data-size"),
                    Some(size_name)
                );
            }
        }
    }
}

#[test]
fn hidden_disabled_required_and_optional_flags_resolve_consistently() {
    for is_label_hidden in [false, true] {
        for is_disabled in [false, true] {
            for (is_required, is_optional) in
                [(false, false), (true, false), (false, true), (true, true)]
            {
                let mut dom = VirtualDom::new_with_props(
                    |(is_label_hidden, is_disabled, is_required, is_optional)| {
                        rsx! {
                            RadioList { label: "Delivery", value: "express", on_change: |_| {},
                                is_label_hidden, is_disabled, is_required, is_optional,
                                RadioListItem { label: "Standard", value: "standard" }
                                RadioListItem { label: "Express", value: "express" }
                            }
                        }
                    },
                    (is_label_hidden, is_disabled, is_required, is_optional),
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                let group = group_tag(&html);
                let is_effectively_required = is_required && !is_optional;
                assert_eq!(html.contains("data-label-hidden=\"true\""), is_label_hidden);
                assert_eq!(
                    attribute(group, "aria-disabled"),
                    is_disabled.then_some("true")
                );
                assert_eq!(
                    attribute(group, "aria-required"),
                    is_effectively_required.then_some("true")
                );
                assert_eq!(html.contains(">Optional</span>"), is_optional);
                assert_eq!(html.contains(">Required</span>"), is_effectively_required);
                let label_id = attribute(group, "aria-labelledby").unwrap();
                assert!(html.contains(&format!("id=\"{label_id}\"")), "{html}");
                for radio in inputs(&html) {
                    assert_eq!(radio.contains(" disabled"), is_disabled, "{radio}");
                    assert_eq!(
                        radio.contains(" required"),
                        is_effectively_required,
                        "{radio}"
                    );
                }
            }
        }
    }
}

#[test]
fn all_status_types_with_and_without_messages_keep_help_and_width_on_field() {
    for status_type in [
        InputStatusType::Warning,
        InputStatusType::Error,
        InputStatusType::Success,
    ] {
        for has_message in [false, true] {
            let mut dom = VirtualDom::new_with_props(
                |(status_type, has_message): (InputStatusType, bool)| {
                    rsx! {
                        RadioList { label: "Delivery", value: "express", on_change: |_| {},
                            description: "Choose one method", label_tooltip: "Compare methods", width: Some("320px".into()),
                            status: FieldStatusInput { status_type, message: has_message.then(|| "Delivery feedback".into()), message_id: None },
                            RadioListItem { label: "Express", value: "express" }
                        }
                    }
                },
                (status_type, has_message),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let group = group_tag(&html);
            assert_eq!(
                attribute(group, "aria-invalid"),
                (status_type == InputStatusType::Error).then_some("true")
            );
            let descriptions: Vec<_> = attribute(group, "aria-describedby")
                .unwrap()
                .split_whitespace()
                .collect();
            assert_eq!(descriptions.len(), if has_message { 2 } else { 1 });
            assert!(html.contains(&format!("id=\"{}\"", descriptions[0])));
            assert!(html.contains("Choose one method"));
            assert!(html.contains("aria-label=\"About Delivery\""));
            assert!(html.contains("Compare methods"));
            assert_eq!(html.contains("Delivery feedback"), has_message);
            if has_message {
                assert!(html.contains(&format!("id=\"{}\"", descriptions[1])));
                let type_name = match status_type {
                    InputStatusType::Warning => "warning",
                    InputStatusType::Error => "error",
                    InputStatusType::Success => "success",
                };
                assert!(html.contains(&format!("data-type=\"{type_name}\"")));
                assert!(
                    html.find("role=\"radiogroup\"").unwrap()
                        < html.find("Delivery feedback").unwrap()
                );
            }
            let field = html
                .split('>')
                .find(|tag| tag.contains("class=\"astryx-field "))
                .unwrap();
            assert!(attribute(field, "style").unwrap().contains("width:320px"));
            assert!(!group.contains("width:320px"));
            assert!(!inputs(&html)[0].contains("width:320px"));
        }
    }
}
