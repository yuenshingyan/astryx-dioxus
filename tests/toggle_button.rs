use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ButtonElevation, ButtonSize, ToggleButton, ToggleButtonGroup, ToggleButtonGroupSelection,
};

#[path = "../examples/showcase/demo_async.rs"]
mod demo_async;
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
fn size_elevation_and_label_modes_are_reflected() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ToggleButton { label: "Default" }
            ToggleButton { label: "Pin", size: ButtonSize::Small, elevation: ButtonElevation::Low,
                is_pressed: true, icon: rsx! { span { "Pin glyph" } } }
            ToggleButtonGroup { label: "Views", size: ButtonSize::Large,
                selection: ToggleButtonGroupSelection::Single { value: None, onchange: EventHandler::new(|_| {}) },
                ToggleButton { label: "List view", value: "list", elevation: ButtonElevation::Medium,
                    icon: rsx! { span { "List glyph" } }, "List" }
                ToggleButton { label: "Grid view", value: "grid", size: ButtonSize::Medium,
                    elevation: ButtonElevation::High, is_icon_only: true, tooltip: "Show as a grid",
                    icon: rsx! { span { "Grid glyph" } }, "Not visible" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons: Vec<_> = html.split("<button ").skip(1).collect();
    assert_eq!(buttons.len(), 4);
    for (button, label, size, elevation) in [
        (buttons[0], "Default", "md", "none"),
        (buttons[1], "Pin", "sm", "low"),
        (buttons[2], "List view", "lg", "med"),
        (buttons[3], "Grid view", "md", "high"),
    ] {
        for attr in [
            format!("aria-label=\"{label}\""),
            format!("data-size=\"{size}\""),
            format!("data-elevation=\"{elevation}\""),
        ] {
            assert!(button.contains(&attr), "missing {attr}: {button}");
        }
    }
    assert!(
        buttons[0].contains("aria-pressed=\"false\"") && buttons[0].contains(">Default</span>")
    );
    assert!(buttons[1].contains("data-icon-only=\"true\"") && buttons[1].contains("Pin glyph"));
    assert!(buttons[1].contains("role=\"tooltip\"") && buttons[1].contains(">Pin</div>"));
    assert!(!buttons[1].contains("aria-describedby"));
    assert!(buttons[2].contains("List glyph") && buttons[2].contains(">List</span>"));
    assert!(!buttons[2].contains("data-icon-only") && !buttons[2].contains("role=\"tooltip\""));
    assert!(buttons[3].contains("data-icon-only=\"true\"") && buttons[3].contains("Grid glyph"));
    assert!(
        buttons[3].contains("aria-describedby=") && buttons[3].contains(">Show as a grid</div>")
    );
    assert!(!buttons[3].contains("Not visible") && !buttons[3].contains(">Grid view</div>"));
}

#[test]
fn showcase_renders_all_six_patterns_and_their_initial_states() {
    let mut dom = VirtualDom::new(ToggleButtonExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (html, _) = html
        .split_once("<details id=\"toggle-action-example\"")
        .unwrap();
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
