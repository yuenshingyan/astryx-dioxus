use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Carousel, CarouselSlide};

#[component]
fn CustomNamedCarousel() -> Element {
    // Callback props must be constructed while the SSR component runtime is active.
    rsx! {
        Carousel {
            label: "Featured articles",
            previous_label: "Earlier articles",
            next_label: "Later articles",
            slide_label: move |(index, total): (usize, usize)| format!("Article {index} of {total}"),
            slides: vec![
                CarouselSlide { key: "b".to_owned(), content: rsx! { "Second article" } },
                CarouselSlide { key: "a".to_owned(), content: rsx! { "First article" } },
            ],
        }
    }
}

#[test]
fn custom_names_preserve_carousel_and_slide_semantics() {
    let html = render_element(rsx! { CustomNamedCarousel {} });
    for attribute in [
        "role=\"region\"",
        "aria-roledescription=\"carousel\"",
        "aria-label=\"Featured articles\"",
        "aria-label=\"Earlier articles\"",
        "aria-label=\"Later articles\"",
        "aria-label=\"Article 1 of 2\"",
        "aria-label=\"Article 2 of 2\"",
    ] {
        assert!(html.contains(attribute), "missing {attribute}: {html}");
    }
    assert_eq!(html.matches("aria-roledescription=\"slide\"").count(), 2);
    let second = html
        .find("Second article")
        .expect("second article rendered");
    let first = html.find("First article").expect("first article rendered");
    assert!(second < first, "slide names follow rendered order: {html}");
    assert!(
        !html.contains("aria-live"),
        "no unsolicited slide announcements: {html}"
    );
}

#[test]
fn empty_carousel_has_a_region_but_no_numbered_slides() {
    let html = render_element(rsx! { Carousel { slides: Vec::<CarouselSlide>::new() } });
    assert!(html.contains("aria-label=\"Carousel\""), "{html}");
    assert!(html.contains("role=\"region\""), "{html}");
    assert!(!html.contains("aria-roledescription=\"slide\""), "{html}");
    assert!(!html.contains("Slide 1 of 0"), "{html}");
}
