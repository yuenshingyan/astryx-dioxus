use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{DialogPurpose, Drawer, DrawerExperimental, DrawerSide, SpacingStep};

#[test]
fn native_focus_fallback_does_not_claim_the_caller_marker() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Drawer { is_open: true, on_open_change: |_| {}, label: "Details",
                button { "Review" }
                button { "data-autofocus": "true", "Edit" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (root, content) = html.split_once('>').expect("Drawer renders a native host");
    assert!(root.starts_with("<dialog "), "{html}");
    assert!(root.contains("aria-label=\"Details\""), "{html}");
    assert!(
        !root.contains(" open") && !root.contains("aria-modal"),
        "{html}"
    );

    let (fallback, children) = content
        .split_once('>')
        .expect("Drawer renders a content container");
    assert!(
        fallback.starts_with("<div ") && fallback.contains(" tabindex=-1 "),
        "{html}"
    );
    assert!(fallback.contains(" autofocus"), "{html}");
    assert!(!fallback.contains("data-autofocus"), "{html}");
    assert!(
        children.contains("data-autofocus=\"true\">Edit</button>"),
        "{html}"
    );
    assert_eq!(html.matches("data-autofocus").count(), 1, "{html}");
}

#[test]
fn drawer_owns_no_close_control_and_only_the_modal_required_has_alert_semantics() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Drawer { is_open: false, on_open_change: |_| {}, label: "Required modal",
                purpose: DialogPurpose::Required, side: DrawerSide::Start, padding: SpacingStep::Zero,
                experimental: Some(DrawerExperimental { is_full_width_on_mobile: true }),
                "Modal content"
            }
            Drawer { is_open: false, on_open_change: |_| {}, label: "Required inspector",
                purpose: DialogPurpose::Required, has_scrim: false, width: Some("50%".into()),
                "Inspector content"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let mut roots = html.split("<dialog ").skip(1).map(|node| {
        node.split_once('>')
            .expect("native drawer host is rendered")
            .0
    });
    let modal = roots.next().expect("modal drawer");
    let inspector = roots.next().expect("non-modal drawer");
    assert!(modal.contains("role=\"alertdialog\""), "{html}");
    assert!(modal.contains("data-side=\"start\""), "{html}");
    assert!(modal.contains("data-has-scrim=\"true\""), "{html}");
    assert!(modal.contains("data-full-width=\"true\""), "{html}");
    assert!(modal.contains("--_drawer-width:400px;"), "{html}");
    assert!(
        modal.contains("--_drawer-padding:var(--spacing-0);"),
        "{html}"
    );
    assert!(!inspector.contains("role="), "{html}");
    assert!(inspector.contains("data-side=\"end\""), "{html}");
    assert!(inspector.contains("data-has-scrim=\"false\""), "{html}");
    assert!(inspector.contains("--_drawer-width:50%;"), "{html}");
    assert!(!html.contains("<button"), "{html}");
}
