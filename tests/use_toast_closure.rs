use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    LayerProvider, ShowToastFn, ToastCollisionBehavior, ToastContentRenderProps,
    ToastDismissReason, ToastOptions, ToastType, use_toast,
};

thread_local! {
    static SHOW: RefCell<Option<ShowToastFn>> = const { RefCell::new(None) };
}

#[component]
fn Consumer() -> Element {
    SHOW.set(use_toast());
    rsx! { main { "Application" } }
}

fn app() -> Element {
    rsx! { LayerProvider { Consumer {} } }
}

fn setup() -> (VirtualDom, ShowToastFn) {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let show = SHOW
        .take()
        .expect("child receives LayerProvider's show function");
    (dom, show)
}

fn render(dom: &mut VirtualDom) -> String {
    dom.render_immediate_to_vec();
    dioxus_ssr::render(dom)
}

#[test]
fn hook_resolves_both_types_and_every_auto_hide_override() {
    for (toast_type, override_value, expected_auto_hide) in [
        (ToastType::Info, None, true),
        (ToastType::Error, None, false),
        (ToastType::Info, Some(true), true),
        (ToastType::Info, Some(false), false),
        (ToastType::Error, Some(true), true),
        (ToastType::Error, Some(false), false),
    ] {
        let (mut dom, show) = setup();
        let resolved = Rc::new(RefCell::new(None));
        let record = resolved.clone();
        let dismiss = show(ToastOptions {
            r#type: toast_type,
            is_auto_hide: override_value,
            render_content: Some(Rc::new(move |props: ToastContentRenderProps| {
                record.replace(Some((
                    props.r#type,
                    props.is_auto_hide,
                    props.auto_hide_duration,
                )));
                rsx! { {props.body} }
            })),
            ..ToastOptions::new(rsx! { "Status" })
        });
        let html = render(&mut dom);
        assert_eq!(
            *resolved.borrow(),
            Some((toast_type, expected_auto_hide, 5000))
        );
        assert_eq!(html.contains("data-duration=\"5000\""), expected_auto_hide);
        dismiss();
        assert!(!render(&mut dom).contains("data-toast-id="));
    }
}

#[test]
fn persistent_action_ignores_duration_and_manual_dismiss_is_idempotent() {
    let (mut dom, show) = setup();
    let reasons = Rc::new(RefCell::new(Vec::new()));
    let record = reasons.clone();
    let dismiss = show(ToastOptions {
        is_auto_hide: Some(false),
        auto_hide_duration: Some(25),
        end_content: Some(rsx! { button { r#type: "button", "Undo" } }),
        on_hide: Some(Rc::new(move |reason| record.borrow_mut().push(reason))),
        ..ToastOptions::new(rsx! { "Saved; Undo stays available until dismissal" })
    });
    let html = render(&mut dom);
    assert!(html.contains("<button type=\"button\">Undo</button>"));
    assert!(!html.contains("data-duration="));
    assert!(reasons.borrow().is_empty());
    dismiss();
    dismiss();
    assert_eq!(*reasons.borrow(), vec![ToastDismissReason::Manual]);
    assert!(!render(&mut dom).contains("data-toast-id="));
}

#[test]
fn default_options_and_empty_unique_ids_do_not_deduplicate() {
    let (mut dom, show) = setup();
    let options = ToastOptions::new(rsx! { "First" });
    assert_eq!(options.r#type, ToastType::Info);
    assert_eq!(
        options.collision_behavior,
        ToastCollisionBehavior::Overwrite
    );
    assert_eq!(options.is_auto_hide, None);
    assert_eq!(options.auto_hide_duration, None);
    let first = show(ToastOptions {
        unique_id: Some(String::new()),
        ..options
    });
    let second = show(ToastOptions {
        unique_id: Some(String::new()),
        collision_behavior: ToastCollisionBehavior::Ignore,
        ..ToastOptions::new(rsx! { "Second" })
    });
    let html = render(&mut dom);
    assert_eq!(html.matches("data-toast-id=").count(), 2);
    assert!(html.contains("First"));
    assert!(html.contains("Second"));
    first();
    let html = render(&mut dom);
    assert!(!html.contains("First"));
    assert!(html.contains("Second"));
    second();
    assert!(!render(&mut dom).contains("data-toast-id="));
}
