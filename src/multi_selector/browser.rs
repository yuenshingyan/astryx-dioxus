use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, EventTarget, Window};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = HTMLSelectElement)]
    type NativeSelect;
    #[wasm_bindgen(method, structural, getter)]
    fn disabled(this: &NativeSelect) -> bool;
    #[wasm_bindgen(method, structural, getter)]
    fn form(this: &NativeSelect) -> Option<EventTarget>;
    #[wasm_bindgen(method, structural, getter)]
    fn options(this: &NativeSelect) -> OptionCollection;
    #[wasm_bindgen(method, structural, getter, js_name = selectedOptions)]
    fn selected_options(this: &NativeSelect) -> OptionCollection;

    #[wasm_bindgen(js_name = HTMLCollection)]
    type OptionCollection;
    #[wasm_bindgen(method, structural, getter)]
    fn length(this: &OptionCollection) -> u32;
    #[wasm_bindgen(method, structural)]
    fn item(this: &OptionCollection, index: u32) -> Option<NativeOption>;

    #[wasm_bindgen(extends = Element, js_name = HTMLOptionElement)]
    type NativeOption;
    #[wasm_bindgen(method, structural, setter, js_name = selected)]
    fn set_selected(this: &NativeOption, value: bool);
    #[wasm_bindgen(method, structural, getter)]
    fn value(this: &NativeOption) -> String;

    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_native_select(report: EventHandler<Vec<String>>) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        if let Some(node) = event.data().downcast::<Element>() {
            *controller.borrow_mut() = NativeBinding::mount(node, report);
        }
    })
}

struct NativeBinding {
    view: Window,
    pending: Rc<Cell<Option<i32>>>,
    observer: MutationObserver,
    _mutations: Closure<dyn Fn()>,
    _listeners: [InputSubscription; 2],
}

impl NativeBinding {
    fn mount(node: &Element, report: EventHandler<Vec<String>>) -> Option<Self> {
        let document = node.owner_document()?;
        let view = document.default_view()?;
        let sync = {
            let node = node.clone();
            move || sync_selection(node.unchecked_ref::<NativeSelect>())
        };
        let mutations = Closure::<dyn Fn()>::own_aborting(sync.clone());
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(mutations.as_ref()))
                .ok()?
                .unchecked_into();
        let options = Object::new();
        for key in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &key.into(), &JsValue::TRUE).ok()?;
        }
        let filter = Array::of2(&"data-astryx-selected".into(), &"value".into());
        Reflect::set(&options, &"attributeFilter".into(), filter.as_ref()).ok()?;

        let pending = Rc::new(Cell::new(None));
        let timer = Rc::new(Closure::<dyn Fn()>::own_aborting({
            let pending = pending.clone();
            let sync = sync.clone();
            move || {
                pending.set(None);
                sync();
            }
        }));
        let reconcile = {
            let view = view.clone();
            let pending = pending.clone();
            move || {
                if let Some(id) = pending.take() {
                    view.clear_timeout_with_handle(id);
                }
                pending.set(
                    view.set_timeout_with_callback_and_timeout_and_arguments_0(
                        timer.as_js_value().unchecked_ref(),
                        0,
                    )
                    .ok(),
                );
            }
        };
        let change = listen_input(
            node,
            "change",
            {
                let node = node.clone();
                let reconcile = reconcile.clone();
                move |_| {
                    let select = node.unchecked_ref::<NativeSelect>();
                    if !select.disabled() {
                        // The rollback can change selectedOptions. Capture the user's selection first.
                        let options = select.selected_options();
                        report.call(
                            (0..options.length())
                                .filter_map(|index| options.item(index))
                                .map(|option| option.value())
                                .collect(),
                        );
                        reconcile();
                    }
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let reset = listen_input(
            &node.get_root_node(),
            "reset",
            {
                let node = node.clone();
                move |event| {
                    if node
                        .unchecked_ref::<NativeSelect>()
                        .form()
                        .is_some_and(|form| event.target().as_ref() == Some(&form))
                    {
                        reconcile();
                    }
                    Ok(())
                }
            },
            InputListenerOptions {
                is_capture: true,
                ..Default::default()
            },
        )
        .ok()?;
        observer.observe(node, &options).ok()?;
        sync();
        Some(Self {
            view,
            pending,
            observer,
            _mutations: mutations,
            _listeners: [change, reset],
        })
    }
}

impl Drop for NativeBinding {
    fn drop(&mut self) {
        self.observer.disconnect();
        if let Some(id) = self.pending.take() {
            self.view.clear_timeout_with_handle(id);
        }
    }
}

fn sync_selection(select: &NativeSelect) {
    let options = select.options();
    for option in (0..options.length()).filter_map(|index| options.item(index)) {
        option
            .set_selected(option.get_attribute("data-astryx-selected").as_deref() == Some("true"));
    }
}
