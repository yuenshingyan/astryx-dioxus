use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Dialog, DialogHeader, DialogProps, use_imperative_dialog};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    render(&dom)
}

fn heading_ids(html: &str) -> Vec<&str> {
    html.split("<h2 ")
        .skip(1)
        .filter_map(|heading| heading.split('>').next())
        .filter_map(|attributes| attributes.split_once(" id=\""))
        .filter_map(|(_, value)| value.split('"').next())
        .collect()
}

#[test]
fn omitted_label_leaves_server_name_unclaimed_until_its_title_is_attached() {
    let html = render_app(|| {
        rsx! {
            Dialog { is_open: true, on_open_change: |_| {},
                DialogHeader { title: rsx! { "Workspace details" } }
            }
        }
    });
    let surface = html.split('>').next().unwrap();
    assert!(!surface.contains("aria-label="), "{html}");
    assert!(!surface.contains("aria-labelledby="), "{html}");
    let ids = heading_ids(&html);
    assert_eq!(ids.len(), 1, "{html}");
    assert!(!ids[0].is_empty(), "{html}");
}

#[test]
fn generated_title_ids_are_unique_and_inline_parent_suppresses_title_autofocus() {
    let html = render_app(|| {
        rsx! {
            Dialog { is_open: false, on_open_change: |_| {},
                DialogHeader { title: rsx! { "First title" } }
                DialogHeader { title: rsx! { "Second title" } }
            }
            Dialog { is_open: true, is_inline: true, on_open_change: |_| {},
                DialogHeader { title: rsx! { "Inline title" } }
            }
        }
    });
    let ids = heading_ids(&html);
    assert_eq!(ids.len(), 3, "{html}");
    assert!(ids.iter().all(|id| !id.is_empty()), "{html}");
    assert_ne!(ids[0], ids[1], "{html}");
    assert_ne!(ids[0], ids[2], "{html}");
    assert_ne!(ids[1], ids[2], "{html}");
    let inline = html.split("</dialog>").nth(1).unwrap();
    assert!(!inline.contains("data-autofocus"), "{html}");
}

#[test]
fn automatic_ids_do_not_collide_between_simultaneously_live_roots() {
    fn app() -> Element {
        rsx! {
            Dialog { is_open: false, on_open_change: |_| {},
                DialogHeader { title: rsx! { "Root title" } }
            }
        }
    }
    let mut first = VirtualDom::new(app);
    let mut second = VirtualDom::new(app);
    first.rebuild_in_place();
    second.rebuild_in_place();
    let first_html = render(&first);
    let second_html = render(&second);
    assert_ne!(heading_ids(&first_html)[0], heading_ids(&second_html)[0]);
}

#[test]
fn literal_and_empty_explicit_labels_disable_the_server_default() {
    for label in ["Dialog", ""] {
        let mut dom = VirtualDom::new_with_props(
            |label: String| {
                rsx! {
                    Dialog { is_open: false, on_open_change: |_| {}, label,
                        DialogHeader { title: rsx! { "Not the explicit name" } }
                    }
                }
            },
            label.to_owned(),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let surface = html.split('>').next().unwrap();
        assert!(
            surface.contains(&format!("aria-label=\"{label}\"")),
            "{html}"
        );
        assert!(!surface.contains("aria-labelledby="), "{html}");
        assert!(
            surface.contains("data-dialog-name-mode=\"label\""),
            "{html}"
        );
    }
}

#[test]
fn explicit_references_and_custom_header_ids_are_preserved() {
    let html = render_app(|| {
        rsx! {
            Dialog { is_open: false, on_open_change: |_| {},
                label: "Explicit label", labelled_by: "custom-title",
                DialogHeader { title: rsx! { "Reference title" }, title_id: "custom-title" }
            }
        }
    });
    let surface = html.split('>').next().unwrap();
    assert!(surface.contains("aria-label=\"Explicit label\""), "{html}");
    assert!(
        surface.contains("aria-labelledby=\"custom-title\""),
        "{html}"
    );
    assert!(
        surface.contains("data-dialog-name-mode=\"reference\""),
        "{html}"
    );
    assert_eq!(heading_ids(&html), ["custom-title"]);
}

#[test]
fn standalone_header_keeps_optional_id_and_explicit_inline_behavior() {
    let html = render_app(|| {
        rsx! { DialogHeader { title: rsx! { "Standalone" }, is_inline: true } }
    });
    assert!(heading_ids(&html).is_empty(), "{html}");
    assert!(!html.contains("data-dialog-title-owner"), "{html}");
    assert!(!html.contains("data-autofocus"), "{html}");
}

#[test]
fn hook_omission_is_not_converted_to_an_explicit_empty_label() {
    let html = render_app(|| {
        let dialog = use_imperative_dialog();
        rsx! { {dialog.element} }
    });
    let surface = html.split('>').next().unwrap();
    assert!(!surface.contains("aria-label="), "{html}");
    assert!(!surface.contains("aria-labelledby="), "{html}");
    assert!(
        surface.contains("data-dialog-name-mode=\"automatic\""),
        "{html}"
    );
}

#[test]
fn forwarded_attributes_cannot_spoof_the_internal_name_mode() {
    let html = render_app(|| {
        rsx! {
            Dialog {
                is_open: false,
                on_open_change: |_| {},
                attributes: vec![Attribute::new("data-dialog-name-mode", "reference", None, false)],
                DialogHeader { title: rsx! { "Default title" } }
            }
        }
    });
    let surface = html.split('>').next().unwrap();
    assert!(
        surface.contains("data-dialog-name-mode=\"automatic\""),
        "{html}"
    );
    assert!(
        !surface.contains("data-dialog-name-mode=\"reference\""),
        "{html}"
    );
}

#[test]
fn direct_props_use_the_approved_optional_label_type() {
    let html = render_app(|| {
        let mut props = DialogProps {
            is_open: false,
            on_open_change: EventHandler::new(|_: bool| {}),
            children: rsx! { "Direct props" },
            purpose: Default::default(),
            variant: Default::default(),
            is_inline: false,
            label: None,
            labelled_by: None,
            width: None,
            max_height: None,
            padding: None,
            position: None,
            class: String::new(),
            attributes: Vec::new(),
        };
        assert_eq!(props.label, None);
        props.label = Some("Direct explicit label".to_owned());
        Dialog(props)
    });
    assert!(
        html.contains("aria-label=\"Direct explicit label\""),
        "{html}"
    );
}
