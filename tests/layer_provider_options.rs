use std::cell::{Cell, RefCell};

use dioxus::core::consume_context_from_scope;
use dioxus::prelude::*;

use astryx_dioxus::{
    LayerInset, LayerProvider, LayerProviderProps, LayerProviderWithOptions, LayerToastConfig,
    Popover, ShowToastFn, ToastInset, ToastOptions, ToastPosition, use_toast,
};

thread_local! {
    static SHOW: RefCell<Vec<ShowToastFn>> = const { RefCell::new(Vec::new()) };
    static MOUNTS: Cell<usize> = const { Cell::new(0) };
}

#[component]
fn CaptureToast() -> Element {
    use_hook(|| MOUNTS.set(MOUNTS.get() + 1));
    if let Some(show) = use_toast() {
        SHOW.with_borrow_mut(|callbacks| callbacks.push(show));
    }
    rsx! { main { "Application subtree" } }
}

#[component]
fn InsetProbe(label: String) -> Element {
    rsx! { Popover { label, content: rsx! { "Layer content" } } }
}

fn panel_tag<'a>(html: &'a str, label: &str) -> &'a str {
    tag_with(html, &format!("aria-label=\"{label}\""))
}

fn tag_with<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split('>')
        .find(|tag| tag.contains(marker))
        .expect("rendered test tag")
}

fn edge_value<'a>(tag: &'a str, edge: &str) -> Option<&'a str> {
    let style = tag.split_once("style=\"")?.1.split('"').next()?;
    let property = format!("--_astryx-layer-inset-{edge}:");
    style
        .rsplit(';')
        .find_map(|declaration| declaration.strip_prefix(&property))
}

fn toast_case(config: Option<(ToastPosition, usize)>) -> Element {
    let Some((position, max_visible)) = config else {
        return rsx! { LayerProvider { CaptureToast {} } };
    };
    rsx! {
        LayerProviderWithOptions {
            inset: LayerInset {
                block_start: Some(40.into()), block_end: Some(56.into()),
                inline_start: Some(20.into()), inline_end: Some("2rem".into()),
            },
            toast: (position, max_visible, ToastInset { top: Some(13), start: Some(9), ..ToastInset::default() }),
            CaptureToast {}
            InsetProbe { label: "Outer layer" }
            LayerProviderWithOptions {
                inset: LayerInset { block_end: Some(80.into()), ..LayerInset::default() },
                toast: (ToastPosition::BottomStart, 1_usize, ToastInset { end: Some(99), ..ToastInset::default() }),
                CaptureToast {}
                InsetProbe { label: "Nested layer" }
            }
        }
    }
}

// Recovered from e4af6ede, using the additive component instead of adding a
// field to the existing public LayerProviderProps struct.
#[test]
fn only_the_outer_provider_configures_the_lazy_toast_viewport() {
    for (config, placement, visible) in [
        (None, "bottom-end", 5),
        (Some((ToastPosition::TopStart, 7)), "top-start", 7),
        (Some((ToastPosition::TopEnd, 3)), "top-end", 3),
        (Some((ToastPosition::BottomStart, 2)), "bottom-start", 2),
        (Some((ToastPosition::BottomEnd, 0)), "bottom-end", 9),
        (
            Some((ToastPosition::BottomEnd, usize::MAX)),
            "bottom-end",
            9,
        ),
    ] {
        SHOW.take();
        let mut dom = VirtualDom::new_with_props(toast_case, config);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.starts_with("<main>Application subtree</main>"),
            "{html}"
        );
        assert!(!html.contains("astryx-toast-viewport"));
        let callbacks = SHOW.take();
        assert_eq!(callbacks.len(), if config.is_some() { 2 } else { 1 });
        for number in 0..9 {
            callbacks[number % callbacks.len()](ToastOptions::new(rsx! { "Toast {number}" }));
        }
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches("class=\"astryx-toast-viewport\"").count(), 1);
        assert_eq!(
            html.matches("class=\"astryx-toast-viewport__row\"").count(),
            visible
        );
        assert!(html.contains("Toast 8"));
        assert!(html.contains("aria-label=\"Notifications\""));
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        assert!(
            viewport.contains(&format!("data-position=\"{placement}\"")),
            "{viewport}"
        );
        if config.is_some() {
            for (edge, expected) in [
                ("block-start", "13px"),
                ("block-end", "56px"),
                ("inline-start", "9px"),
                ("inline-end", "2rem"),
            ] {
                assert_eq!(edge_value(viewport, edge), Some(expected), "{viewport}");
            }
            let outer = panel_tag(&html, "Outer layer");
            assert!(outer.contains("--_astryx-layer-inset-block-start:40px;"));
            assert!(outer.contains("--_astryx-layer-inset-inline-start:20px;"));
            let nested = panel_tag(&html, "Nested layer");
            assert!(nested.contains("--_astryx-layer-inset-block-end:80px;"));
            assert!(!nested.contains("--_astryx-layer-inset-block-start:"));
            assert!(!nested.contains("--_astryx-layer-inset-inline-start:"));
        }
    }
}

