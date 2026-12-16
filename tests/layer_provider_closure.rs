use std::cell::RefCell;

use dioxus::prelude::*;

use astryx_dioxus::{
    LayerInset, LayerProvider, Popover, PopoverTriggerRenderProps, ShowToastFn, ToastInset,
    ToastOptions, ToastPosition, ToastViewport, use_toast,
};

thread_local! {
    static SHOW: RefCell<Option<ShowToastFn>> = const { RefCell::new(None) };
}

#[component]
fn Application() -> Element {
    SHOW.set(use_toast());
    rsx! { main { id: "application", "Application subtree" } }
}

fn enqueue(dom: &mut VirtualDom, count: usize) -> String {
    let show = SHOW.take().expect("test host supplies use_toast");
    for index in 0..count {
        show(ToastOptions {
            is_auto_hide: Some(false),
            ..ToastOptions::new(rsx! { "Notice {index}" })
        });
    }
    dom.render_immediate_to_vec();
    dioxus_ssr::render(dom)
}

fn default_provider() -> Element {
    rsx! { LayerProvider { LayerProvider { Application {} } } }
}

#[test]
fn default_provider_has_no_empty_viewport_and_keeps_children_outside_one_nested_host() {
    let mut dom = VirtualDom::new(default_provider);
    dom.rebuild_in_place();
    let initial = dioxus_ssr::render(&dom);
    assert!(initial.contains("<main id=\"application\">Application subtree</main>"));
    assert!(!initial.contains("astryx-toast-viewport"));

    let html = enqueue(&mut dom, 7);
    assert_eq!(html.matches("class=\"astryx-toast-viewport\"").count(), 1);
    assert_eq!(
        html.matches("class=\"astryx-toast-viewport__row\"").count(),
        5
    );
    assert!(html.contains("data-position=\"bottom-end\""));
    assert!(!html.contains("Notice 0"));
    assert!(!html.contains("Notice 1"));
    for index in 2..7 {
        assert!(html.contains(&format!("Notice {index}")));
    }
    assert!(html.find("</main>").unwrap() < html.find("astryx-toast-viewport").unwrap());
    assert!(!html.contains("--_astryx-layer-inset-"));
}

#[component]
fn NestedInsetFixture() -> Element {
    rsx! {
        LayerProvider { inset: LayerInset { block_end: Some(56.into()), ..LayerInset::default() },
            Popover { label: "Root layer", content: rsx! { "Root" } }
            LayerProvider { inset: LayerInset { block_end: Some(120.into()), ..LayerInset::default() },
                LayerProbe {}
                LayerProvider { Application {} }
            }
            Popover { label: "Sibling layer", content: rsx! { "Sibling" } }
        }
    }
}

#[test]
fn nested_inset_changes_only_subtree_layers_and_keeps_one_root_owned_toast_viewport() {
    let mut dom = VirtualDom::new(NestedInsetFixture);
    dom.rebuild_in_place();
    let html = enqueue(&mut dom, 7);
    let root_edge = "--_astryx-layer-inset-block-end:56px;";
    let nested_edge = "--_astryx-layer-inset-block-end:120px;";
    let nested = tag_with(&html, "aria-label=\"Reserved layer\"");
    assert!(nested.contains(nested_edge));
    assert!(!nested.contains(root_edge));
    for marker in [
        "aria-label=\"Root layer\"",
        "aria-label=\"Sibling layer\"",
        "class=\"astryx-toast-viewport\"",
    ] {
        let tag = tag_with(&html, marker);
        assert!(tag.contains(root_edge), "{tag}");
        assert!(!tag.contains(nested_edge), "{tag}");
    }
    // Enqueue from below both nested providers: they must share the root queue.
    assert_eq!(html.matches("class=\"astryx-toast-viewport\"").count(), 1);
    assert_eq!(
        html.matches("class=\"astryx-toast-viewport__row\"").count(),
        5
    );
    assert!(html.contains("data-position=\"bottom-end\""));
    for index in 0..7 {
        assert_eq!(html.contains(&format!("Notice {index}")), index >= 2);
    }
    assert!(html.find("</main>").unwrap() < html.find("astryx-toast-viewport").unwrap());
}

#[component]
fn ConfiguredViewport(position: ToastPosition, count: usize) -> Element {
    rsx! { ToastViewport { position, max_visible: count, Application {} } }
}

#[test]
fn explicit_viewport_supports_four_positions_and_nondefault_counts() {
    // This verifies the existing viewport API, not the absent provider toast prop.
    for (position, name) in [
        (ToastPosition::TopEnd, "top-end"),
        (ToastPosition::TopStart, "top-start"),
        (ToastPosition::BottomEnd, "bottom-end"),
        (ToastPosition::BottomStart, "bottom-start"),
    ] {
        for count in [1, 3, 8, 0] {
            let mut dom = VirtualDom::new_with_props(
                ConfiguredViewport,
                ConfiguredViewportProps { position, count },
            );
            dom.rebuild_in_place();
            let html = enqueue(&mut dom, 9);
            let visible = if count == 0 { 9 } else { count };
            assert!(html.contains(&format!("data-position=\"{name}\"")));
            assert_eq!(
                html.matches("class=\"astryx-toast-viewport__row\"").count(),
                visible
            );
            for index in 0..9 {
                assert_eq!(
                    html.contains(&format!("Notice {index}")),
                    index >= 9 - visible
                );
            }
        }
    }
}

