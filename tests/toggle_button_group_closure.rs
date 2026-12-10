use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ToggleButton, ToggleButtonGroup, ToggleButtonGroupSelection};

#[test]
fn empty_and_unmatched_controlled_values_leave_members_unpressed() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ToggleButtonGroup { label: "Empty single", selection: ToggleButtonGroupSelection::Single {
                value: None, onchange: EventHandler::new(|_| {}),
            },
                ToggleButton { label: "Empty single member", value: "grid", is_pressed: true }
            }
            ToggleButtonGroup { label: "Unmatched single", selection: ToggleButtonGroupSelection::Single {
                value: Some("absent".into()), onchange: EventHandler::new(|_| {}),
            },
                ToggleButton { label: "Unmatched single member", value: "grid", is_pressed: true }
            }
            ToggleButtonGroup { label: "Empty multiple", selection: ToggleButtonGroupSelection::Multiple {
                values: vec![], onchange: EventHandler::new(|_| {}),
            },
                ToggleButton { label: "Empty multiple member", value: "grid", is_pressed: true }
            }
            ToggleButtonGroup { label: "Unmatched multiple", selection: ToggleButtonGroupSelection::Multiple {
                values: vec!["absent".into()], onchange: EventHandler::new(|_| {}),
            },
                ToggleButton { label: "Unmatched multiple member", value: "grid", is_pressed: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("role=\"group\"").count(), 4, "{html}");
    assert_eq!(html.matches("aria-pressed=\"false\"").count(), 4, "{html}");
    assert!(!html.contains("aria-pressed=\"true\""), "{html}");
}

#[test]
fn only_value_bearing_members_use_multiple_selection() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ToggleButtonGroup { label: "Formats", selection: ToggleButtonGroupSelection::Multiple {
                values: vec!["bold".into()], onchange: EventHandler::new(|_| {}),
            },
                ToggleButton { label: "Bold", value: "bold", is_pressed: false }
                ToggleButton { label: "Italic", value: "italic", is_pressed: true }
                ToggleButton { label: "Standalone", is_pressed: true }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let buttons: Vec<_> = html
        .match_indices("<button ")
        .map(|(index, _)| html[index..].split('>').next().unwrap())
        .collect();
    assert_eq!(buttons.len(), 3, "{html}");
    for (button, pressed) in buttons.iter().zip(["true", "false", "true"]) {
        assert!(
            button.contains(&format!("aria-pressed=\"{pressed}\"")),
            "{button}"
        );
    }
}
