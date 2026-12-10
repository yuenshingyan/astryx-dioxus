use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ChatComposer;

#[path = "../examples/showcase/chat_composer.rs"]
mod composer_examples;

use composer_examples::ChatComposerExamples;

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

fn render_showcase_recipe(id: &str, next_id: &str) -> String {
    let html = render_composer(|| rsx! { ChatComposerExamples {} });
    html.split_once(&format!("id=\"{id}\""))
        .and_then(|(_, recipe)| recipe.split_once(&format!("id=\"{next_id}\"")))
        .map(|(recipe, _)| recipe.to_owned())
        .unwrap_or_else(|| panic!("missing recipe boundaries {id}, {next_id}: {html}"))
}

#[test]
fn footer_actions_recipe_has_both_menu_triggers_and_mic_before_send() {
    let html = render_showcase_recipe(
        "chat-composer-footer-actions",
        "chat-composer-full-featured",
    );
    assert!(html.contains("ChatComposer — Footer Actions"), "{html}");
    let menu_buttons: Vec<_> = html
        .split("<button")
        .skip(1)
        .filter_map(|tail| tail.split_once("</button>").map(|(button, _)| button))
        .filter(|button| {
            button
                .split_once('>')
                .is_some_and(|(attributes, _)| attributes.contains("aria-haspopup=\"menu\""))
        })
        .collect();
    assert_eq!(menu_buttons.len(), 2, "{html}");
    // Text buttons use visible content for their name; only icon-only actions need aria-label.
    for (button, label) in menu_buttons.iter().zip(["Auto", "Settings"]) {
        assert!(
            button.contains(&format!("class=\"astryx-button__label\">{label}</span>")),
            "{button}"
        );
    }
    for label in ["Microphone", "Send"] {
        assert!(html.contains(&format!("aria-label=\"{label}\"")), "{html}");
    }
    assert!(html.find("aria-label=\"Microphone\"") < html.find("aria-label=\"Send\""));
}

#[test]
fn full_featured_recipe_composes_five_files_progress_and_custom_editor() {
    let html = render_showcase_recipe("chat-composer-full-featured", "chat-composer-attachments");
    assert!(html.contains("ChatComposer — Full Featured"), "{html}");
    for file in [
        "design-spec.pdf",
        "requirements.docx",
        "wireframes.fig",
        "api-spec.yaml",
        "user-research.csv",
    ] {
        assert!(
            html.contains(&format!("aria-label=\"Remove {file}\"")),
            "{html}"
        );
    }
    for label in [
        "Mention",
        "Attach file",
        "Full featured message",
        "Microphone",
    ] {
        assert!(html.contains(&format!("aria-label=\"{label}\"")), "{html}");
    }
    assert!(html.contains("Context window"), "{html}");
    assert!(html.contains("aria-valuenow=\"50\""), "{html}");
    assert!(
        html.contains("placeholder=\"Ask me anything...\""),
        "{html}"
    );
    assert_eq!(html.matches("<textarea").count(), 1, "{html}");
    assert_eq!(html.matches("aria-haspopup=\"menu\"").count(), 2, "{html}");
}

#[test]
fn named_showcase_retains_pinned_placeholder_and_width() {
    let html = render_showcase_recipe("chat-composer-showcase", "chat-composer-footer-actions");
    assert!(
        html.contains("inline-size:450px;max-inline-size:100%"),
        "{html}"
    );
    assert!(html.contains("placeholder=\"Type a message…\""), "{html}");
    assert_eq!(html.matches("<textarea").count(), 1, "{html}");
    assert!(html.contains("aria-label=\"Send\""), "{html}");
    assert!(!html.contains("aria-haspopup"), "{html}");
}

#[test]
fn simple_recipe_uses_default_placeholder_and_empty_send_guard() {
    let html = render_showcase_recipe("chat-composer-simple", "chat-composer-streaming");
    assert!(html.contains("ChatComposer — Simple"), "{html}");
    assert!(
        html.contains("inline-size:450px;max-inline-size:100%"),
        "{html}"
    );
    assert!(
        opening_tag(&html, "textarea").contains("placeholder=\"Type a message...\""),
        "{html}"
    );
    let send = opening_tag(&html, "button");
    assert!(send.contains("aria-label=\"Send\""), "{html}");
    assert!(send.contains("aria-disabled=\"true\""), "{html}");
    assert_eq!(html.matches("<textarea").count(), 1, "{html}");
}

#[test]
fn streaming_recipe_starts_with_pinned_draft_and_enabled_send() {
    let html = render_showcase_recipe("chat-composer-streaming", "chat-composer-fixed");
    assert!(html.contains("ChatComposer — Streaming"), "{html}");
    assert!(html.contains("Send a message to start streaming"), "{html}");
    assert!(
        html.contains("Click the send button to start streaming."),
        "{html}"
    );
    let editor = opening_tag(&html, "textarea");
    assert!(
        editor.contains("placeholder=\"Send a message to start streaming...\""),
        "{html}"
    );
    assert!(!editor.contains("disabled"), "{html}");
    let send = opening_tag(&html, "button");
    assert!(send.contains("aria-label=\"Send\""), "{html}");
    assert!(!send.contains("aria-disabled=\"true\""), "{html}");
    assert!(!html.contains("aria-label=\"Stop\""), "{html}");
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