#[component]
fn DefaultOptionsProvider() -> Element {
    rsx! { LayerProviderWithOptions { CaptureToast {} } }
}

#[component]
fn OriginalProviderWithConfiguredChild() -> Element {
    rsx! {
        LayerProvider {
            LayerProviderWithOptions {
                toast: (ToastPosition::TopStart, 1_usize, ToastInset { end: Some(99), ..ToastInset::default() }),
                CaptureToast {}
            }
        }
    }
}

#[test]
fn configured_defaults_and_original_root_both_keep_five_default_toasts() {
    for root in [DefaultOptionsProvider, OriginalProviderWithConfiguredChild] {
        SHOW.take();
        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
        assert!(!dioxus_ssr::render(&dom).contains("astryx-toast-viewport"));
        let callbacks = SHOW.take();
        assert_eq!(callbacks.len(), 1);
        for index in 0..7 {
            callbacks[0](ToastOptions::new(rsx! { "Default {index}" }));
        }
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches("class=\"astryx-toast-viewport\"").count(), 1);
        assert_eq!(
            html.matches("class=\"astryx-toast-viewport__row\"").count(),
            5
        );
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        assert!(viewport.contains("data-position=\"bottom-end\""));
        assert!(!viewport.contains("--_astryx-layer-inset-"));
        for index in 0..7 {
            assert_eq!(html.contains(&format!("Default {index}")), index >= 2);
        }
    }
}

#[component]
fn ReactiveProvider() -> Element {
    let config = use_context_provider(|| {
        Signal::new(LayerToastConfig {
            position: ToastPosition::TopEnd,
            max_visible: 3,
            ..LayerToastConfig::default()
        })
    });
    rsx! {
        LayerProviderWithOptions {
            toast: config(),
            inset: LayerInset { block_end: Some(56.into()), ..LayerInset::default() },
            CaptureToast {}
            InsetProbe { label: "Stable layer" }
            LayerProviderWithOptions {
                toast: (ToastPosition::TopStart, 1_usize, ToastInset::default()),
                InsetProbe { label: "Nested stable layer" }
            }
        }
    }
}

#[test]
fn reactive_config_keeps_the_queue_and_application_scope() {
    SHOW.take();
    MOUNTS.set(0);
    let mut dom = VirtualDom::new(ReactiveProvider);
    dom.rebuild_in_place();
    let show = SHOW.take().pop().expect("provider queue");
    for index in 0..7 {
        show(ToastOptions::new(rsx! { "Retained {index}" }));
    }
    dom.render_immediate_to_vec();
    let mut config = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<LayerToastConfig>>(ScopeId::APP).expect("test settings")
    });
    for (position, count, bottom, expected_edge, expected_visible) in [
        (ToastPosition::BottomStart, 5, Some(0), "0px", 5),
        (ToastPosition::TopStart, 0, Some(19), "19px", 7),
        (ToastPosition::BottomEnd, 2, None, "56px", 2),
    ] {
        dom.in_runtime(|| {
            config.set(LayerToastConfig {
                position,
                max_visible: count,
                inset: ToastInset {
                    bottom,
                    ..ToastInset::default()
                },
            })
        });
        for _ in 0..3 {
            dom.render_immediate_to_vec();
        }
        let html = dioxus_ssr::render(&dom);
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        let expected_position = match position {
            ToastPosition::BottomStart => "bottom-start",
            ToastPosition::TopStart => "top-start",
            ToastPosition::BottomEnd => "bottom-end",
            ToastPosition::TopEnd => "top-end",
        };
        assert!(viewport.contains(&format!("data-position=\"{expected_position}\"")));
        assert_eq!(edge_value(viewport, "block-end"), Some(expected_edge));
        assert_eq!(html.matches("class=\"astryx-toast-viewport\"").count(), 1);
        assert_eq!(
            html.matches("class=\"astryx-toast-viewport__row\"").count(),
            expected_visible
        );
        assert!(html.contains("Retained 6"));
        assert_eq!(
            edge_value(panel_tag(&html, "Stable layer"), "block-end"),
            Some("56px")
        );
        assert_eq!(
            MOUNTS.get(),
            1,
            "configuration must not remount application children"
        );
    }
}

