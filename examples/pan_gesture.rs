//! Public pan factory example. The application owns the report log and handle.

#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use astryx_dioxus::{PanGesture, create_pan_gesture};
use astryx_dioxus::{
    PanGestureAxis, PanGestureEvent, PanGestureOptions, PanGestureState, STYLES, use_pan_gesture,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        main {
            h1 { "Pan gestures" }
            p { "Drag each surface with a finger, mouse, or pen. A press does not start a drag." }
            div {
                style: "display:flex;flex-wrap:wrap;gap:2rem;padding:2rem;",
                PanSurface { id: "pan-x", label: "Horizontal", axis: Some(PanGestureAxis::X) }
                PanSurface { id: "pan-y", label: "Vertical", axis: Some(PanGestureAxis::Y) }
                PanSurface { id: "pan-both", label: "Both axes", axis: None }
            }
            HookPanSurface {}
        }
    }
}

#[component]
fn HookPanSurface() -> Element {
    let mut axis = use_signal(|| Some(PanGestureAxis::X));
    let mut is_visible = use_signal(|| true);
    let mut generation = use_signal(|| 0_u64);
    let mut report = use_signal(|| "No drag yet".to_owned());
    let on_pan = use_callback(move |event: PanGestureEvent| {
        report.set(format!(
            "{:?}: x={:.1}, y={:.1}",
            event.state, event.translation.x, event.translation.y
        ));
    });
    let pan = use_pan_gesture(PanGestureOptions { axis: axis() }, on_pan);
    let axis_label = match axis() {
        Some(PanGestureAxis::X) => "Horizontal",
        Some(PanGestureAxis::Y) => "Vertical",
        None => "Both axes",
    };
    rsx! {
        section { style: "padding:2rem",
            h2 { "Hook-owned attachment" }
            p { "The hook owns attachment and cleanup. This application owns the report display." }
            p { "Axis: {axis_label}" }
            button {
                r#type: "button",
                onclick: move |_| axis.set(match axis() {
                    Some(PanGestureAxis::X) => Some(PanGestureAxis::Y),
                    Some(PanGestureAxis::Y) => None,
                    None => Some(PanGestureAxis::X),
                }),
                "Change axis"
            }
            button { r#type: "button", onclick: move |_| generation += 1, "Replace surface" }
            button { r#type: "button", onclick: move |_| is_visible.toggle(), "Show or hide surface" }
            if is_visible() {
                for key in [generation()] {
                    div {
                        key: "{key}",
                        style: "width:12rem;height:8rem;border:1px solid currentColor;padding:1rem;margin-top:1rem",
                        onmounted: move |event| {
                            if let Err(error) = pan.on_mounted(event) {
                                report.set(error.to_string());
                            }
                        },
                        "Drag here"
                    }
                }
            }
            p { "{report}" }
            if let Some(error) = pan.error() {
                p { role: "alert", "{error}" }
            }
        }
    }
}

#[component]
fn PanSurface(id: &'static str, label: &'static str, axis: Option<PanGestureAxis>) -> Element {
    let mut reports = use_signal(Vec::<PanGestureEvent>::new);
    let is_attached = use_signal(|| false);
    let error = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let handle = use_hook(|| Rc::new(RefCell::new(None::<PanGesture>)));
    #[cfg(target_arch = "wasm32")]
    {
        let handle = handle.clone();
        use_drop(move || {
            let owned = handle.borrow_mut().take();
            drop(owned);
        });
    }
    #[cfg(target_arch = "wasm32")]
    let mounted_handle = handle.clone();
    #[cfg(target_arch = "wasm32")]
    let attach_handle = handle.clone();
    rsx! {
        section {
            h2 { "{label}" }
            div {
                id,
                "data-pan-attached": "{is_attached}",
                "data-pan-axis": match axis {
                    Some(PanGestureAxis::X) => "x",
                    Some(PanGestureAxis::Y) => "y",
                    None => "both",
                },
                style: "width:12rem;height:8rem;border:1px solid currentColor;padding:1rem;",
                onmounted: move |_| {
                    #[cfg(target_arch = "wasm32")]
                    attach_surface(id, axis, &mounted_handle, reports, is_attached, error);
                },
                "Drag here"
            }
            button {
                id: "{id}-attach",
                r#type: "button",
                onclick: move |_| {
                    #[cfg(target_arch = "wasm32")]
                    attach_surface(id, axis, &attach_handle, reports, is_attached, error);
                },
                "Attach"
            }
            button {
                id: "{id}-destroy",
                r#type: "button",
                onclick: move |_| {
                    #[cfg(target_arch = "wasm32")]
                    {
                        let owned = handle.borrow_mut().take();
                        let mut error = error;
                        if let Some(owned) = owned
                            && let Err(failure) = owned.destroy()
                        {
                            error.set(failure.to_string());
                        }
                        let mut is_attached = is_attached;
                        is_attached.set(false);
                    }
                },
                "Destroy"
            }
            button {
                id: "{id}-clear",
                r#type: "button",
                onclick: move |_| reports.clear(),
                "Clear reports"
            }
            output { id: "{id}-error", "{error}" }
            ol {
                id: "{id}-events",
                for (index, report) in reports.read().iter().enumerate() {
                    li {
                        key: "{index}",
                        "data-pan-state": state_name(report.state),
                        "data-translation-x": report.translation.x,
                        "data-translation-y": report.translation.y,
                        "data-velocity-x": report.velocity.x,
                        "data-velocity-y": report.velocity.y,
                        "{state_name(report.state)}: ({report.translation.x}, {report.translation.y})"
                    }
                }
            }
        }
    }
}

fn state_name(state: PanGestureState) -> &'static str {
    match state {
        PanGestureState::Began => "began",
        PanGestureState::Changed => "changed",
        PanGestureState::Ended => "ended",
        PanGestureState::Cancelled => "cancelled",
    }
}

#[cfg(target_arch = "wasm32")]
fn attach_surface(
    id: &str,
    axis: Option<PanGestureAxis>,
    handle: &Rc<RefCell<Option<PanGesture>>>,
    reports: Signal<Vec<PanGestureEvent>>,
    mut is_attached: Signal<bool>,
    mut error: Signal<String>,
) {
    if handle.borrow().is_some() {
        return;
    }
    let Some(element) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
    else {
        error.set("The pan surface is not mounted.".into());
        return;
    };
    match create_pan_gesture(&element, PanGestureOptions { axis }, move |report| {
        let mut reports = reports;
        if let Ok(mut reports) = reports.try_write() {
            reports.push(report);
        }
    }) {
        Ok(gesture) => {
            *handle.borrow_mut() = Some(gesture);
            is_attached.set(true);
            error.set(String::new());
        }
        Err(failure) => error.set(failure.to_string()),
    }
}
