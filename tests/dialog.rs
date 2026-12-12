use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Dialog, DialogPurpose, DialogVariant, SizeValue, SpacingStep};

#[test]
fn modal_defaults_render_closed_until_the_browser_can_open_it() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: true, on_open_change: |_| {}, label: "Workspace details",
                p { "Any content" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (surface, content) = html.split_once('>').expect("dialog opening tag");
    assert!(surface.starts_with("<dialog "), "{html}");
    assert!(
        !surface.contains(" open") && !surface.contains("aria-modal"),
        "{html}"
    );
    for fragment in [
        "data-variant=\"standard\"",
        "data-purpose=\"info\"",
        "data-open=\"true\"",
        "aria-label=\"Workspace details\"",
        "--_dialog-width:400px",
        "--_dialog-max-height:75dvh",
    ] {
        assert!(surface.contains(fragment), "{html}");
    }
    assert!(!surface.contains("--_dialog-explicit-padding"), "{html}");
    assert!(content.contains("<p>Any content</p>"), "{html}");
}

#[test]
fn inline_fullscreen_preview_has_no_modal_semantics() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: true, on_open_change: |_| {}, is_inline: true,
                variant: DialogVariant::Fullscreen, purpose: DialogPurpose::Required,
                padding: SpacingStep::Zero,
                "Inline preview"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.starts_with("<div "), "{html}");
    for fragment in [
        "<dialog",
        "alertdialog",
        "aria-modal",
        "data-astryx-dialog-owner",
    ] {
        assert!(!html.contains(fragment), "{html}");
    }
    assert!(html.contains("data-variant=\"fullscreen\""), "{html}");
    assert!(
        html.contains("--_dialog-explicit-padding:var(--spacing-0)"),
        "{html}"
    );
}

#[test]
fn every_documented_padding_step_is_an_explicit_token_override() {
    for (step, token) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |step: SpacingStep| {
                rsx! {
                    Dialog { is_open: false, on_open_change: |_| {}, padding: step,
                        "Padding probe"
                    }
                }
            },
            step,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains(&format!(
                "--_dialog-explicit-padding:var(--spacing-{token})"
            )),
            "{html}"
        );
    }
}

#[test]
fn form_keeps_caller_preferred_dimensions_and_padding() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: false, on_open_change: |_| {}, purpose: DialogPurpose::Form,
                width: SizeValue::from("min(480px, 90%)"), max_height: SizeValue::from(300),
                padding: SpacingStep::Four,
                "Workspace settings"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "data-open=\"false\"",
        "data-purpose=\"form\"",
        "--_dialog-width:min(480px, 90%)",
        "--_dialog-max-height:300px",
        "--_dialog-explicit-padding:var(--spacing-4)",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
}
