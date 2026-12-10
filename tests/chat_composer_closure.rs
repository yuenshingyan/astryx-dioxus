use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ChatComposer;

fn render_composer(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

fn opening_tag<'a>(html: &'a str, tag: &str) -> &'a str {
    html.split_once(&format!("<{tag}"))
        .and_then(|(_, tail)| tail.split_once('>'))
        .map(|(attributes, _)| attributes)
        .unwrap_or_else(|| panic!("missing {tag}: {html}"))
}

#[test]
fn defaults_render_enabled_editor_and_empty_disabled_send() {
    let html = render_composer(|| rsx! { ChatComposer { on_submit: |_| {} } });
    let editor = opening_tag(&html, "textarea");
    assert!(editor.contains("aria-label=\"Message\""), "{html}");
    assert!(
        editor.contains("placeholder=\"Type a message...\""),
        "{html}"
    );
    assert!(!editor.contains("disabled"), "{html}");
    let action = opening_tag(&html, "button");
    assert!(action.contains("aria-label=\"Send\""), "{html}");
    assert!(action.contains("aria-disabled=\"true\""), "{html}");
    assert!(!html.contains("aria-label=\"Stop\""), "{html}");
}

#[test]
fn all_seven_slots_render_in_composition_order_and_replace_defaults() {
    let html = render_composer(|| {
        rsx! {
            ChatComposer { on_submit: |_| {},
                drawer: rsx! { span { "slot-drawer" } },
                header_actions: rsx! { span { "slot-header-actions" } },
                header_context: rsx! { span { "slot-header-context" } },
                input: rsx! { input { "aria-label": "Custom editor" } },
                footer_actions: rsx! { span { "slot-footer-actions" } },
                send_actions: rsx! { span { "slot-send-actions" } },
                send_button: rsx! { button { "Custom send" } },
            }
        }
    });
    let positions = [
        "slot-drawer",
        "astryx-chat-composer__body",
        "slot-header-actions",
        "slot-header-context",
        "Custom editor",
        "slot-footer-actions",
        "slot-send-actions",
        "Custom send",
    ]
    .map(|marker| {
        html.find(marker)
            .unwrap_or_else(|| panic!("missing {marker}: {html}"))
    });
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
    assert!(!html.contains("<textarea"), "{html}");
    assert!(!html.contains("aria-label=\"Send\""), "{html}");
}

#[test]
fn input_and_send_replacements_are_independent() {
    let custom_input = render_composer(|| {
        rsx! { ChatComposer { on_submit: |_| {}, input: rsx! { input { "aria-label": "Custom" } } } }
    });
    assert!(!custom_input.contains("<textarea"), "{custom_input}");
    assert!(
        custom_input.contains("aria-label=\"Send\""),
        "{custom_input}"
    );
    let custom_send = render_composer(|| {
        rsx! { ChatComposer { on_submit: |_| {}, send_button: rsx! { button { "Custom" } } } }
    });
    assert!(custom_send.contains("<textarea"), "{custom_send}");
    assert!(
        !custom_send.contains("aria-label=\"Send\""),
        "{custom_send}"
    );
    assert_eq!(custom_send.matches("astryx-chat-composer__row").count(), 1);
}

#[test]
fn disabled_nonempty_composer_disables_editor_and_send() {
    let html = render_composer(|| {
        rsx! { ChatComposer { value: "Ready", is_disabled: true, on_submit: |_| {} } }
    });
    assert!(
        opening_tag(&html, "textarea").contains("disabled"),
        "{html}"
    );
    let action = opening_tag(&html, "button");
    assert!(action.contains("aria-label=\"Send\""), "{html}");
    assert!(action.contains("aria-disabled=\"true\""), "{html}");
}

#[test]
fn disabled_editor_keeps_stop_enabled_even_without_callback() {
    let html = render_composer(|| {
        rsx! { ChatComposer { is_disabled: true, is_stop_shown: true, on_submit: |_| {} } }
    });
    assert!(
        opening_tag(&html, "textarea").contains("disabled"),
        "{html}"
    );
    let action = opening_tag(&html, "button");
    assert!(action.contains("aria-label=\"Stop\""), "{html}");
    assert!(!action.contains("disabled"), "{html}");
    assert!(!html.contains("aria-label=\"Send\""), "{html}");
}
