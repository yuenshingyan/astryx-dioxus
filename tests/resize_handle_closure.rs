use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ResizableOptions, ResizeDirection, ResizeHandleWithOptions, use_resizable};

#[path = "../examples/showcase/resize_handle.rs"]
mod showcase;

fn separator<'a>(html: &'a str, label: &str) -> &'a str {
    let marker = format!("aria-label=\"{label}\"");
    let index = html.find(&marker).expect("named separator");
    let start = html[..index].rfind('<').expect("opening tag");
    let end = index + html[index..].find('>').expect("tag end");
    &html[start..=end]
}

#[test]
fn concrete_defaults_are_horizontal_inline_visible_and_auto_start() {
    let html = render_element(rsx! { ResizeHandleWithOptions { label: "Defaults" } });
    let tag = separator(&html, "Defaults");
    assert!(tag.contains("aria-orientation=\"vertical\""), "{tag}");
    assert!(tag.contains("data-pill-side=\"start\""), "{tag}");
    for absent in [
        "data-overlay",
        "data-divider",
        "data-auto-hide",
        "aria-disabled",
    ] {
        assert!(!tag.contains(absent), "unexpected {absent}: {tag}");
    }
}

#[test]
fn mismatched_region_axis_disables_interaction_and_removes_grab_zone() {
    #[component]
    fn Fixture() -> Element {
        let region = use_resizable(ResizableOptions::default());
        rsx! {
            ResizeHandleWithOptions {
                resizable: region,
                direction: ResizeDirection::Vertical,
                label: "Mismatched",
            }
        }
    }
    let html = render_element(rsx! { Fixture {} });
    assert!(separator(&html, "Mismatched").contains("aria-disabled=\"true\""));
    assert!(!html.contains("astryx-resize-handle-grab"), "{html}");
}

#[test]
fn option_matrix_renders_both_axes_sides_and_independent_flags() {
    let html = render_element(rsx! { showcase::ResizeHandleExamples {} });
    for (axis, orientation) in [("horizontal", "vertical"), ("vertical", "horizontal")] {
        for variant in 0..9 {
            let label = format!("resize-option-{axis}-{variant}");
            let tag = separator(&html, &label);
            assert!(
                tag.contains(&format!("aria-orientation=\"{orientation}\"")),
                "{tag}"
            );
            assert!(tag.contains("aria-valuenow=\"100\""), "{tag}");
            let side = match variant {
                2 | 4 => "end",
                3 => "center",
                _ => "start",
            };
            assert!(tag.contains(&format!("data-pill-side=\"{side}\"")), "{tag}");
            assert_eq!(tag.contains("data-overlay"), variant == 7, "{tag}");
            assert_eq!(
                tag.contains("data-divider"),
                variant == 6,
                "overlay must ignore divider: {tag}"
            );
            assert_eq!(
                tag.contains("aria-disabled=\"true\""),
                variant == 5,
                "{tag}"
            );
            assert_eq!(tag.contains("data-auto-hide"), variant == 8, "{tag}");
        }
    }
}
