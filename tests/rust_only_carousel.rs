use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Carousel, CarouselHandle, CarouselProps, CarouselSlide, CarouselWithSnapPaging, SnapPages,
    SnapPagingOptions, SpacingStep, use_snap_paging,
};

fn slides() -> Vec<CarouselSlide> {
    vec![CarouselSlide {
        key: "first".to_owned(),
        content: rsx! { "First slide" },
    }]
}

#[component]
fn PagedCarousel() -> Element {
    let paging = use_snap_paging(SnapPagingOptions {
        pages: SnapPages::Item,
    });
    rsx! {
        CarouselWithSnapPaging {
            carousel: CarouselProps {
                label: "Pages".to_owned(),
                slides: slides(),
                gap: SpacingStep::One,
                padding: None,
                has_snap: false,
                has_buttons: true,
                has_edge_fade: true,
                previous_label: "Earlier".to_owned(),
                next_label: "Later".to_owned(),
                slide_label: None,
                class: String::new(),
            },
            has_snap: paging,
            has_loop: true,
            on_ready: move |_: CarouselHandle| -> () { panic!("SSR must not issue a mounted handle") },
        }
    }
}

#[test]
fn ssr_declares_paging_but_leaves_readiness_and_overflow_to_the_browser() {
    let html = render_element(rsx! { PagedCarousel {} });
    for attribute in [
        "aria-label=\"Pages\"",
        "aria-label=\"Earlier\"",
        "aria-label=\"Later\"",
        "tabindex=-1",
        "data-snap=\"true\"",
        "data-snap-paging=\"item\"",
        "data-loop=\"true\"",
        "data-handle=\"true\"",
    ] {
        assert!(html.contains(attribute), "missing {attribute}: {html}");
    }
    for browser_only in [
        "data-snap-paging-ready",
        "data-snap-paging-module",
        "data-overflow-start",
        "data-overflow-end",
    ] {
        assert!(
            !html.contains(browser_only),
            "unexpected {browser_only}: {html}"
        );
    }
}

#[test]
fn a_boolean_snap_prop_does_not_opt_into_paging() {
    let html = render_element(rsx! { Carousel { slides: slides(), has_snap: true } });
    assert!(html.contains("data-snap=\"true\""), "{html}");
    assert!(!html.contains("data-snap-paging"), "{html}");
}
