use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::ToggleButton;

#[test]
fn stable_label_and_icon_fallback_survive_both_pressed_states() {
    for is_pressed in [false, true] {
        let mut dom = VirtualDom::new_with_props(
            |is_pressed: bool| {
                rsx! {
                    ToggleButton { label: "Stable name", is_pressed,
                        icon: rsx! { span { "Fallback artwork" } },
                    }
                    ToggleButton { label: "Stable text name", is_pressed,
                        if is_pressed { "Selected content" } else { "Resting content" }
                    }
                }
            },
            is_pressed,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let buttons: Vec<_> = html
            .split("<button ")
            .skip(1)
            .filter_map(|part| part.split_once("</button>"))
            .map(|(button, _)| button)
            .collect();
        assert_eq!(buttons.len(), 2);
        assert!(buttons[0].contains("aria-label=\"Stable name\""));
        assert!(buttons[0].contains("data-icon-only=\"true\""));
        assert!(buttons[0].contains("Fallback artwork"));
        assert!(!buttons[0].contains("astryx-toggle-button__visible"));
        assert!(buttons[1].contains("aria-label=\"Stable text name\""));
        assert!(!buttons[1].contains("data-icon-only"));
        let content = if is_pressed {
            "Selected content"
        } else {
            "Resting content"
        };
        assert!(buttons[1].contains(content));
        assert!(!buttons[1].contains(">Stable text name</span>"));
        for button in buttons {
            assert!(button.contains(&format!("aria-pressed=\"{is_pressed}\"")));
        }
    }
}

#[test]
fn loading_keeps_required_name_and_exposes_spinner() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ToggleButton { label: "Pending favorite", is_loading: true,
                icon: rsx! { span { "Favorite artwork" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Pending favorite\""));
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("astryx-button__spinner-overlay"));
    assert!(html.contains("astryx-spinner"));
}
