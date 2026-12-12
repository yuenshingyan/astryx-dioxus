use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ChatSendButton;

#[path = "../examples/showcase/chat_send_button.rs"]
mod chat_send_button_examples;

use chat_send_button_examples::ChatSendButtonExamples;

fn showcase_html() -> String {
    let mut dom = VirtualDom::new(ChatSendButtonExamples);
    dom.rebuild_in_place();
    render(&dom)
}

fn recipe<'a>(html: &'a str, heading: &str) -> &'a str {
    html.split_once(heading)
        .unwrap_or_else(|| panic!("missing recipe {heading}"))
        .1
        .split("<h3")
        .next()
        .expect("recipe body")
}

fn buttons(html: &str) -> Vec<&str> {
    html.split("<button ")
        .skip(1)
        .map(|button| button.split_once("</button>").expect("closed button").0)
        .collect()
}

fn assert_state(button: &str, label: &str, variant: &str, size: &str, is_disabled: bool) {
    for attr in [
        format!("aria-label=\"{label}\""),
        format!("data-variant=\"{variant}\""),
        format!("data-size=\"{size}\""),
    ] {
        assert!(button.contains(&attr), "missing {attr}: {button}");
    }
    assert_eq!(button.contains("aria-disabled=\"true\""), is_disabled);
}

#[test]
fn custom_icon_recipe_preserves_plane_check_sparkles_and_stop_artwork() {
    let html = showcase_html();
    let actions = buttons(recipe(&html, "ChatSendButton — Custom Icon"));
    assert_eq!(actions.len(), 4);
    for (index, path) in [
        "m3 3 18 9-18 9 4-9zm4 9h14",
        "m5 12 4 4L19 6",
        "m12 3 2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5z",
        "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM9 9l6 6m0-6-6 6",
    ]
    .iter()
    .enumerate()
    {
        assert!(actions[index].contains(&format!("d=\"{path}\"")));
        let (label, variant) = if index == 3 {
            ("Stop", "secondary")
        } else {
            ("Send", "primary")
        };
        assert_state(actions[index], label, variant, "md", false);
    }
}

#[test]
fn custom_artwork_accepts_arbitrary_elements_not_a_fixed_icon_enum() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ChatSendButton { is_disabled: false,
                send_icon: rsx! { strong { "Caller send artwork" } },
                stop_icon: rsx! { em { "Unselected stop artwork" } },
            }
            ChatSendButton { is_stop_shown: true,
                send_icon: rsx! { strong { "Unselected send artwork" } },
                stop_icon: rsx! { em { "Caller stop artwork" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("<strong>Caller send artwork</strong>"));
    assert!(html.contains("<em>Caller stop artwork</em>"));
    assert!(!html.contains("Unselected"));
}

#[test]
fn showcase_recipe_contains_ready_custom_and_streaming_actions() {
    let html = showcase_html();
    let actions = buttons(recipe(&html, "Showcase"));
    assert_eq!(actions.len(), 3);
    assert_state(actions[0], "Send", "primary", "md", false);
    assert_state(actions[1], "Send", "primary", "md", false);
    assert!(actions[1].contains("m12 3 2.5 6.5L21 12"));
    assert_state(actions[2], "Stop", "secondary", "md", false);
}

#[test]
fn states_recipe_has_disabled_ready_streaming_at_both_sizes() {
    let html = showcase_html();
    let actions = buttons(recipe(&html, "ChatSendButton — States"));
    assert_eq!(actions.len(), 6);
    for (row, size) in actions.as_chunks::<3>().0.iter().zip(["sm", "md"]) {
        assert_state(row[0], "Send", "primary", size, true);
        assert_state(row[1], "Send", "primary", size, false);
        assert_state(row[2], "Stop", "secondary", size, false);
    }
}
