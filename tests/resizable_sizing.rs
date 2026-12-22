use std::str::FromStr;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::resizable::utils::{ParseResizeSizeError, percent as bounded_percent};
use astryx_dioxus::{
    ResizableOptions, ResizeDirection, ResizeHandleWithOptions, ResizePercentLimit, ResizeSize,
    percent, pixel, use_resizable,
};

#[component]
fn SizingProbe(options: ResizableOptions) -> Element {
    let region = use_resizable(options);
    let value = region.size();
    rsx! {
        output { "{value}" }
        ResizeHandleWithOptions { resizable: region, label: "Sizing probe" }
    }
}

fn render(options: ResizableOptions) -> String {
    render_element(rsx! { SizingProbe { options } })
}

#[test]
fn atomic_parsing_preserves_pixels_and_unbounded_percentages() {
    for (text, expected) in [
        ("0px", pixel(0.0)),
        ("00012px", pixel(12.0)),
        ("172.5px", pixel(172.5)),
        ("0%", percent(0.0, None)),
        ("100%", percent(100.0, None)),
        ("40.5%", percent(40.5, None)),
    ] {
        assert_eq!(ResizeSize::from_str(text), Ok(expected), "{text}");
    }
    assert_eq!(ResizeSize::from(172.5), pixel(172.5));
    assert_eq!(ResizeSize::from(172_u32), pixel(172.0));
    assert_eq!(ResizeSize::from(172), pixel(172.0));
}

#[test]
fn atomic_parsing_rejects_unreleased_syntax() {
    for text in [
        "",
        "12",
        " 12px",
        "12px ",
        "12px\n",
        "-1px",
        "+1px",
        ".5px",
        "1.px",
        "1e2px",
        "10 px",
        "1.2.3px",
        "NaNpx",
        "Infinitypx",
        "12PX",
        "calc(50% - 1px)",
        " 50px",
        "50px ",
        "50",
        "12.px",
        "1PX",
        "40%px",
        "calc(40%)",
        "40px\n",
        "40%\n",
        "40% ",
        "40.0.0%",
        "١px",
    ] {
        assert_eq!(
            ResizeSize::from_str(text),
            Err(ParseResizeSizeError::InvalidSyntax),
            "{text}"
        );
    }
    for input in ["101%", "100.1%"] {
        assert_eq!(
            ResizeSize::from_str(input),
            Err(ParseResizeSizeError::PercentageOutOfRange)
        );
    }
    assert_eq!(
        ResizeSize::from_str(&format!("{}px", "9".repeat(400))),
        Err(ParseResizeSizeError::InvalidNumber)
    );
}

#[test]
fn strict_utils_are_additive_to_the_legacy_root_helpers() {
    assert_eq!(
        bounded_percent(40.0, ResizePercentLimit::Floor(333.0)),
        percent(40.0, Some(ResizePercentLimit::Floor(333.0)))
    );
    assert_eq!(
        bounded_percent(10.0, ResizePercentLimit::Ceiling(400.0)),
        percent(10.0, Some(ResizePercentLimit::Ceiling(400.0)))
    );
    let compatible_literal = ResizableOptions {
        default_size: percent(40.0, None),
        ..ResizableOptions::default()
    };
    assert!(render(compatible_literal).contains(">480<"));
}

#[test]
fn infinite_and_invalid_maxima_fall_back_to_unbounded() {
    for max in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -1.0] {
        let html = render(ResizableOptions {
            max_size: Some(pixel(max)),
            ..ResizableOptions::default()
        });
        assert!(html.contains(">250<"), "{html}");
        assert!(html.contains("aria-valuemin=\"50\""), "{html}");
        assert!(html.contains("aria-valuemax=\"1200\""), "{html}");
    }
}

#[test]
fn invalid_numeric_inputs_use_role_specific_defaults() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        let html = render(ResizableOptions {
            default_size: pixel(invalid),
            min_size: pixel(invalid),
            max_size: Some(pixel(invalid)),
            ..ResizableOptions::default()
        });
        assert!(html.contains(">250<"), "{html}");
        assert!(html.contains("aria-valuemin=\"50\""), "{html}");
    }
}

#[test]
fn percentages_round_before_a_single_pixel_limit() {
    for (size, expected) in [
        (percent(1.04, None), "12"),
        (percent(1.05, None), "13"),
        (
            bounded_percent(1.05, ResizePercentLimit::Floor(13.25)),
            "13.25",
        ),
        (
            bounded_percent(1.05, ResizePercentLimit::Ceiling(12.75)),
            "12.75",
        ),
        (pixel(172.5), "172.5"),
        (pixel(-0.0), "0"),
    ] {
        let html = render(ResizableOptions {
            default_size: size,
            min_size: pixel(0.0),
            ..ResizableOptions::default()
        });
        assert!(html.contains(&format!(">{expected}<")), "{html}");
    }
}

#[test]
fn invalid_percentages_and_pixel_limits_use_the_role_fallback() {
    for size in [
        percent(-1.0, None),
        percent(101.0, None),
        percent(f64::NAN, None),
        bounded_percent(40.0, ResizePercentLimit::Floor(-1.0)),
        bounded_percent(40.0, ResizePercentLimit::Ceiling(f64::INFINITY)),
    ] {
        let html = render(ResizableOptions {
            default_size: size,
            ..ResizableOptions::default()
        });
        assert!(html.contains(">250<"), "{html}");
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
