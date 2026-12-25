use dioxus::core::consume_context_from_scope;
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    Carousel, CarouselProps, CarouselSlide, CarouselWithSnapPaging, SnapPages, SnapPagingOptions,
    SpacingStep, use_snap_paging,
};

fn slides() -> Vec<CarouselSlide> {
    vec![CarouselSlide {
        key: "welcome".to_owned(),
        content: rsx! { "Welcome" },
    }]
}

fn props() -> CarouselProps {
    CarouselProps {
        label: "Onboarding".to_owned(),
        slides: slides(),
        gap: SpacingStep::One,
        padding: None,
        has_snap: false,
        has_buttons: false,
        has_edge_fade: false,
        previous_label: "Previous".to_owned(),
        next_label: "Next".to_owned(),
        slide_label: None,
        class: String::new(),
    }
}

#[derive(Clone, Copy)]
struct Fixture {
    pages: Signal<SnapPages>,
    should_replace: Signal<bool>,
}

fn app() -> Element {
    let fixture = use_context_provider(|| Fixture {
        pages: Signal::new(SnapPagingOptions::default().pages),
        should_replace: Signal::new(false),
    });
    let first = use_snap_paging(SnapPagingOptions {
        pages: (fixture.pages)(),
    });
    let second = use_snap_paging(SnapPagingOptions {
        pages: SnapPages::Item,
    });
    let initial = use_hook(|| first);
    let is_stable = first == initial && first != second;
    let selected = if (fixture.should_replace)() {
        second
    } else {
        first
    };
    rsx! {
        output { "{is_stable}" }
        CarouselWithSnapPaging { carousel: props(), has_snap: selected }
    }
}

#[test]
fn keeps_the_first_capability_and_applies_its_live_option() {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let mut fixture: Fixture = dom
        .in_runtime(|| consume_context_from_scope(ScopeId::APP))
        .unwrap();
    let initial = render(&dom);
    assert!(initial.contains("data-snap=\"true\""), "{initial}");
    assert!(initial.contains("data-snap-paging=\"view\""), "{initial}");
    assert!(!initial.contains("data-snap-paging-module="), "{initial}");

    dom.in_runtime(|| fixture.should_replace.set(true));
    dom.render_immediate_to_vec();
    let retained = render(&dom);
    assert!(retained.contains("data-snap-paging=\"view\""), "{retained}");
    assert!(retained.contains("<output>true</output>"), "{retained}");

    dom.in_runtime(|| fixture.pages.set(SnapPages::Item));
    dom.render_immediate_to_vec();
    dom.render_immediate_to_vec();
    let updated = render(&dom);
    assert!(updated.contains("data-snap-paging=\"item\""), "{updated}");
    assert!(updated.contains("<output>true</output>"), "{updated}");
}

#[test]
fn ordinary_carousels_do_not_render_a_paging_asset() {
    let unsnapped = render_element(rsx! { Carousel { slides: slides() } });
    assert!(!unsnapped.contains("data-snap"), "{unsnapped}");

    let native_snap = render_element(rsx! { Carousel { slides: slides(), has_snap: true } });
    assert!(native_snap.contains("data-snap=\"true\""), "{native_snap}");
    assert!(!native_snap.contains("data-snap-paging"), "{native_snap}");
}
