use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ChatLayoutScrollButton;

#[test]
fn hidden_control_is_inert_and_keeps_its_accessible_label_markup() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatLayoutScrollButton { id: "position", is_visible: false, scroll_label: "Jump to latest", onclick: |_| {} }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "id=\"position\"",
        " inert",
        "aria-label=\"Jump to latest\"",
        "type=\"button\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("data-visible"), "{html}");
}

#[test]
fn visible_label_expands_the_action_without_inert() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatLayoutScrollButton { is_visible: true, label: "New messages", onclick: |_| {} }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("data-expanded=\"true\"") && html.contains("New messages"),
        "{html}"
    );
    assert!(html.contains("data-visible=\"true\""), "{html}");
    assert!(!html.contains(" inert"), "{html}");
}

#[test]
fn visible_icon_only_action_uses_the_application_accessible_prompt() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatLayoutScrollButton {
                is_visible: true, scroll_label: "Return to the latest reply", onclick: |_| {}
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-visible=\"true\""), "{html}");
    assert!(
        html.contains("aria-label=\"Return to the latest reply\""),
        "{html}"
    );
    assert!(!html.contains("data-expanded"), "{html}");
    assert!(!html.contains(" inert"), "{html}");
}

#[test]
fn application_labels_are_open_ended_content_not_variants() {
    for label in [
        "3 unread replies",
        "Continue this conversation",
        "最新の返信へ",
    ] {
        let mut dom = VirtualDom::new_with_props(
            labelled_action,
            LabelledActionProps {
                label: label.to_owned(),
            },
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains("data-expanded=\"true\""), "{html}");
        assert!(html.contains("data-visible=\"true\""), "{html}");
        assert!(
            html.contains(label),
            "missing application label {label}: {html}"
        );
        assert!(!html.contains("Scroll to bottom"), "{html}");
        assert!(!html.contains(" inert"), "{html}");
    }
}

#[derive(Clone, PartialEq, Props)]
struct LabelledActionProps {
    label: String,
}

fn labelled_action(props: LabelledActionProps) -> Element {
    rsx! {
        ChatLayoutScrollButton { is_visible: true, label: props.label, onclick: |_| {} }
    }
}

#[test]
fn empty_application_labels_remain_named_icon_only_actions() {
    for label in ["", "   "] {
        let mut dom = VirtualDom::new_with_props(
            labelled_action,
            LabelledActionProps {
                label: label.to_owned(),
            },
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains("aria-label=\"Scroll to bottom\""), "{html}");
        assert!(html.contains("data-visible=\"true\""), "{html}");
        assert!(!html.contains("data-expanded"), "{html}");
    }
}
