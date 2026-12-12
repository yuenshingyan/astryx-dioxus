use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{BadgeVariant, ChatComposerToken, ChatTokenizedText};

fn badge(value: &str, label: &str) -> ChatComposerToken {
    ChatComposerToken::Badge {
        value: value.into(),
        label: label.into(),
        variant: BadgeVariant::BLUE,
        icon: None,
    }
}

#[test]
fn literal_matches_respect_order_and_last_duplicate_definition() {
    let mut dom = VirtualDom::new(|| {
        let tokens = vec![
            badge("", "Ignored"),
            badge("a+", "Old"),
            badge("a+b", "Long"),
            badge("a+", "Short"),
        ];
        rsx! { ChatTokenizedText { tokens, id: "tokens", text: "🙂 a+b a+" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("astryx-chat-tokenized-text__token").count(), 2);
    assert!(
        html.contains("🙂 ") && html.contains("</span>b ") && html.contains("Short"),
        "{html}"
    );
    assert!(!html.contains("Ignored") && !html.contains("Old") && !html.contains("Long"));
}

#[test]
fn structured_tokens_forward_badge_variants_and_default_to_neutral() {
    let mut dom = VirtualDom::new(|| {
        let tokens: Vec<_> = [
            ("@default", None),
            ("@neutral", Some(BadgeVariant::NEUTRAL)),
            ("@info", Some(BadgeVariant::INFO)),
            ("@success", Some(BadgeVariant::SUCCESS)),
            ("@warning", Some(BadgeVariant::WARNING)),
            ("@error", Some(BadgeVariant::ERROR)),
            ("@blue", Some(BadgeVariant::BLUE)),
            ("@cyan", Some(BadgeVariant::CYAN)),
            ("@green", Some(BadgeVariant::GREEN)),
            ("@orange", Some(BadgeVariant::ORANGE)),
            ("@pink", Some(BadgeVariant::PINK)),
            ("@purple", Some(BadgeVariant::PURPLE)),
            ("@red", Some(BadgeVariant::RED)),
            ("@teal", Some(BadgeVariant::TEAL)),
            ("@yellow", Some(BadgeVariant::YELLOW)),
        ]
        .into_iter()
        .map(|(value, variant)| ChatComposerToken::badge(value, value, variant, None))
        .collect();
        rsx! {
            ChatTokenizedText {
                tokens,
                text: "@default @neutral @info @success @warning @error @blue @cyan @green @orange @pink @purple @red @teal @yellow",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let variants = html
        .split("data-variant=\"")
        .skip(1)
        .filter_map(|part| part.split_once('"').map(|(variant, _)| variant))
        .collect::<Vec<_>>();
    assert_eq!(
        variants,
        [
            "neutral", "neutral", "info", "success", "warning", "error", "blue", "cyan", "green",
            "orange", "pink", "purple", "red", "teal", "yellow",
        ],
        "{html}"
    );
}

#[test]
fn example_taxonomy_is_caller_chosen() {
    let mut dom = VirtualDom::new(|| {
        let tokens = [
            ("@cindy", "@Cindy", BadgeVariant::GREEN),
            ("#bug", "#bug", BadgeVariant::BLUE),
            ("#feat", "#feature", BadgeVariant::RED),
        ]
        .into_iter()
        .map(|(value, label, variant)| ChatComposerToken::badge(value, label, Some(variant), None))
        .collect();
        rsx! { ChatTokenizedText { tokens, text: "@cindy filed #bug and #feat for the sprint" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let badges: Vec<_> = html
        .split("data-variant=\"")
        .skip(1)
        .map(|part| {
            let (variant, rest) = part.split_once('"').unwrap();
            let (_, label_span) = rest.split_once("class=\"astryx-badge__label\"").unwrap();
            let (_, label) = label_span.split_once('>').unwrap();
            (label.split_once("</span>").unwrap().0, variant)
        })
        .collect();
    assert_eq!(
        badges,
        [("@Cindy", "green"), ("#bug", "blue"), ("#feature", "red")],
        "{html}"
    );
}

#[test]
fn unmatched_text_is_preserved_with_or_without_definitions() {
    const TEXT: &str = "  @Alice\t🙂\n\nNext line.  ";
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatTokenizedText { text: TEXT }
            ChatTokenizedText { text: TEXT, tokens: vec![badge("", "Ignored")] }
            ChatTokenizedText { text: TEXT, tokens: vec![badge("@alice", "Different case")] }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches(TEXT).count(), 3, "{html}");
    assert!(
        !html.contains("astryx-chat-tokenized-text__token"),
        "{html}"
    );
}

#[test]
fn plain_text_projects_badge_and_repeated_custom_tokens_in_order() {
    let mut dom = VirtualDom::new(|| {
        let tokens = vec![
            badge("@ada", "@Ada"),
            ChatComposerToken::Custom {
                value: "猫".into(),
                render: Callback::new(|()| rsx! { em { "Cat" } }),
            },
        ];
        rsx! { ChatTokenizedText { tokens, text: "猫 & @ada & 猫" } }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (before_badge, after_badge) = html.split_once("class=\"astryx-badge ").unwrap();
    assert_eq!(html.matches("<em>Cat</em>").count(), 2, "{html}");
    assert_eq!(html.matches("class=\"astryx-badge ").count(), 1, "{html}");
    assert!(before_badge.contains("<em>Cat</em>"), "{html}");
    let (badge, trailing) = after_badge.split_once("@Ada</span>").unwrap();
    assert!(badge.contains("data-variant=\"blue\""), "{html}");
    assert!(trailing.contains("<em>Cat</em>"), "{html}");
    assert!(!html.contains("@ada") && !html.contains('猫'), "{html}");
    assert_eq!(
        html.matches(" &#38; ").count() + html.matches(" &amp; ").count(),
        2,
        "{html}"
    );
}
