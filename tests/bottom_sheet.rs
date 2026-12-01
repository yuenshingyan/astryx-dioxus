use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{BottomSheet, BottomSheetHeight, DialogPurpose, SpacingStep};

fn sheet(is_open: bool) -> Element {
    rsx! {
        BottomSheet { is_open, label: "Filters",
            button { "Apply" }
        }
    }
}

#[test]
fn initially_open_standalone_sheet_renders_closed_on_the_server() {
    let mut closed = VirtualDom::new(|| sheet(false));
    closed.rebuild_in_place();
    let mut requested_open = VirtualDom::new(|| sheet(true));
    requested_open.rebuild_in_place();

    let html = render(&requested_open);
    let (host, _) = html.split_once('>').expect("native sheet host");
    assert!(host.starts_with("<dialog "), "{html}");
    assert!(host.contains("aria-label=\"Filters\""), "{html}");
    assert!(host.contains("data-open=\"false\""), "{html}");
    assert!(
        !host.contains(" open") && !host.contains("aria-modal"),
        "{html}"
    );
    assert_eq!(html, render(&closed));
}

#[test]
fn required_nonmodal_sheet_serializes_its_accessible_name_and_budgets() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            BottomSheet {
                label: "Review terms",
                purpose: DialogPurpose::Required,
                has_scrim: false,
                height: BottomSheetHeight::Custom("min(600px, 90dvh)".into()),
                padding: Some(SpacingStep::Half),
                final_focus_ref: Some("review-trigger".to_owned()),
                snap_points: vec![0.5.into(), "96PX".into(), ".5%".into(), "1e2px".into(), "5rem".into(), 1.1.into()],
                button { "Accept" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for attribute in [
        "role=\"alertdialog\"",
        "aria-label=\"Review terms\"",
        "data-purpose=\"required\"",
        "data-scrim=\"false\"",
        "data-height=\"custom\"",
        "--_sheet-budget:min(600px, 90dvh)",
        "--_sheet-padding:var(--spacing-0-5)",
        "data-final-focus=\"review-trigger\"",
        "data-snap-points=\"50% 96px .5%\"",
    ] {
        assert!(html.contains(attribute), "missing {attribute}: {html}");
    }
    let (body, _) = html
        .split_once("<div class=\"astryx-bottom-sheet__body\"")
        .and_then(|(_, rest)| rest.split_once('>'))
        .expect("sheet body");
    assert!(body.contains("role=\"region\""), "{html}");
    assert!(body.contains("aria-label=\"Review terms\""), "{html}");
    assert!(
        body.split_ascii_whitespace()
            .any(|attr| matches!(attr, "tabindex=-1" | "tabindex=\"-1\"")),
        "{html}"
    );
}
