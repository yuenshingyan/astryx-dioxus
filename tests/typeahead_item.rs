use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{BaseTypeahead, BaseTypeaheadOption, TypeaheadItem, TypeaheadItemContent};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn default_layout_forwards_attributes_without_option_semantics() {
    let html = render_element(rsx! {
        TypeaheadItem { item: TypeaheadItemContent { label: "Alice".into(), element: None },
            description: "Engineer", is_disabled: true, id: "alice", class: "custom", "group": "People",
            icon: rsx! { span { "Artwork" } },
        }
    });
    assert!(html.contains("astryx-typeahead-item custom"));
    assert!(html.contains("id=\"alice\"") && html.contains("data-disabled=\"true\""));
    assert!(!html.contains("group=") && !html.contains("People"));
    assert!(html.contains("<span>Artwork</span><div class=\"astryx-typeahead-item__content\">"));
    assert!(html.contains(">Engineer</span>"));
    assert!(
        !html.contains("role=") && !html.contains("aria-disabled=") && !html.contains("tabindex=")
    );
}

#[test]
fn group_and_explicit_enabled_leave_label_only_content_unchanged() {
    let item = TypeaheadItemContent {
        label: "Alice".into(),
        element: None,
    };
    let default_html = render_element(rsx! { TypeaheadItem { item: item.clone() } });
    let explicit_html = render_element(rsx! {
        TypeaheadItem { item, is_disabled: false, "group": "People" }
    });
    assert_eq!(explicit_html, default_html);
    assert!(default_html.contains("class=\"astryx-typeahead-item__label\">Alice</span>"));
    assert!(!default_html.contains("data-disabled="));
    assert!(!default_html.contains("astryx-typeahead-item__description"));
}

#[test]
fn base_typeahead_defaults_to_enabled_label_only_content() {
    let html = render(|| {
        rsx! {
            BaseTypeahead { label: "Assignee", value: None, on_change: |_| {},
                options: vec![BaseTypeaheadOption { id: "alice".into(), label: "Alice".into(), description: None }],
            }
        }
    });
    assert!(html.contains("role=\"option\""));
    assert!(html.contains("class=\"astryx-typeahead-item\""));
    assert!(html.contains("class=\"astryx-typeahead-item__label\">Alice</span>"));
    assert!(
        !html.contains("data-disabled=") && !html.contains("astryx-typeahead-item__description")
    );
}

#[test]
fn replacement_owns_the_complete_rendered_root() {
    let html = render_element(rsx! {
        TypeaheadItem { id: "default-root", item: TypeaheadItemContent {
            label: "Default".into(), element: Some(rsx! { strong { "Custom result" } }),
        } }
    });
    assert_eq!(html, "<strong>Custom result</strong>");
}
