use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ToggleButton;

#[path = "../examples/showcase/toggle_button.rs"]
mod showcase;

use showcase::ToggleButtonExamples;

#[test]
fn pressed_state_owns_semantics_and_swaps_icon() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ToggleButton { label: "Favorite", is_icon_only: true, is_pressed: true, "aria-pressed": "false",
                icon: rsx! { span { "Outline icon" } }, pressed_icon: rsx! { span { "Solid icon" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "aria-pressed=\"true\"",
        "aria-label=\"Favorite\"",
        "data-is-pressed=\"true\"",
        "Solid icon",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("Outline icon") && !html.contains("aria-pressed=\"false\""));
}

#[test]
fn showcase_renders_all_six_patterns_and_their_initial_states() {
    let mut dom = VirtualDom::new(ToggleButtonExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for heading in [
        "Toggle Button",
        "ToggleButton — Color",
        "ToggleButton — Group",
        "ToggleButton — Icon Swap",
        "ToggleButton — Label",
        "ToggleButton — States",
    ] {
        assert!(html.contains(&format!("<h3>{heading}</h3>")), "{heading}");
    }
    for name in ["View mode", "Text formatting", "Filters"] {
        assert!(html.contains(&format!("aria-label=\"{name}\"")), "{name}");
    }

    let buttons: Vec<_> = html
        .split("<button ")
        .skip(1)
        .filter_map(|part| part.split_once("</button>"))
        .map(|(button, _)| button)
        .collect();
    for (label, is_pressed) in [
        ("Bookmark", true),
        ("Notifications", false),
        ("Save", true),
        ("List view", true),
        ("Grid view", false),
        ("Bold", true),
        ("Mute notifications", false),
        ("Visible", true),
        ("Filter", false),
        ("Nearby", false),
    ] {
        assert!(
            buttons.iter().any(|button| {
                button.contains(&format!("aria-label=\"{label}\""))
                    && button.contains(&format!("aria-pressed=\"{is_pressed}\""))
            }),
            "missing {label} with pressed={is_pressed}"
        );
    }
    assert_eq!(buttons.len(), 33);
    assert_eq!(
        buttons
            .iter()
            .filter(|b| b.contains("aria-busy=\"true\""))
            .count(),
        2
    );
    assert_eq!(
        buttons
            .iter()
            .filter(|b| b.contains("aria-disabled=\"true\""))
            .count(),
        2
    );
}
