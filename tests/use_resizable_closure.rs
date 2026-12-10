use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ResizableOptions, ResizeDirection, ResizeHandleWithOptions, ResizePercentLimit, ResizeSize,
    percent, pixel, use_resizable,
};

#[path = "../examples/showcase/use_resizable.rs"]
mod showcase;

#[test]
fn exact_pixel_and_percentage_forms() {
    assert_eq!(ResizeSize::from(42.0), pixel(42.0));
    assert_eq!(ResizeSize::from(42_i32), pixel(42.0));
    assert_eq!(ResizeSize::from(42_u32), pixel(42.0));
    assert_eq!("172.5px".parse(), Ok(pixel(172.5)));
    assert_eq!("40%".parse(), Ok(ResizeSize::Percent(40.0, None)));
    assert_eq!("0%".parse(), Ok(ResizeSize::Percent(0.0, None)));
    assert_eq!("100%".parse(), Ok(ResizeSize::Percent(100.0, None)));
    for invalid in [
        " 50px",
        "50px ",
        "50",
        "-1px",
        "1e2px",
        ".5px",
        "12.px",
        "1PX",
        "NaNpx",
        "101%",
        "40%px",
        "calc(40%)",
        "40px\n",
        "40%\n",
        "40% ",
        "40.0.0%",
    ] {
        assert!(invalid.parse::<ResizeSize>().is_err(), "{invalid:?}");
    }
}

#[test]
fn defaults_and_unbounded_maximum_render_with_matching_directions() {
    let options = ResizableOptions::default();
    assert!(matches!(options.direction, ResizeDirection::Horizontal));
    assert_eq!(options.default_size, pixel(250.0));
    assert_eq!(options.min_size, pixel(50.0));
    assert_eq!(options.max_size, None);

    #[component]
    fn Fixture() -> Element {
        let defaults = use_resizable(ResizableOptions::default());
        let unbounded = use_resizable(ResizableOptions {
            direction: ResizeDirection::Vertical,
            default_size: 1400.into(),
            max_size: Some(pixel(f64::INFINITY)),
            ..ResizableOptions::default()
        });
        rsx! {
            ResizeHandleWithOptions { label: "Default region", resizable: defaults }
            ResizeHandleWithOptions { label: "Unbounded region", resizable: unbounded,
                direction: ResizeDirection::Vertical }
        }
    }
    let html = render_element(rsx! { Fixture {} });
    assert_eq!(html.matches("aria-valuemin=\"50\"").count(), 2, "{html}");
    for expected in [
        "aria-valuenow=\"250\"",
        "aria-valuenow=\"1400\"",
        "aria-valuemax=\"1400\"",
        "aria-orientation=\"vertical\"",
        "aria-orientation=\"horizontal\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn mismatched_handle_direction_is_disabled() {
    #[component]
    fn Fixture() -> Element {
        let region = use_resizable(ResizableOptions::default());
        rsx! {
            ResizeHandleWithOptions { resizable: region, direction: ResizeDirection::Vertical }
        }
    }
    let html = render_element(rsx! { Fixture {} });
    assert!(html.contains("aria-disabled=\"true\""), "{html}");
    assert!(!html.contains("tabindex=\"0\""), "{html}");
}

#[test]
fn percentage_floor_and_ceiling_resolve_in_rendered_values() {
    #[component]
    fn Fixture() -> Element {
        let floor = use_resizable(ResizableOptions {
            default_size: percent(10.0, Some(ResizePercentLimit::Floor(333.0))),
            ..ResizableOptions::default()
        });
        let ceiling = use_resizable(ResizableOptions {
            default_size: percent(90.0, Some(ResizePercentLimit::Ceiling(400.0))),
            ..ResizableOptions::default()
        });
        rsx! {
            ResizeHandleWithOptions { label: "Floor", resizable: floor }
            ResizeHandleWithOptions { label: "Ceiling", resizable: ceiling }
        }
    }
    let html = render_element(rsx! { Fixture {} });
    assert!(html.contains("aria-valuenow=\"333\""), "{html}");
    assert!(html.contains("aria-valuenow=\"400\""), "{html}");
}

#[test]
fn registered_showcase_exposes_assigned_geometry_fixtures() {
    let html = render_element(rsx! { showcase::UseResizableExamples {} });
    for expected in [
        "id=\"use-resizable-examples\"",
        "aria-controls=\"resizable-layout-sidebar\"",
        "aria-controls=\"resizable-initial-percent\"",
        "aria-controls=\"resizable-live-floor\"",
        "aria-controls=\"resizable-live-ceiling\"",
        "aria-controls=\"resizable-vertical-region\"",
        "aria-controls=\"resizable-viewport-region\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
