use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, HtmlElement};

use super::{UseOverflowBehavior, UseOverflowOptions};
use crate::OverflowCollapseFrom;

#[wasm_bindgen(module = "/src/hooks/compute_overflow.js")]
extern "C" {
    #[wasm_bindgen(js_name = getSingleLineFit)]
    fn single_line_fit() -> JsValue;
}

#[wasm_bindgen(module = "/src/hooks/use_overflow/dom.js")]
extern "C" {
    type OverflowController;

    #[wasm_bindgen(constructor)]
    fn new(report: &Closure<dyn FnMut(usize)>, fit: &JsValue) -> OverflowController;

    #[wasm_bindgen(method, js_name = attachContainer)]
    fn attach_container(this: &OverflowController, host: &HtmlElement);

    #[wasm_bindgen(method, js_name = attachMeasure)]
    fn attach_measure(this: &OverflowController, host: &HtmlElement);

    #[wasm_bindgen(method)]
    fn configure(
        this: &OverflowController,
        item_count: usize,
        gap: f64,
        min_visible_items: usize,
        is_from_start: bool,
        is_observing_parent: bool,
    );

    #[wasm_bindgen(method)]
    fn disconnect(this: &OverflowController);
}

fn mount(
    event: MountedEvent,
    binding: &RefCell<Option<OverflowController>>,
    report: &Closure<dyn FnMut(usize)>,
    configure: impl FnOnce(&OverflowController, &HtmlElement),
) {
    let data = event.data();
    if let Some(host) = data
        .downcast::<DomElement>()
        .and_then(|element| element.dyn_ref())
    {
        configure(
            binding
                .borrow_mut()
                .get_or_insert_with(|| OverflowController::new(report, &single_line_fit())),
            host,
        );
    }
}

pub(super) fn use_controller(
    item_count: usize,
    options: UseOverflowOptions,
) -> (
    EventHandler<MountedEvent>,
    EventHandler<MountedEvent>,
    usize,
) {
    let mut count = use_signal(|| None);
    let report = use_hook(|| {
        Rc::new(Closure::<dyn FnMut(usize)>::new(move |next| {
            if *count.peek() != Some(next) {
                count.set(Some(next));
            }
        }))
    });
    let binding = use_hook(|| Rc::new(RefCell::new(None)));
    let gap = if options.gap.is_finite() && options.gap >= 0.0 {
        options.gap
    } else {
        0.0
    };
    let config = (
        item_count,
        gap,
        options.min_visible_items,
        options.collapse_from == OverflowCollapseFrom::Start,
        options.behavior == UseOverflowBehavior::ObserveParent,
    );
    let configure = move |dom: &OverflowController| {
        dom.configure(config.0, config.1, config.2, config.3, config.4);
    };

    let container = binding.clone();
    let container_report = report.clone();
    let container_ref = use_callback(move |event| {
        mount(event, &container, &container_report, |dom, host| {
            configure(dom);
            dom.attach_container(host);
        });
    });
    let measure = binding.clone();
    let measure_ref = use_callback(move |event| {
        mount(event, &measure, &report, |dom, host| {
            configure(dom);
            dom.attach_measure(host);
        });
    });
    let configured = binding.clone();
    use_effect(use_reactive(
        &config,
        move |(total, gap, floor, start, parent)| {
            if let Some(dom) = configured.borrow().as_ref() {
                dom.configure(total, gap, floor, start, parent);
            }
        },
    ));
    use_drop(move || {
        if let Some(dom) = binding.borrow_mut().take() {
            dom.disconnect();
        }
    });

    let visible_count = count()
        .unwrap_or(item_count)
        .clamp(options.min_visible_items.min(item_count), item_count);
    (container_ref, measure_ref, visible_count)
}