#[component]
fn NumericInsets(inset: ToastInset) -> Element {
    rsx! {
        LayerProviderWithOptions { toast: LayerToastConfig { inset, ..LayerToastConfig::default() },
            CaptureToast {}
        }
    }
}

#[test]
fn negative_and_extreme_insets_preserve_the_existing_signed_pixel_contract() {
    for value in [-1, i32::MIN, i32::MAX] {
        SHOW.take();
        let mut dom = VirtualDom::new_with_props(
            NumericInsets,
            NumericInsetsProps {
                inset: ToastInset {
                    top: Some(value),
                    bottom: Some(value),
                    start: Some(value),
                    end: Some(value),
                },
            },
        );
        dom.rebuild_in_place();
        SHOW.take()[0](ToastOptions::new(rsx! { "Signed offset" }));
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        let expected = format!("{value}px");
        for edge in ["block-start", "block-end", "inline-start", "inline-end"] {
            assert_eq!(edge_value(viewport, edge), Some(expected.as_str()));
        }
    }
}

type NestedSettings = (LayerToastConfig, Option<LayerInset>);

#[component]
fn ReactiveNestedProvider() -> Element {
    let state =
        use_context_provider(|| Signal::new((LayerToastConfig::default(), None::<LayerInset>)));
    let (toast, inset) = state();
    rsx! {
        LayerProviderWithOptions {
            inset: LayerInset { block_end: Some(56.into()), ..LayerInset::default() },
            toast: (ToastPosition::TopEnd, 3_usize, ToastInset::default()),
            LayerProviderWithOptions { toast, inset,
                CaptureToast {}
                InsetProbe { label: "Reactive nested layer" }
            }
        }
    }
}

#[test]
fn nested_config_updates_never_change_the_root_host() {
    SHOW.take();
    let mut dom = VirtualDom::new(ReactiveNestedProvider);
    dom.rebuild_in_place();
    let show = SHOW.take().pop().expect("shared root queue");
    for index in 0..5 {
        show(ToastOptions::new(rsx! { "Nested {index}" }));
    }
    dom.render_immediate_to_vec();
    let mut state = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<NestedSettings>>(ScopeId::APP)
            .expect("test nested settings")
    });
    for (inset, expected) in [
        (
            Some(LayerInset {
                block_end: Some(80.into()),
                ..LayerInset::default()
            }),
            Some("80px"),
        ),
        (Some(LayerInset::default()), None),
        (None, Some("56px")),
    ] {
        dom.in_runtime(|| {
            state.set((
                LayerToastConfig {
                    position: ToastPosition::BottomStart,
                    max_visible: 1,
                    inset: ToastInset {
                        end: Some(99),
                        ..ToastInset::default()
                    },
                },
                inset,
            ))
        });
        for _ in 0..3 {
            dom.render_immediate_to_vec();
        }
        let html = dioxus_ssr::render(&dom);
        let viewport = tag_with(&html, "class=\"astryx-toast-viewport\"");
        assert!(viewport.contains("data-position=\"top-end\""));
        assert_eq!(html.matches("class=\"astryx-toast-viewport\"").count(), 1);
        assert_eq!(
            html.matches("class=\"astryx-toast-viewport__row\"").count(),
            3
        );
        assert_eq!(edge_value(viewport, "block-end"), Some("56px"));
        assert_eq!(edge_value(viewport, "inline-end"), None);
        assert_eq!(
            edge_value(panel_tag(&html, "Reactive nested layer"), "block-end"),
            expected
        );
    }
}

#[test]
fn default_configuration_and_original_props_shape_remain_compatible() {
    let config = LayerToastConfig::default();
    assert_eq!(config.position, ToastPosition::BottomEnd);
    assert_eq!(config.max_visible, 5);
    assert_eq!(config.inset, ToastInset::default());
    // This literal must still compile with exactly the original two fields.
    let props = LayerProviderProps {
        children: rsx! { "Application" },
        inset: None,
    };
    assert!(props.inset.is_none());
}
