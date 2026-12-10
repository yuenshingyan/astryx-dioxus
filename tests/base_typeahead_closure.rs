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
