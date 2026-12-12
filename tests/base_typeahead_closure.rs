use dioxus::prelude::*;

use astryx_dioxus::{BaseTypeahead, BaseTypeaheadOption};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn named_combobox_has_linked_default_listbox_and_no_selected_token() {
    let html = render(|| {
        rsx! {
            BaseTypeahead {
                label: "Framework", options: vec![],
                value: Some(BaseTypeaheadOption {
                    id: "react".into(), label: "React".into(), description: None,
                }),
                on_change: |_| {}, input_id: "framework-input",
                described_by: "framework-help", is_invalid: true,
            }
        }
    });
    let input = html
        .split_once("<input")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(attributes, _)| attributes)
        .expect("combobox input");
    for attribute in [
        "id=\"framework-input\"",
        "role=\"combobox\"",
        "aria-label=\"Framework\"",
        "aria-describedby=\"framework-help\"",
        "aria-invalid=\"true\"",
        "aria-expanded=\"false\"",
    ] {
        assert!(input.contains(attribute), "{input}");
    }
    let controls = input
        .split_once("aria-controls=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(id, _)| id)
        .expect("listbox reference");
    assert!(
        html.contains(&format!("id=\"{controls}\" role=\"listbox\"")),
        "{html}"
    );
    assert!(!html.contains("astryx-token"), "{html}");
    assert!(!html.contains("astryx-input-clear-button"), "{html}");
}

#[test]
fn default_metadata_rows_keep_one_option_per_result() {
    let html = render(|| {
        rsx! {
            BaseTypeahead {
                label: "Framework", value: None, on_change: |_| {},
                options: vec![
                    BaseTypeaheadOption {
                        id: "react".into(), label: "React".into(),
                        description: Some("UI library".into()),
                    },
                    BaseTypeaheadOption {
                        id: "next".into(), label: "Next.js".into(),
                        description: Some("Web framework".into()),
                    },
                ],
            }
        }
    });
    assert_eq!(html.matches("role=\"option\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-selected=\"false\"").count(), 2, "{html}");
    for (label, description) in [("React", "UI library"), ("Next.js", "Web framework")] {
        let row = html
            .split("role=\"option\"")
            .skip(1)
            .find(|row| row.contains(&format!(">{label}</span>")))
            .expect("result option contains its visible label");
        assert!(row.contains(&format!(">{description}</span>")), "{row}");
        assert!(row.contains("astryx-typeahead-item__description"), "{row}");
    }
    assert!(!html.contains("aria-activedescendant="), "{html}");
}

#[test]
fn null_selection_renders_an_empty_named_input() {
    let html = render(|| {
        rsx! {
            BaseTypeahead {
                label: "Framework", options: vec![], value: None, on_change: |_| {},
            }
        }
    });
    assert!(html.contains("aria-label=\"Framework\""), "{html}");
    assert!(html.contains("value=\"\""), "{html}");
    assert!(!html.contains("aria-activedescendant="), "{html}");
}
