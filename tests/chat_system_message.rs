use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ChatSystemMessage, ChatSystemMessageVariant};

#[path = "../examples/showcase/chat_system_message.rs"]
mod showcase;

use showcase::ChatSystemMessageExamples;

#[test]
fn notice_renders_icon_first_without_adding_live_semantics() {
    let html = render_element(rsx! {
        ChatSystemMessage { id: "notice", class: "custom", icon: rsx! { b { "Glyph" } }, "Conversation started" }
    });
    assert!(html.contains("id=\"notice\"") && html.contains("custom"));
    assert!(html.contains("data-variant=\"default\""));
    assert!(html.find("Glyph").unwrap() < html.find("Conversation started").unwrap());
    assert!(!html.contains("astryx-divider__line"));
    assert!(!html.contains("role=") && !html.contains("aria-live"));
    let empty_icon = render_element(rsx! { ChatSystemMessage { icon: rsx! {}, "Notice" } });
    assert!(!empty_icon.contains("astryx-chat-system-message__icon"));
}

#[test]
fn divider_delegates_semantics_and_ignores_icon() {
    let html = render_element(rsx! {
        ChatSystemMessage { variant: ChatSystemMessageVariant::Divider, "data-probe": "date",
            icon: rsx! { "Ignored glyph" }, strong { "Today" }
        }
    });
    for expected in [
        "data-probe=\"date\"",
        "data-variant=\"divider\"",
        "role=\"separator\"",
        "aria-orientation=\"horizontal\"",
        "aria-labelledby=",
        "<strong>Today</strong>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("class=\"astryx-divider__line\"").count(), 2);
    assert_eq!(html.matches("role=").count(), 1);
    assert!(!html.contains("Ignored glyph") && !html.contains("aria-live"));
}

#[test]
fn named_examples_render_their_notices_in_five_transcript_logs() {
    let html = render_element(rsx! { ChatSystemMessageExamples {} });
    let logs: Vec<_> = html.split("role=\"log\"").skip(1).collect();
    assert_eq!(logs.len(), 5);
    assert_eq!(html.matches("aria-live=\"polite\"").count(), logs.len());
    assert_eq!(html.matches("tabindex=\"0\"").count(), logs.len());

    let patterns = [
        ("system-showcase-title", 5, 2, 0),
        ("system-default-title", 2, 0, 0),
        ("system-divider-title", 2, 2, 0),
        ("system-icon-title", 4, 0, 4),
        ("system-status-title", 7, 3, 3),
    ];
    for (log, (title, rows, dates, icons)) in logs.into_iter().zip(patterns) {
        assert!(log.contains(&format!("aria-labelledby=\"{title}\"")));
        assert_eq!(
            log.matches("class=\"astryx-chat-system-message ").count(),
            rows
        );
        assert_eq!(log.matches("role=\"separator\"").count(), dates);
        assert_eq!(log.matches("<svg").count(), icons);
    }
}
