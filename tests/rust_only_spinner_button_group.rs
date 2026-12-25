use astryx_dioxus::{ButtonGroup, ButtonGroupOrientation, Spinner};
use dioxus::prelude::*;

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn spinner_labels_and_rotors_keep_distinct_ssr_identities() {
    let html = render(|| {
        rsx! {
            Spinner { label: "Exporting" }
            Spinner { accessible_label: "Syncing" }
        }
    });
    let rotor_ids: Vec<_> = html
        .split("data-astryx-spinner-rotor-id=\"")
        .skip(1)
        .filter_map(|tag| tag.split('"').next())
        .collect();
    assert_eq!(rotor_ids.len(), 2, "{html}");
    assert!(
        !rotor_ids[0].is_empty() && !rotor_ids[1].is_empty(),
        "{html}"
    );
    assert_ne!(rotor_ids[0], rotor_ids[1], "{html}");
    let label = format!("{}-label", rotor_ids[0]);
    assert!(
        html.contains(&format!("aria-labelledby=\"{label}\"")),
        "{html}"
    );
    assert!(html.contains(&format!("id=\"{label}\"")), "{html}");
    assert!(html.contains("aria-label=\"Syncing\""), "{html}");
    assert_eq!(html.matches("role=\"progressbar\"").count(), 2, "{html}");
}

#[test]
fn button_group_leaves_caller_native_tab_indices_and_layers_intact_in_ssr() {
    let html = render(|| {
        rsx! {
            ButtonGroup {
                label: "Editing",
                orientation: ButtonGroupOrientation::Vertical,
                is_disabled: true,
                button { "tabindex": "4", "Copy" }
                a { href: "/paste", "Paste" }
                div { role: "group", "aria-label": "Independent controls",
                    button { "tabindex": "2", "Delete" }
                }
            }
        }
    });
    for marker in [
        "aria-label=\"Editing\"",
        "aria-disabled=\"true\"",
        "data-orientation=\"vertical\"",
        "tabindex=\"4\"",
        "tabindex=\"2\"",
        "href=\"/paste\"",
        "aria-label=\"Independent controls\"",
    ] {
        assert!(html.contains(marker), "missing {marker}: {html}");
    }
    assert_eq!(html.matches("role=\"group\"").count(), 2, "{html}");
    assert!(!html.contains("data-astryx-touch-action"), "{html}");
    assert!(!html.contains("--_group-hit-"), "{html}");
}
