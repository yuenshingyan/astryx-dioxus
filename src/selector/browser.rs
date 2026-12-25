use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Document, Element, EventTarget, FocusEvent, FocusOptions, HtmlElement,
    KeyboardEvent as NativeKeyboardEvent, Node, Window,
};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = Element, js_name = HTMLSelectElement)]
    type NativeSelect;
    #[wasm_bindgen(method, structural, getter, js_name = value)]
    fn selected_value(this: &NativeSelect) -> String;
    #[wasm_bindgen(method, structural, setter, js_name = value)]
    fn set_selected_value(this: &NativeSelect, value: &str);
    #[wasm_bindgen(method, structural, getter)]
    fn form(this: &NativeSelect) -> Option<EventTarget>;

    #[wasm_bindgen(extends = Element, js_name = Element)]
    type ScrollableOption;
    #[wasm_bindgen(method, structural, catch, js_name = scrollIntoView)]
    fn scroll_nearest(this: &ScrollableOption, options: &Object) -> Result<(), JsValue>;
}

struct Observer {
    native: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observer {
    fn mount(
        view: &Window,
        root: &Element,
        names: &[&str],
        sync: impl Fn() + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Closure::<dyn Fn()>::own_aborting(sync);
        let constructor =
            Reflect::get(view.as_ref(), &"MutationObserver".into())?.dyn_into::<Function>()?;
        let native: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        let options = Object::new();
        for key in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &key.into(), &JsValue::TRUE)?;
        }
        let filter: Array = names.iter().map(|name| JsValue::from_str(name)).collect();
        Reflect::set(&options, &"attributeFilter".into(), filter.as_ref())?;
        native.observe(root, &options)?;
        Ok(Self {
            native,
            _callback: callback,
        })
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

pub(super) fn use_native_select() -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        if let Some(node) = event.data().downcast::<Element>() {
            *controller.borrow_mut() = NativeBinding::mount(node);
        }
    })
}

struct NativeBinding {
    view: Window,
    pending: Rc<Cell<Option<i32>>>,
    _observer: Observer,
    _listeners: [InputSubscription; 2],
}

