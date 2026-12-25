use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::{ElementId, Mutation};
use dioxus::html::{PlatformEventData, set_event_converter};
use dioxus::prelude::*;

use astryx_dioxus::{
    ShowToastFn, Toast, ToastContentRenderProps, ToastDismissReason, ToastOptions, ToastPosition,
    ToastViewport, use_toast,
};

mod event_conversion;

use event_conversion::{TestEventConverter, TestMouseData};

fn click(dom: &VirtualDom, target: ElementId) {
    let event = Event::new(
        Rc::new(PlatformEventData::new(Box::new(TestMouseData))),
        true,
    );
    dom.runtime()
        .handle_event("click", event.into_any(), target);
}

#[test]
fn inline_custom_dismiss_requests_manual_once_and_retires_auto_hide() {
    set_event_converter(Box::new(TestEventConverter));
    let reasons = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |reasons: Rc<RefCell<Vec<ToastDismissReason>>>| {
            rsx! {
                Toast {
                    body: rsx! { "Saved" },
                    auto_hide_duration: 2800,
                    on_dismiss: move |reason| reasons.borrow_mut().push(reason),
                    render_content: |props: ToastContentRenderProps| {
                        rsx! { div {
                            {props.body}
                            button { onclick: move |_| (props.dismiss)(), "Dismiss save" }
                        } }
                    },
                }
            }
        },
        reasons.clone(),
    );
    let button = dom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "click" => Some(id),
            _ => None,
        })
        .expect("custom inline toast dismiss control");
    let before = dioxus_ssr::render(&dom);
    assert!(before.contains("role=\"status\""), "{before}");
    assert!(before.contains("data-duration=\"2800\""), "{before}");
    click(&dom, button);
    click(&dom, button);
    dom.render_immediate_to_vec();
    let after = dioxus_ssr::render(&dom);
    assert_eq!(*reasons.borrow(), [ToastDismissReason::Manual]);
    assert!(
        after.contains("Saved"),
        "the caller still owns removal: {after}"
    );
    assert!(after.contains("data-dismissed=\"true\""), "{after}");
    assert!(!after.contains("data-duration="), "{after}");
}

#[component]
fn Capture(show: Signal<Option<ShowToastFn>>) -> Element {
    let callback = use_toast();
    use_hook(move || {
        let mut show = show;
        show.set(callback);
    });
    rsx! {}
}

#[test]
fn hosted_click_dismisses_once_without_reaching_the_application_ancestor() {
    set_event_converter(Box::new(TestEventConverter));
    let outer_clicks = Rc::new(Cell::new(0));
    let hides = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |(outer_clicks, hides): (Rc<Cell<usize>>, Rc<RefCell<Vec<ToastDismissReason>>>)| {
            let show = use_signal(|| None::<ShowToastFn>);
            rsx! {
                main {
                    onclick: move |_| outer_clicks.set(outer_clicks.get() + 1),
                    button {
                        onkeyup: |_| {},
                        onclick: move |_| {
                            if let Some(show) = &*show.peek() {
                                let hides = hides.clone();
                                show(ToastOptions {
                                    on_hide: Some(Rc::new(move |reason| hides.borrow_mut().push(reason))),
                                    render_content: Some(Rc::new(|props: ToastContentRenderProps| rsx! {
                                        {props.body}
                                        button {
                                            onkeydown: |_| {},
                                            onclick: move |_| { (props.dismiss)(); (props.dismiss)(); },
                                            "Dismiss job"
                                        }
                                    })),
                                    ..ToastOptions::new(rsx! { "Job finished" })
                                });
                            }
                        },
                        "Notify"
                    }
                    ToastViewport { label: "Jobs", position: ToastPosition::TopStart, is_top_layer: false,
                        Capture { show }
                    }
                }
            }
        },
        (outer_clicks.clone(), hides.clone()),
    );
    let trigger = dom
        .rebuild_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "keyup" => Some(id),
            _ => None,
        })
        .expect("notify button listener");
    click(&dom, trigger);
    assert_eq!(outer_clicks.get(), 1);
    let dismiss = dom
        .render_immediate_to_vec()
        .edits
        .into_iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "keydown" => Some(id),
            _ => None,
        })
        .expect("custom hosted toast control");
    let visible = dioxus_ssr::render(&dom);
    assert!(visible.contains("role=\"region\""), "{visible}");
    assert!(visible.contains("aria-label=\"Jobs\""), "{visible}");
    assert!(visible.contains("data-position=\"top-start\""), "{visible}");
    assert!(!visible.contains("popover="), "{visible}");
    click(&dom, dismiss);
    assert_eq!(outer_clicks.get(), 1);
    assert_eq!(*hides.borrow(), [ToastDismissReason::Manual]);
    dom.render_immediate_to_vec();
    let hidden = dioxus_ssr::render(&dom);
    assert!(hidden.contains("astryx-toast-viewport"), "{hidden}");
    assert!(hidden.contains("hidden"), "{hidden}");
    assert!(!hidden.contains("role=\"region\""), "{hidden}");
    assert!(!hidden.contains("Job finished"), "{hidden}");
}
