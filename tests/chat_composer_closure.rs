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
    assert!(!editor.contains("disabled"), "{html}");
    let action = opening_tag(&html, "button");
    assert!(action.contains("aria-label=\"Send\""), "{html}");
    assert!(action.contains("aria-disabled=\"true\""), "{html}");
    assert!(!html.contains("aria-label=\"Stop\""), "{html}");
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
