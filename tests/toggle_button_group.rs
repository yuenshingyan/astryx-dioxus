use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ButtonGroupOrientation, ButtonSize, LayerContentBoundary, SizeProvider, ToggleButton,
    ToggleButtonGroup, ToggleButtonGroupSelection,
};

#[test]
fn group_owns_member_state_and_stops_at_layer_boundary() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ToggleButtonGroup { label: " Views ", role: "toolbar", "aria-label": "Wrong", size: ButtonSize::Small, is_disabled: true,
                selection: ToggleButtonGroupSelection::Single { value: Some("grid".into()), onchange: EventHandler::new(|_| {}) },
                ToggleButton { label: "Grid", value: "grid", is_pressed: false }
                LayerContentBoundary { ToggleButton { label: "Layer grid", value: "grid" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("role=\"group\"")
            && html.contains("aria-label=\"Views\"")
            && !html.contains("Wrong"),
        "{html}"
    );
    let buttons: Vec<_> = html
        .match_indices("<button ")
        .map(|(index, _)| html[index..].split('>').next().unwrap())
        .collect();
    assert_eq!(buttons.len(), 2);
    assert!(
        buttons[0].contains("aria-pressed=\"true\"")
            && buttons[0].contains("aria-disabled=\"true\""),
        "{html}"
    );
    assert!(
        buttons[1].contains("aria-pressed=\"false\"")
            && !buttons[1].contains("aria-disabled=\"true\""),
        "{html}"
    );
}

#[test]
fn defaults_and_member_overrides_use_the_group_contract() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ButtonSize::Large,
                ToggleButtonGroup { label: "Views", selection: ToggleButtonGroupSelection::Single {
                    value: None, onchange: EventHandler::new(|_| {}),
                },
                    ToggleButton { label: "Grid", value: "grid", is_pressed: true }
                }
                ToggleButtonGroup { label: "Filters", orientation: ButtonGroupOrientation::Vertical, size: ButtonSize::Large,
                    selection: ToggleButtonGroupSelection::Multiple {
                        values: vec!["active".into(), "pending".into()], onchange: EventHandler::new(|_| {}),
                    },
                    ToggleButton { label: "Active", value: "active" }
                    ToggleButton { label: "Pending", value: "pending", size: ButtonSize::Small, is_disabled: true }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("data-orientation=\"horizontal\""), "{html}");
    assert!(html.contains("data-orientation=\"vertical\""), "{html}");
    let buttons: Vec<_> = html
        .match_indices("<button ")
        .map(|(index, _)| html[index..].split('>').next().unwrap())
        .collect();
    assert_eq!(buttons.len(), 3);
    for (button, (size, pressed, is_disabled)) in buttons.iter().zip([
        ("md", "false", false),
        ("lg", "true", false),
        ("sm", "true", true),
    ]) {
        assert!(
            button.contains(&format!("data-size=\"{size}\"")),
            "{button}"
        );
        assert!(
            button.contains(&format!("aria-pressed=\"{pressed}\"")),
            "{button}"
        );
        assert_eq!(button.contains("aria-disabled=\"true\""), is_disabled);
    }
}

#[test]
fn blank_group_name_returns_a_recoverable_render_error() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ErrorBoundary { handle_error: |_| rsx! { output { "Invalid toggle group name" } },
                ToggleButtonGroup { label: "   ", selection: ToggleButtonGroupSelection::Single {
                    value: None, onchange: EventHandler::new(|_| {}),
                },
                    ToggleButton { label: "Grid", value: "grid" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    // The child reports its error after the boundary's initial render.
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("Invalid toggle group name"), "{html}");
    assert!(!html.contains("role=\"group\""), "{html}");
}
