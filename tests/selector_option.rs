use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    InputGroup, ItemLayout, SelectorOption, SelectorOptionData, SelectorWithOptions,
};

#[test]
fn delegates_to_one_passive_item_root_with_caller_content() {
    let html = render_element(rsx! {
        SelectorOption { label: rsx! { strong { "Editor" } }, description: Some(rsx! { em { "Can publish" } }.into()),
            icon: rsx! { span { "Icon" } }, end_content: rsx! { span { "Default" } },
            layout: ItemLayout::Inline, class: "caller", style: "padding:1px",
        }
    });
    assert!(
        html.starts_with("<div class=\"astryx-item astryx-selector-option caller\""),
        "{html}"
    );
    assert!(
        html.contains("data-layout=\"inline\"") && html.contains("style=\"padding:1px\""),
        "{html}"
    );
    let slots = [
        "Icon",
        "<strong>Editor</strong>",
        "<em>Can publish</em>",
        "Default",
    ]
    .map(|text| html.find(text).unwrap());
    assert!(slots.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
    assert!(
        !html.contains("tabindex") && !html.contains("role="),
        "{html}"
    );
}

#[test]
fn semantic_icons_use_small_decorative_secondary_presentation() {
    let html = render_element(rsx! {
        SelectorOption { label: "Private", icon_name: "eyeSlash", description: Some("Members only".into()) }
    });
    assert!(html.contains("data-layout=\"stacked\""), "{html}");
    for expected in [
        "data-size=\"sm\" aria-hidden=\"true\"",
        "color:var(--color-icon-secondary)",
        "<svg",
    ] {
        assert!(html.contains(expected), "Missing {expected}: {html}");
    }

    let html = render_element(rsx! {
        SelectorOption { label: "Private", icon_name: "eyeSlash", icon: rsx! { span { "Custom artwork" } } }
    });
    assert!(html.contains("<span>Custom artwork</span>"), "{html}");
    assert!(!html.contains("<svg"), "{html}");
}

#[test]
fn label_only_defaults_to_stacked_without_optional_slots_or_interaction() {
    let html = render_element(rsx! { SelectorOption { label: "Editor" } });
    assert!(html.contains("data-layout=\"stacked\""), "{html}");
    assert!(html.contains("Editor"), "{html}");
    for absent in [
        "astryx-item__start",
        "astryx-item__description",
        "astryx-item__end",
        "role=",
        "tabindex",
        "aria-selected",
        "aria-disabled",
    ] {
        assert!(!html.contains(absent), "Unexpected {absent}: {html}");
    }
}

#[test]
fn standalone_trigger_and_popup_preserve_explicit_inline_layout() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SelectorWithOptions {
                label: "Role",
                options: vec![SelectorOptionData::new("editor", "Editor").into()],
                value: Some("editor".into()),
                on_change: |_| (),
                render_option: |option: SelectorOptionData| rsx! {
                    SelectorOption { label: option.label, description: Some("Can publish".into()),
                        layout: ItemLayout::Inline }
                },
                render_value: |option: SelectorOptionData| rsx! {
                    SelectorOption { label: option.label, description: Some("Can publish".into()),
                        layout: ItemLayout::Inline }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let (trigger, popup) = html.split_once("</button>").unwrap();
    assert!(trigger.contains("data-layout=\"inline\""), "{trigger}");
    assert!(popup.contains("data-layout=\"inline\""), "{popup}");
    assert!(!html.contains("data-layout=\"stacked\""), "{html}");
}

fn stacked_option(option: SelectorOptionData) -> Element {
    rsx! {
        SelectorOption { label: option.label, description: Some("Members only".into()), layout: ItemLayout::Stacked }
    }
}

#[test]
fn grouped_trigger_overrides_layout_without_changing_popup_rows() {
    let mut dom = VirtualDom::new(|| {
        let options = vec![
            SelectorOptionData::new("editor", "Editor").into(),
            SelectorOptionData {
                is_disabled: true,
                ..SelectorOptionData::new("admin", "Admin")
            }
            .into(),
        ];
        rsx! {
            InputGroup { label: "Role",
                SelectorWithOptions { label: "Role", options, value: Some("editor".into()), on_change: |_| (),
                    render_option: stacked_option, render_value: stacked_option,
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let (trigger, popup) = html.split_once("</button>").unwrap();
    assert!(trigger.contains("data-layout=\"inline\""), "{trigger}");
    assert!(!popup.contains("data-layout=\"inline\""), "{popup}");

    let rows: Vec<_> = popup.split("role=\"option\"").skip(1).collect();
    assert_eq!(rows.len(), 2, "{popup}");
    for (index, row) in rows.iter().enumerate() {
        let (owner, content) = row.split_once("astryx-selector-option").unwrap();
        assert!(content.contains("data-layout=\"stacked\""), "{content}");
        assert!(
            !content.contains("aria-selected") && !content.contains("aria-disabled"),
            "{content}"
        );
        assert!(
            owner.contains(&format!("aria-selected=\"{}\"", index == 0)),
            "{owner}"
        );
        assert_eq!(
            owner.contains("aria-disabled=\"true\""),
            index == 1,
            "{owner}"
        );
    }
}