#[component]
fn LayerProbe() -> Element {
    rsx! {
        Popover { label: "Reserved layer",
            trigger: |props: PopoverTriggerRenderProps| rsx! { button { id: props.anchor_id, "Open" } },
            content: rsx! { "Layer content" },
        }
    }
}

#[component]
fn EdgeFixture(toast_inset: ToastInset) -> Element {
    rsx! {
        LayerProvider { inset: LayerInset {
            block_start: Some(56.into()),
            block_end: Some("2rem".into()),
            inline_start: Some("3vw".into()),
            inline_end: Some(24.into()),
        },
            LayerProbe {}
            ToastViewport { inset: toast_inset, Application {} }
        }
    }
}

fn tag_with<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split('>')
        .find(|tag| tag.contains(marker))
        .expect("rendered test tag")
}

#[test]
fn provider_forwards_all_numeric_and_css_edges_to_layers_and_toasts() {
    let mut dom = VirtualDom::new_with_props(
        EdgeFixture,
        EdgeFixtureProps {
            toast_inset: ToastInset::default(),
        },
    );
    dom.rebuild_in_place();
    let html = enqueue(&mut dom, 1);
    for tag in [
        tag_with(&html, "aria-label=\"Reserved layer\""),
        tag_with(&html, "class=\"astryx-toast-viewport\""),
    ] {
        for edge in [
            "block-start:56px;",
            "block-end:2rem;",
            "inline-start:3vw;",
            "inline-end:24px;",
        ] {
            assert!(
                tag.contains(&format!("--_astryx-layer-inset-{edge}")),
                "{tag}"
            );
        }
    }
}

fn resolved_edge<'a>(tag: &'a str, edge: &str) -> Option<&'a str> {
    let style = tag.split_once("style=\"")?.1.split('"').next()?;
    let property = format!("--_astryx-layer-inset-{edge}:");
    style
        .rsplit(';')
        .find_map(|declaration| declaration.strip_prefix(&property))
}

#[test]
fn explicit_zero_toast_override_replaces_only_its_edge() {
    for (inset, edge) in [
        (
            ToastInset {
                top: Some(0),
                ..ToastInset::default()
            },
            "block-start",
        ),
        (
            ToastInset {
                bottom: Some(0),
                ..ToastInset::default()
            },
            "block-end",
        ),
        (
            ToastInset {
                start: Some(0),
                ..ToastInset::default()
            },
            "inline-start",
        ),
        (
            ToastInset {
                end: Some(0),
                ..ToastInset::default()
            },
            "inline-end",
        ),
    ] {
        let mut dom =
            VirtualDom::new_with_props(EdgeFixture, EdgeFixtureProps { toast_inset: inset });
        dom.rebuild_in_place();
        let html = enqueue(&mut dom, 1);
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        let layer = tag_with(&html, "aria-label=\"Reserved layer\"");
        for (provider_edge, value) in [
            ("block-start", "56px"),
            ("block-end", "2rem"),
            ("inline-start", "3vw"),
            ("inline-end", "24px"),
        ] {
            assert_eq!(
                resolved_edge(viewport, provider_edge),
                Some(if provider_edge == edge { "0px" } else { value }),
                "{viewport}"
            );
            assert_eq!(resolved_edge(layer, provider_edge), Some(value), "{layer}");
        }
    }
}

#[test]
fn nonzero_toast_override_wins_only_its_edge_and_leaves_layer_unchanged() {
    for (inset, edge, value) in [
        (
            ToastInset {
                top: Some(11),
                ..ToastInset::default()
            },
            "block-start",
            "11px",
        ),
        (
            ToastInset {
                bottom: Some(12),
                ..ToastInset::default()
            },
            "block-end",
            "12px",
        ),
        (
            ToastInset {
                start: Some(13),
                ..ToastInset::default()
            },
            "inline-start",
            "13px",
        ),
        (
            ToastInset {
                end: Some(14),
                ..ToastInset::default()
            },
            "inline-end",
            "14px",
        ),
    ] {
        let mut dom =
            VirtualDom::new_with_props(EdgeFixture, EdgeFixtureProps { toast_inset: inset });
        dom.rebuild_in_place();
        let html = enqueue(&mut dom, 1);
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        let layer = tag_with(&html, "aria-label=\"Reserved layer\"");
        let override_declaration = format!("--_astryx-layer-inset-{edge}:{value};");
        assert!(!layer.contains(&override_declaration));
        // CSS resolves repeated declarations by taking the last value.
        assert_eq!(viewport.matches(&override_declaration).count(), 1);
        assert!(viewport.contains(&format!("{override_declaration}\"")));
        for (provider_edge, provider_value) in [
            ("block-start", "56px"),
            ("block-end", "2rem"),
            ("inline-start", "3vw"),
            ("inline-end", "24px"),
        ] {
            let declaration = format!("--_astryx-layer-inset-{provider_edge}:{provider_value};");
            assert!(layer.contains(&declaration));
            assert!(viewport.contains(&declaration));
            if provider_edge != edge {
                let property = format!("--_astryx-layer-inset-{provider_edge}:");
                assert_eq!(viewport.matches(&property).count(), 1);
            }
        }
    }
}
