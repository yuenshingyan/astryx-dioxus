use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ChatDensity, ChatMessageList, ChatMessageListAlign, SpacingStep};

#[test]
fn log_owns_semantics_and_reflects_streaming() {
    let html = render_element(rsx! {
        ChatMessageList { id: "transcript", "aria-label": "Conversation", role: "region", tabindex: "-1",
            is_streaming: true, density: ChatDensity::Compact, gap: SpacingStep::Zero, align: ChatMessageListAlign::Top,
            "Message"
        }
    });
    for expected in [
        "id=\"transcript\"",
        "aria-label=\"Conversation\"",
        "role=\"log\"",
        "tabindex=\"0\"",
        "aria-live=\"polite\"",
        "aria-busy=\"true\"",
        "--_chat-list-gap:var(--spacing-0)",
        "data-density=\"compact\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(
        !html.contains("region") && !html.contains("__spacer"),
        "{html}"
    );
}

#[test]
fn empty_state_only_replaces_top_level_empty_children() {
    let html = render_element(rsx! { ChatMessageList { empty_state: rsx! { "0" } } });
    assert!(
        html.contains(">0</div>") && html.contains("__spacer") && !html.contains("aria-busy"),
        "{html}"
    );
    let html =
        render_element(rsx! { ChatMessageList { empty_state: rsx! { "Empty" }, "Message" } });
    assert!(
        html.contains("Message") && !html.contains("Empty"),
        "{html}"
    );

    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            if false { "Hidden message" }
        }
    });
    assert!(html.contains("No messages"), "{html}");

    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            for _ in 0..0 { "Hidden message" }
        }
    });
    assert!(html.contains("No messages"), "{html}");
}

#[test]
fn a_placeholder_does_not_hide_other_children() {
    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" },
            if false { "Hidden message" }
            if true { "Visible message" }
        }
    });
    assert!(html.contains("Visible message"), "{html}");
    assert!(!html.contains("No messages"), "{html}");
}

#[component]
fn EmptyMessage() -> Element {
    VNode::empty()
}

#[test]
fn a_message_component_counts_as_content_even_if_it_renders_nothing() {
    let html = render_element(rsx! {
        ChatMessageList { empty_state: rsx! { "No messages" }, EmptyMessage {} }
    });
    assert!(!html.contains("No messages"), "{html}");
}

#[test]
fn every_supported_gap_overrides_the_density_default() {
    for (gap, suffix) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        let html = render_element(rsx! { ChatMessageList { gap, "Message" } });
        assert!(html.contains("data-density=\"balanced\""), "{html}");
        assert!(
            html.contains(&format!("--_chat-list-gap:var(--spacing-{suffix})")),
            "{html}"
        );
    }
    let html = render_element(rsx! { ChatMessageList { "Message" } });
    assert!(!html.contains("--_chat-list-gap"), "{html}");
}

#[component]
fn TranscriptWithHistory() -> Element {
    let action = use_callback(|()| -> Pin<Box<dyn Future<Output = ()>>> {
        panic!("SSR must not load older messages");
    });
    rsx! { ChatMessageList { scroll_to_top_action: action, "Latest reply" } }
}

#[test]
fn configured_history_renders_a_silent_sentinel_but_is_not_initially_pending() {
    let html = render_element(rsx! { TranscriptWithHistory {} });
    let sentinel = html
        .split("astryx-chat-message-list__sentinel")
        .nth(1)
        .unwrap();
    assert!(
        sentinel
            .split('>')
            .next()
            .unwrap()
            .contains("aria-hidden=\"true\"")
    );
    assert!(sentinel.contains("Latest reply"));
    assert!(
        !html.contains("astryx-chat-message-list__loading"),
        "{html}"
    );
    let html = render_element(rsx! { ChatMessageList { "Latest reply" } });
    assert!(
        !html.contains("astryx-chat-message-list__sentinel"),
        "{html}"
    );
}
