use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    ResizableOptions, ResizableRegion, ResizeCollapseControl, ResizeHandleWithOptions,
    UseResizableSingleConfig, use_resizable, use_resizable_single,
};

#[component]
fn SingleProbe(control: ResizeCollapseControl, count: Rc<Cell<usize>>) -> Element {
    let sizes = count.clone();
    let changes = count.clone();
    let config = UseResizableSingleConfig::new(ResizableOptions {
        collapsible: true,
        ..ResizableOptions::default()
    })
    .with_auto_save_id("ssr-does-not-load-browser-storage")
    .with_collapse_control(control)
    .with_on_size_change(EventHandler::new(move |_| sizes.set(sizes.get() + 1)))
    .with_on_collapse_change(EventHandler::new(move |_| changes.set(changes.get() + 1)));
    let region = use_resizable_single(config);
    rsx! { ResizeHandleWithOptions { resizable: region, label: "Configured region" } }
}

#[test]
fn uncontrolled_initial_collapse_is_server_safe_without_callbacks() {
    let count = Rc::new(Cell::new(0));
    let html = render_element(rsx! { SingleProbe {
        control: ResizeCollapseControl::Uncontrolled { default_is_collapsed: true }, count: count.clone()
    } });
    assert!(html.contains("aria-valuetext=\"Collapsed\""), "{html}");
    assert_eq!(count.get(), 0);
}

#[test]
fn controlled_initial_state_wins_without_emitting_a_request() {
    let count = Rc::new(Cell::new(0));
    let html = render_element(rsx! { SingleProbe {
        control: ResizeCollapseControl::controlled(false), count: count.clone()
    } });
    assert!(html.contains("aria-valuenow=\"250\""), "{html}");
    assert!(!html.contains("aria-valuetext=\"Collapsed\""), "{html}");
    assert_eq!(count.get(), 0);
}

#[test]
fn legacy_options_and_region_copy_contract_are_unchanged() {
    fn require_copy<T: Copy>() {}
    require_copy::<ResizableRegion>();
    #[component]
    fn LegacyProbe() -> Element {
        let region = use_resizable(ResizableOptions::default());
        let same_region = region;
        rsx! { output { "{same_region.size()}" } }
    }
    assert!(render_element(rsx! { LegacyProbe {} }).contains(">250<"));
}
