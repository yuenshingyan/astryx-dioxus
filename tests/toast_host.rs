use std::cell::{Cell, RefCell};
use std::rc::Rc;

use astryx_dioxus::{
    LayerInset, LayerProvider, ShowToastFn, SizeValue, ToastCollisionBehavior,
    ToastContentRenderProps, ToastDismissReason, ToastInset, ToastOptions, ToastPosition,
    ToastType, ToastViewport, use_toast,
};
use dioxus::prelude::*;

thread_local! {
    static SHOW: RefCell<Option<ShowToastFn>> = const { RefCell::new(None) };
}

#[component]
fn Capture() -> Element {
    SHOW.set(use_toast());
    rsx! { main { "Application content" } }
}

fn viewport() -> Element {
    rsx! {
        LayerProvider { inset: LayerInset { block_end: Some(SizeValue::Pixels(52.0)), ..LayerInset::default() },
            ToastViewport { position: ToastPosition::BottomStart, max_visible: 2,
                inset: ToastInset { start: Some(24), ..ToastInset::default() }, label: "Job notifications",
                Capture {}
            }
        }
    }
}

fn options(body: &'static str) -> ToastOptions {
    ToastOptions::new(rsx! { "{body}" })
}

fn render(dom: &mut VirtualDom) -> String {
    dom.render_immediate_to_vec();
    dioxus_ssr::render(dom)
}

#[test]
fn queue_overwrites_in_place_and_resurfaces_hidden_entries() {
    let mut dom = VirtualDom::new(viewport);
    dom.rebuild_in_place();
    assert!(!dioxus_ssr::render(&dom).contains("astryx-toast-viewport"));
    let show = SHOW.take().expect("viewport provides show");
    let oldest = show(options("Oldest"));
    let stale = show(ToastOptions {
        unique_id: Some("job".into()),
        ..options("Original")
    });
    let newest = show(ToastOptions {
        r#type: ToastType::Error,
        ..options("Newest")
    });
    let ignored = show(ToastOptions {
        unique_id: Some("job".into()),
        collision_behavior: ToastCollisionBehavior::Ignore,
        ..options("Ignored")
    });
    ignored();
    let replacement = show(ToastOptions {
        unique_id: Some("job".into()),
        ..options("Replacement")
    });
    stale();
    let html = render(&mut dom);
    assert!(!html.contains("Oldest"));
    assert!(!html.contains("Original"));
    assert!(!html.contains("Ignored"));
    assert!(html.find("Replacement").unwrap() < html.find("Newest").unwrap());
    assert!(html.contains("aria-label=\"Job notifications\""));
    assert!(html.contains("data-position=\"bottom-start\""));
    assert!(html.contains("--_astryx-layer-inset-block-end:52px"));
    assert!(html.contains("--_astryx-layer-inset-inline-start:24px"));
    assert_eq!(html.matches("data-duration=\"5000\"").count(), 1);
    // The viewport owns announcements; the dismiss Button's loading status is independent.
    for tag in html
        .split('<')
        .filter_map(|fragment| fragment.split_once('>').map(|(tag, _)| tag))
        .filter(|tag| !tag.contains("class=\"astryx-button__status\""))
    {
        for attribute in ["role=\"alert\"", "role=\"status\"", "aria-live="] {
            assert!(
                !tag.contains(attribute),
                "unexpected {attribute} on <{tag}>"
            );
        }
    }
    replacement();
    let html = render(&mut dom);
    assert!(html.contains("Oldest"));
    assert!(!html.contains("Replacement"));
    oldest();
    newest();
    assert!(!render(&mut dom).contains("role=\"region\""));
}

#[test]
fn hosted_toasts_allow_timed_errors_and_persistent_info() {
    let mut dom = VirtualDom::new(viewport);
    dom.rebuild_in_place();
    let show = SHOW.take().expect("viewport provides show");
    show(ToastOptions {
        is_auto_hide: Some(false),
        ..options("Persistent info")
    });
    show(ToastOptions {
        r#type: ToastType::Error,
        is_auto_hide: Some(true),
        auto_hide_duration: Some(1400),
        ..options("Timed error")
    });
    let html = render(&mut dom);
    let mut rows = html.split("class=\"astryx-toast-viewport__row\"");
    let info = rows.find(|row| row.contains("Persistent info")).unwrap();
    let error = rows.find(|row| row.contains("Timed error")).unwrap();
    assert!(info.contains("data-type=\"info\""));
    assert!(!info.contains("data-duration="));
    assert!(error.contains("data-type=\"error\""));
    assert!(error.contains("data-duration=\"1400\""));
}

fn default_host() -> Element {
    rsx! { LayerProvider { LayerProvider { Capture {} } } }
}

#[test]
fn nested_layer_provider_uses_one_host_and_custom_content_gets_resolved_settings() {
    let mut dom = VirtualDom::new(default_host);
    dom.rebuild_in_place();
    let show = SHOW.take().expect("layer provider supplies the host");
    let calls = Rc::new(Cell::new(0));
    let record_calls = calls.clone();
    let (dismiss, removed_before_render) = {
        let render_content = Rc::new(|props: ToastContentRenderProps| {
            assert_eq!(props.r#type, ToastType::Error);
            assert!(!props.is_auto_hide);
            assert_eq!(props.auto_hide_duration, 5000);
            rsx! { article { {props.body} {props.end_content} } }
        });
        let dismiss = show(ToastOptions {
            r#type: ToastType::Error,
            render_content: Some(render_content),
            end_content: Some(rsx! { "Tail" }),
            ..options("Custom layout")
        });
        let removed_before_render = show(ToastOptions {
            on_hide: Some(Rc::new(move |reason| {
                assert_eq!(reason, ToastDismissReason::Manual);
                record_calls.set(record_calls.get() + 1);
            })),
            ..options("Dismissed before mount")
        });
        (dismiss, removed_before_render)
    };
    removed_before_render();
    removed_before_render();
    assert_eq!(calls.get(), 1);
    let html = render(&mut dom);
    assert_eq!(html.matches("role=\"region\"").count(), 1);
    assert!(html.contains("<article>Custom layoutTail</article>"));
    assert!(!html.contains("aria-label=\"Dismiss\""));
    assert!(!html.contains("Dismissed before mount"));
    dismiss();
    assert!(!render(&mut dom).contains("Custom layout"));
}
