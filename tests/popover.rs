use dioxus::prelude::*;

use astryx_dioxus::{LayerPlacement, Popover, PopoverAlignment, PopoverRole, SpacingStep};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn panel(html: &str) -> &str {
    html.split('>')
        .find(|tag| tag.contains("class=\"astryx-popover astryx-popover--component"))
        .expect("painted popover surface")
}

#[test]
fn default_anchored_popover_preserves_trigger_content_and_close_control() {
    let html = render(|| {
        rsx! {
            Popover { label: "Preferences", content: rsx! { input { "aria-label": "Name" } },
                button { "Open preferences" }
            }
        }
    });
    let surface = panel(&html);
    for attribute in [
        "data-placement=\"below\"",
        "data-alignment=\"start\"",
        "data-auto-width=\"true\"",
        "data-open=\"false\"",
        "data-popover-trigger-mode=\"children\"",
        "data-popover-enabled=\"true\"",
        "data-popover-autofocus=\"true\"",
        "data-popover-light-dismiss=\"true\"",
        "data-popover-escape-dismiss=\"true\"",
        "popover=\"manual\"",
        "role=\"dialog\"",
        "aria-label=\"Preferences\"",
        "--_popover-padding:var(--spacing-3);",
    ] {
        assert!(
            surface.contains(attribute),
            "missing {attribute}: {surface}"
        );
    }
    assert!(html.contains("Open preferences"));
    assert!(html.contains("aria-label=\"Name\""));
    assert!(html.contains(">Close popover</button>"));
    assert!(!surface.contains("aria-modal"));
}

#[test]
fn sibling_mode_supports_self_semantic_content_and_an_explicit_css_size() {
    let html = render(|| {
        rsx! {
            button { id: "action-anchor", "Actions" }
            Popover { anchor_ref: "action-anchor", label: "Not the menu name", role: PopoverRole::None,
                placement: LayerPlacement::Start, alignment: PopoverAlignment::Center,
                width: Some("min(40rem, 120vw)".into()), padding: SpacingStep::Half, is_open: true,
                is_enabled: false, has_close_button: false, has_auto_focus: false,
                has_light_dismiss: false, has_escape_dismiss: false,
                content: rsx! { div { role: "menu", "aria-label": "Actions",
                    button { role: "menuitem", "Archive" }
                } },
            }
        }
    });
    let surface = panel(&html);
    for attribute in [
        "data-popover-anchor=\"action-anchor\"",
        "data-popover-trigger-mode=\"external\"",
        "data-placement=\"start\"",
        "data-alignment=\"center\"",
        "data-open=\"true\"",
        "data-popover-enabled=\"false\"",
        "data-popover-autofocus=\"false\"",
        "data-popover-light-dismiss=\"false\"",
        "data-popover-escape-dismiss=\"false\"",
        "--_popover-width:min(40rem, 120vw);",
        "--_popover-padding:var(--spacing-0-5);",
    ] {
        assert!(
            surface.contains(attribute),
            "missing {attribute}: {surface}"
        );
    }
    for attribute in [" role=", "aria-label", "aria-modal", "data-auto-width"] {
        assert!(
            !surface.contains(attribute),
            "unexpected {attribute}: {surface}"
        );
    }
    assert!(html.contains("role=\"menu\""));
    assert!(!html.contains("Close popover"));
}

#[test]
fn open_dialog_is_modal_unless_the_caller_opts_out() {
    let html = render(|| {
        rsx! {
            Popover { label: "Modal", is_open: true,
                content: rsx! { button { "Done" } },
                button { "Open modal" }
            }
            Popover { label: "Nonmodal", is_open: true, is_modal: false,
                close_button_label: "Dismiss preferences", content: rsx! { button { "Done" } },
                button { "Open nonmodal" }
            }
        }
    });
    let dialog = |name: &str| {
        html.split('>')
            .find(|tag| tag.contains(&format!("aria-label=\"{name}\"")))
            .expect("named popover")
    };
    assert!(dialog("Modal").contains("aria-modal=\"true\""));
    assert!(!dialog("Nonmodal").contains("aria-modal"));
    assert!(html.contains(">Dismiss preferences</button>"));
}
