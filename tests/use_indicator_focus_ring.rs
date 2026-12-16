use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    MergedRef, MountedRef, UseIndicatorFocusRingOptions, use_indicator_focus_ring, use_merged_refs,
};

#[path = "../examples/showcase/use_indicator_focus_ring.rs"]
mod showcase;
use showcase::UseIndicatorFocusRingExamples;

#[test]
fn options_enable_the_ring_by_default_and_only_offer_disabling() {
    assert_eq!(
        UseIndicatorFocusRingOptions::default(),
        UseIndicatorFocusRingOptions { is_disabled: false }
    );
    assert_ne!(
        UseIndicatorFocusRingOptions::default(),
        UseIndicatorFocusRingOptions { is_disabled: true }
    );
}

#[test]
fn caller_owned_ref_stays_empty_during_ssr_without_mutating_artwork() {
    fn app() -> Element {
        let target = use_hook(MountedRef::default);
        let mounted = use_merged_refs([
            Some(MergedRef::Object(target.clone())),
            None,
            None,
            None,
            None,
            None,
        ]);
        let ring =
            use_indicator_focus_ring(target.clone(), UseIndicatorFocusRingOptions::default());
        assert!(target.get().is_none());
        rsx! {
            label { r#for: "native", onfocusin: ring.focus_props.on_focus, onfocusout: ring.focus_props.on_blur,
                input { id: "native", r#type: "checkbox", aria_label: "Notifications" }
                span { onmounted: move |event| mounted(event), span { style: "border-radius:50%", "aria-hidden": "true" } }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("type=\"checkbox\""), "{html}");
    assert!(html.contains("style=\"border-radius:50%\""), "{html}");
    assert!(!html.contains("outline"), "{html}");
    assert_eq!(html.matches("aria-label=\"Notifications\"").count(), 1);
}

#[test]
fn showcase_keeps_native_label_associations_groups_and_disabled_semantics() {
    fn app() -> Element {
        rsx! { UseIndicatorFocusRingExamples {} }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("id=\"use-indicator-focus-ring-examples\""),
        "{html}"
    );
    assert_eq!(html.matches("type=\"checkbox\"").count(), 3, "{html}");
    assert_eq!(html.matches("type=\"radio\"").count(), 2, "{html}");
    for name in [
        "Receive updates",
        "Email",
        "Message",
        "Custom indicator with no ring prop",
        "Disabled control",
    ] {
        assert!(html.contains(name), "missing {name}: {html}");
    }
    for id in [
        "ring-checkbox",
        "ring-radio-a",
        "ring-radio-b",
        "ring-replacement",
        "ring-disabled",
    ] {
        assert!(
            html.contains(&format!("<label id=\"{id}-owner\" for=\"{id}-input\"")),
            "{html}"
        );
        assert_eq!(
            html.matches(&format!("id=\"{id}-input\"")).count(),
            1,
            "{html}"
        );
    }
    assert!(html.contains("id=\"ring-disabled-input\""), "{html}");
    assert_eq!(html.matches(" disabled").count(), 1, "{html}");
    assert!(html.contains("<legend>Delivery</legend>"), "{html}");
    assert!(
        !html.contains("ring-guard-input"),
        "diagnostics are opt-in: {html}"
    );
    assert!(
        !html.contains("outline-width"),
        "SSR must not paint: {html}"
    );
}