impl NativeBinding {
    fn mount(node: &Element) -> Option<Self> {
        let document = node.owner_document()?;
        let view = document.default_view()?;
        let sync = {
            let node = node.clone();
            move || {
                let select = node.unchecked_ref::<NativeSelect>();
                if let Some(value) = node.get_attribute("data-astryx-selector-value")
                    && select.selected_value() != value
                {
                    select.set_selected_value(&value);
                }
            }
        };
        let observer = Observer::mount(
            &view,
            node,
            &["data-astryx-selector-value", "value", "selected"],
            sync.clone(),
        )
        .ok()?;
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
                let reconcile = reconcile.clone();
                move |_| {
                    reconcile();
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
                    // The native reset action runs after dispatch. Reapply the controlled value afterwards.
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
        sync();
        Some(Self {
            view,
            pending,
            _observer: observer,
            _listeners: [change, reset],
        })
    }
}

impl Drop for NativeBinding {
    fn drop(&mut self) {
        if let Some(id) = self.pending.take() {
            self.view.clear_timeout_with_handle(id);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum RuntimeEvent {
    Layout { is_compact: bool },
    Blur,
}

pub(super) fn use_runtime(
    id: String,
    receive: EventHandler<RuntimeEvent>,
) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        if let Some(root) = event.data().downcast::<Element>() {
            *controller.borrow_mut() = RuntimeBinding::mount(root, &id, receive);
        }
    })
}

struct RuntimeBinding {
    state: Rc<RuntimeState>,
    _observer: Observer,
    _listeners: [InputSubscription; 3],
}

struct RuntimeState {
    document: Document,
    view: Window,
    root: Element,
    trigger: Option<Element>,
    list_id: String,
    search_id: String,
    active: RefCell<(Option<Element>, Option<String>)>,
    pending: Cell<Option<i32>>,
}

impl RuntimeBinding {
    fn mount(root: &Element, id: &str, receive: EventHandler<RuntimeEvent>) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let media = view
            .match_media("(max-width: 639px) and (pointer: coarse)")
            .ok()??;
        let state = Rc::new(RuntimeState {
            trigger: document.get_element_by_id(&format!("{id}-trigger")),
            list_id: format!("{id}-list"),
            search_id: format!("{id}-search"),
            document,
            view,
            root: root.clone(),
            active: RefCell::default(),
            pending: Cell::new(None),
        });
        let layout = {
            let media = media.clone();
            move || {
                receive.call(RuntimeEvent::Layout {
                    is_compact: media.matches(),
                })
            }
        };
        let media_change = listen_input(
            &media,
            "change",
            {
                let layout = layout.clone();
                move |_| {
                    layout();
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let frame = Closure::<dyn Fn()>::own_aborting({
            let state = Rc::downgrade(&state);
            move || {
                if let Some(state) = state.upgrade() {
                    state.pending.set(None);
                    state.sync();
                }
            }
        });
        let observer = Observer::mount(
            &state.view,
            root,
            &["data-open", "open", "aria-activedescendant"],
            {
                let state = Rc::downgrade(&state);
                move || {
                    if let Some(state) = state.upgrade()
                        && state.pending.get().is_none()
                    {
                        state.pending.set(
                            state
                                .view
                                .request_animation_frame(frame.as_js_value().unchecked_ref())
                                .ok(),
                        );
                    }
                }
            },
        )
        .ok()?;
        let focusout = listen_input(
            root,
            "focusout",
            {
                let state = state.clone();
                move |event| {
                    if state.is_open_popover()
                        && let Some(target) = event
                            .dyn_ref::<FocusEvent>()
                            .and_then(FocusEvent::related_target)
                        && !state.root.contains(target.dyn_ref::<Node>())
                    {
                        receive.call(RuntimeEvent::Blur);
                    }
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let tab = listen_input(
            root,
            "keydown",
            {
                let state = state.clone();
                move |event| {
                    if state.is_open_popover()
                        && !event.default_prevented()
                        && event
                            .dyn_ref::<NativeKeyboardEvent>()
                            .is_some_and(|key| key.key() == "Tab")
                    {
                        if event
                            .target()
                            .and_then(|target| target.dyn_into::<Element>().ok())
                            .is_some_and(|target| has_ancestor(&target, "[popover]"))
                            && let Some(trigger) = &state.trigger
                        {
                            focus(trigger);
                        }
                        receive.call(RuntimeEvent::Blur);
                    }
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        layout();
        state.sync();
        Some(Self {
            state,
            _observer: observer,
            _listeners: [media_change, focusout, tab],
        })
    }
}

impl Drop for RuntimeBinding {
    fn drop(&mut self) {
        if let Some(id) = self.state.pending.take() {
            let _ = self.state.view.cancel_animation_frame(id);
        }
    }
}

impl RuntimeState {
    fn is_open(&self) -> bool {
        self.root.get_attribute("data-open").as_deref() == Some("true")
    }

    fn is_open_popover(&self) -> bool {
        self.is_open() && self.root.get_attribute("data-sheet").as_deref() != Some("true")
    }

    fn sync(&self) {
        let Some(list) = self
            .document
            .get_element_by_id(&self.list_id)
            .filter(|_| self.is_open())
        else {
            self.active.replace((None, None));
            return;
        };
        let is_sheet = has_ancestor(&list, "dialog[open]");
        if !is_sheet && !has_ancestor(&list, ":popover-open") {
            self.active.replace((None, None));
            return;
        }
        let search = self.document.get_element_by_id(&self.search_id);
        let focus_target = search.as_ref().or(is_sheet.then_some(&list));
        let is_new_list = self.active.borrow().0.as_ref() != Some(&list);
        if is_new_list && let Some(target) = focus_target {
            focus(target);
        }
        self.active.borrow_mut().0 = Some(list.clone());
        let active_id = focus_target
            .or(self.trigger.as_ref())
            .and_then(|element| element.get_attribute("aria-activedescendant"));
        let has_active_changed = self.active.borrow().1 != active_id;
        if let Some(id) = active_id
            .as_deref()
            .filter(|id| !id.is_empty() && has_active_changed)
            && let Some(option) = self.document.get_element_by_id(id)
        {
            let options = Object::new();
            for key in ["block", "inline"] {
                let _ = Reflect::set(&options, &key.into(), &"nearest".into());
            }
            let _ = option
                .unchecked_ref::<ScrollableOption>()
                .scroll_nearest(&options);
        }
        self.active.borrow_mut().1 = active_id;
    }
}

fn has_ancestor(element: &Element, selector: &str) -> bool {
    element.closest(selector).ok().flatten().is_some()
}

fn focus(element: &Element) {
    if let Some(element) = element.dyn_ref::<HtmlElement>() {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = element.focus_with_options(&options);
    }
}
