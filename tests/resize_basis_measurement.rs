use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{ResizableOptions, ResizeDirection, percent, pixel, use_resizable};

#[component]
fn SizingProbe(direction: ResizeDirection, has_container: bool) -> Element {
    let region = use_resizable(ResizableOptions {
        direction,
        default_size: percent(50.0, None),
        min_size: pixel(0.0),
        basis_id: has_container.then(|| "not-mounted-on-server".to_owned()),
        ..ResizableOptions::default()
    });
    let size = region.size();
    rsx! { output { "{size}" } }
}

#[test]
fn server_container_measurement_remains_deterministic_on_both_axes() {
    for direction in [ResizeDirection::Horizontal, ResizeDirection::Vertical] {
        let html = render_element(rsx! { SizingProbe { direction, has_container: true } });
        assert!(html.contains(">600<"), "{html}");
    }
}

#[test]
fn server_viewport_measurement_needs_no_browser_on_either_axis() {
    for direction in [ResizeDirection::Horizontal, ResizeDirection::Vertical] {
        let html = render_element(rsx! { SizingProbe { direction, has_container: false } });
        assert!(html.contains(">600<"), "{html}");
    }
}
