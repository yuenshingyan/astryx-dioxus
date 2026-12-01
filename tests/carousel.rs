use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Carousel, CarouselSlide, SpacingStep};

fn slides() -> Vec<CarouselSlide> {
    ["First", "Second"]
        .into_iter()
        .map(|name| CarouselSlide {
            key: name.to_owned(),
            content: rsx! { span { "{name}" } },
        })
        .collect()
}

#[test]
fn defaults_to_named_region_with_named_slides_and_no_snap_or_loop() {
    let html = render_element(rsx! { Carousel { slides: slides() } });
    for attribute in [
        "role=\"region\"",
        "aria-roledescription=\"carousel\"",
        "aria-label=\"Carousel\"",
        "aria-roledescription=\"slide\"",
        "aria-label=\"Slide 1 of 2\"",
        "aria-label=\"Slide 2 of 2\"",
        "data-edge-fade=\"true\"",
        "aria-label=\"Previous slides\"",
        "aria-label=\"Next slides\"",
        "--_carousel-gap:var(--spacing-1)",
        "--_carousel-padding:0px",
    ] {
        assert!(html.contains(attribute), "missing {attribute}: {html}");
    }
    let scroller_attributes = html
        .split_once("class=\"astryx-carousel__scroller\"")
        .and_then(|(_, rest)| rest.split_once('>'))
        .map(|(attributes, _)| attributes)
        .unwrap_or_default();
    assert!(
        scroller_attributes
            .split_ascii_whitespace()
            .any(|attribute| matches!(attribute, "tabindex=-1" | "tabindex=\"-1\"")),
        "expected scroller tabindex=-1: {html}"
    );
    assert_eq!(html.matches(" hidden=true").count(), 2, "{html}");
    assert!(!html.contains("data-snap"), "{html}");
    assert!(!html.contains("data-loop"), "{html}");
}

#[test]
fn projects_spacing_steps_to_their_shared_tokens() {
    let steps = [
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
    ];
    for (step, token) in steps {
        let html = render_element(rsx! { Carousel { slides: slides(), padding: step } });
        assert!(
            html.contains(&format!("--_carousel-padding:var(--spacing-{token})")),
            "{html}"
        );
    }
    for (step, token) in steps.into_iter().take(7) {
        let html = render_element(rsx! { Carousel { slides: slides(), gap: step } });
        assert!(
            html.contains(&format!("--_carousel-gap:var(--spacing-{token})")),
            "{html}"
        );
    }
}

#[test]
fn native_snap_allows_disabling_buttons_and_edge_fades() {
    let html = render_element(rsx! {
        Carousel { slides: slides(), has_snap: true, has_buttons: false, has_edge_fade: false }
    });
    assert!(html.contains("data-snap=\"true\""), "{html}");
    assert!(!html.contains("data-edge-fade"), "{html}");
    assert!(!html.contains("<button"), "{html}");
}
