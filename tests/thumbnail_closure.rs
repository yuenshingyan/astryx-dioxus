use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Thumbnail, ThumbnailRemoveVisibility};

fn render_app<P: Clone + 'static>(app: fn(P) -> Element, props: P) -> String {
    // Callback props must be created while the component's runtime is active.
    let mut dom = VirtualDom::new_with_props(app, props);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn default_flags_match_explicit_false_with_both_actions() {
    let default = render_app(
        |()| {
            rsx! { Thumbnail {
                label: "Receipt", on_click: |_| {}, on_remove: |_| {},
            } }
        },
        (),
    );
    let explicit = render_app(
        |()| {
            rsx! { Thumbnail {
                label: "Receipt", is_loading: false, is_disabled: false,
                on_click: |_| {}, on_remove: |_| {},
            } }
        },
        (),
    );
    for html in [default, explicit] {
        assert_eq!(html.matches("<button").count(), 2, "{html}");
        assert!(html.contains("data-reveal=\"hover\""), "{html}");
        assert!(html.contains("astryx-thumbnail__placeholder"), "{html}");
        for absent in [
            "aria-disabled=",
            "data-disabled=",
            "astryx-skeleton",
            "astryx-thumbnail__upload",
        ] {
            assert!(!html.contains(absent), "{html}");
        }
    }
}

#[test]
fn loading_and_disabled_are_independent_for_each_source_state() {
    for has_src in [false, true] {
        for is_loading in [false, true] {
            for is_disabled in [false, true] {
                let html = render_app(
                    |(has_src, is_loading, is_disabled): (bool, bool, bool)| {
                        rsx! { Thumbnail {
                            src: has_src.then(|| "/image.png".to_owned()), label: "Receipt",
                            is_loading, is_disabled, on_click: |_| {}, on_remove: |_| {},
                        } }
                    },
                    (has_src, is_loading, is_disabled),
                );
                assert_eq!(html.matches("<button").count(), 2, "{html}");
                assert_eq!(
                    html.matches("aria-disabled=\"true\"").count(),
                    usize::from(is_disabled || is_loading) + usize::from(is_disabled),
                    "{html}"
                );
                assert_eq!(
                    html.contains("data-disabled=\"true\""),
                    is_disabled,
                    "{html}"
                );
                assert_eq!(html.contains("<img"), has_src, "{html}");
                assert_eq!(
                    html.contains("astryx-skeleton"),
                    is_loading && !has_src,
                    "{html}"
                );
                assert_eq!(
                    html.contains("astryx-thumbnail__upload"),
                    is_loading && has_src,
                    "{html}"
                );
                assert_eq!(
                    html.contains("astryx-thumbnail__placeholder"),
                    !is_loading && !has_src,
                    "{html}"
                );
            }
        }
    }
}

#[test]
fn neither_remove_mode_creates_an_action_without_a_callback() {
    for show_remove_on in [
        ThumbnailRemoveVisibility::Hover,
        ThumbnailRemoveVisibility::Always,
    ] {
        let html = render_app(
            |show_remove_on| rsx! { Thumbnail { show_remove_on } },
            show_remove_on,
        );
        for absent in [
            "<button",
            "astryx-thumbnail__remove",
            "data-reveal",
            "data-pressable-container",
        ] {
            assert!(!html.contains(absent), "{html}");
        }
    }
}

#[test]
fn alt_only_names_actions_and_keeps_image_content_exposed() {
    let html = render_app(
        |()| {
            rsx! { Thumbnail {
                src: "/image.png", alt: "Snowy mountain peaks", on_click: |_| {}, on_remove: |_| {},
            } }
        },
        (),
    );
    for expected in [
        "aria-label=\"Snowy mountain peaks\"",
        "aria-label=\"Open Snowy mountain peaks\"",
        "aria-label=\"Remove Snowy mountain peaks\"",
        "alt=\"Snowy mountain peaks\"",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    let image = html
        .split_once("<img")
        .unwrap()
        .1
        .split('>')
        .next()
        .unwrap();
    assert!(
        !image.contains("aria-hidden") && !image.contains("role="),
        "{html}"
    );
}
