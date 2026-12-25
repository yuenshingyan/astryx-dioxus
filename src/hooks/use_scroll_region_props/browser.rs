use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element, EventTarget, Node, Window, window};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_mutation_observer::{
    ContentCallback, ContentObservation, observe_content,
};
use crate::utils::shared_resize_observer::{ResizeCallback, ResizeSubscription, observe_resize};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type RectList;

    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &RectList) -> u32;

    #[wasm_bindgen(extends = Element, js_name = Element)]
    type RegionElement;

    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &RegionElement) -> RectList;
}

pub(crate) fn use_scroll_region(
    marker: &'static str,
    id: String,
    is_span: bool,
    should_measure: bool,
) -> bool {
    let report = use_signal(|| false);
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Rc<RegionObserver>>)));
    let cleanup = binding.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });
    use_effect(use_reactive(
        (&marker, &id, &is_span, &should_measure),
        move |(marker, id, _, should_measure)| {
            binding.borrow_mut().take();
            publish(report, false);
            if should_measure {
                *binding.borrow_mut() = RegionObserver::new(marker, id, report);
            }
        },
    ));
    should_measure && report()
}

fn publish(mut report: Signal<bool>, value: bool) {
    if *report.peek() != value {
        report.set(value);
    }
}

struct RegionObserver {
    document: Document,
    view: Window,
    marker: &'static str,
    id: String,
    root: RefCell<Option<ObservedRoot>>,
    availability: RefCell<Option<ContentObservation>>,
    listeners: RefCell<Vec<InputSubscription>>,
    resize_callback: ResizeCallback,
    frame: Cell<Option<i32>>,
    measure_frame: Closure<dyn Fn()>,
    report: Signal<bool>,
}

impl RegionObserver {
    fn new(marker: &'static str, id: String, report: Signal<bool>) -> Option<Rc<Self>> {
        if marker.is_empty()
            || !marker
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return None;
        }
        let document = window()?.document()?;
        let view = document.default_view()?;
        let owner = Rc::new_cyclic(|weak: &Weak<Self>| {
            let measure = weak.clone();
            let resized = weak.clone();
            Self {
                document,
                view,
                marker,
                id,
                root: RefCell::new(None),
                availability: RefCell::new(None),
                listeners: RefCell::new(Vec::new()),
                resize_callback: Rc::new(move |_| {
                    if let Some(owner) = resized.upgrade() {
                        owner.schedule();
                    }
                }),
                frame: Cell::new(None),
                measure_frame: Closure::own_aborting(move || {
                    if let Some(owner) = measure.upgrade() {
                        owner.frame.set(None);
                        owner.measure();
                    }
                }),
                report,
            }
        });
        // The selector-based hook has no mounted ref. Follow replacement roots even
        // when layout context swaps an ancestor without re-rendering these props.
        let weak = Rc::downgrade(&owner);
        *owner.availability.borrow_mut() = observe_content(
            owner.document.as_ref(),
            ContentCallback::new(move || {
                if let Some(owner) = weak.upgrade() {
                    owner.bind();
                }
            }),
        );
        owner.listen_for_layout();
        owner.bind();
        Some(owner)
    }

    fn bind(self: &Rc<Self>) {
        if self.root.borrow().as_ref().is_some_and(|root| {
            root.node.is_connected()
                && root.node.get_attribute(self.marker).as_deref() == Some(self.id.as_str())
        }) {
            return;
        }
        self.root.borrow_mut().take();
        self.cancel_frame();
        publish(self.report, false);
        let Some(node) = self.find_root() else { return };
        let root = ObservedRoot::new(self, node);
        *self.root.borrow_mut() = Some(root);
        self.sync_children();
    }

    fn find_root(&self) -> Option<Element> {
        let nodes = self
            .document
            .query_selector_all(&format!("[{}]", self.marker))
            .ok()?;
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .map(JsCast::unchecked_into::<Element>)
            .find(|node| node.get_attribute(self.marker).as_deref() == Some(self.id.as_str()))
    }

    fn listen_for_layout(self: &Rc<Self>) {
        let mut listeners = self.listeners.borrow_mut();
        listeners.extend(self.listen(self.view.as_ref(), "resize"));
        if let Some(visual_viewport) = object_property(self.view.as_ref(), "visualViewport") {
            listeners.extend(self.listen(visual_viewport.unchecked_ref(), "resize"));
        }
        if let Some(fonts) = object_property(self.document.as_ref(), "fonts") {
            listeners.extend(self.listen(fonts.unchecked_ref(), "loadingdone"));
            if let Some(ready) = object_property(&fonts, "ready")
                && let Ok(then) =
                    Reflect::get(&ready, &"then".into()).and_then(JsCast::dyn_into::<Function>)
            {
                let weak = Rc::downgrade(self);
                // Font readiness is not cancellable; the promise retains only a weak owner.
                let callback = Closure::<dyn Fn(JsValue)>::own_aborting(move |_| {
                    if let Some(owner) = weak.upgrade() {
                        owner.schedule();
                    }
                })
                .into_js_value();
                let _ = then.call1(&ready, &callback);
            }
        }
    }

    fn listen(self: &Rc<Self>, target: &EventTarget, event: &str) -> Option<InputSubscription> {
        let owner = Rc::downgrade(self);
        listen_input(
            target,
            event,
            move |_| {
                if let Some(owner) = owner.upgrade() {
                    owner.schedule();
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                ..InputListenerOptions::default()
            },
        )
        .ok()
    }

    fn sync_children(&self) {
        if let Some(root) = self.root.borrow_mut().as_mut() {
            let callback = &self.resize_callback;
            root.children
                .retain(|(child, _)| child.parent_element().as_ref() == Some(&root.node));
            for child in std::iter::successors(
                root.node.first_element_child(),
                Element::next_element_sibling,
            ) {
                if !root.children.iter().any(|(previous, _)| previous == &child)
                    && let Some(resize) = observe_resize(&child, callback.clone(), false)
                {
                    root.children.push((child, resize));
                }
            }
        }
        self.schedule();
    }

    fn schedule(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.measure_frame.as_js_value().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn cancel_frame(&self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
    }

    fn measure(&self) {
        let root = self.root.borrow();
        let Some(root) = root.as_ref().map(|root| &root.node) else {
            return;
        };
        if !root.is_connected()
            || root
                .unchecked_ref::<RegionElement>()
                .client_rects()
                .length()
                == 0
            || root.client_width() == 0
            || root.client_height() == 0
        {
            // Hidden boxes retain their last measured state until layout returns.
            return;
        }
        let Ok(Some(style)) = self.view.get_computed_style(root) else {
            return;
        };
        let can_scroll = |axis| {
            style
                .get_property_value(axis)
                .is_ok_and(|value| matches!(value.as_str(), "auto" | "scroll" | "overlay"))
        };
        let overflows = (can_scroll("overflow-x") && root.scroll_width() - root.client_width() > 1)
            || (can_scroll("overflow-y") && root.scroll_height() - root.client_height() > 1);
        publish(self.report, overflows);
    }
}

impl Drop for RegionObserver {
    fn drop(&mut self) {
        self.cancel_frame();
    }
}

struct ObservedRoot {
    node: Element,
    children: Vec<(Element, ResizeSubscription)>,
    _resize: Option<ResizeSubscription>,
    _listeners: Vec<InputSubscription>,
    _mutations: Option<RegionMutations>,
}

impl ObservedRoot {
    fn new(owner: &Rc<RegionObserver>, node: Element) -> Self {
        let resize = observe_resize(&node, owner.resize_callback.clone(), false);
        let listeners = ["load", "transitionend", "animationend"]
            .into_iter()
            .filter_map(|event| owner.listen(node.as_ref(), event))
            .collect();
        let weak = Rc::downgrade(owner);
        let mutations = RegionMutations::new(&owner.view, &node, move || {
            if let Some(owner) = weak.upgrade() {
                owner.sync_children();
            }
        });
        Self {
            node,
            children: Vec::new(),
            _resize: resize,
            _listeners: listeners,
            _mutations: mutations,
        }
    }
}

struct RegionMutations {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl RegionMutations {
    fn new(view: &Window, root: &Element, callback: impl Fn() + 'static) -> Option<Self> {
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let observer = Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
            .ok()?
            .unchecked_into();
        let observation = Self {
            observer,
            _callback: callback,
        };
        let options = Object::new();
        for name in ["subtree", "childList", "characterData", "attributes"] {
            let _ = Reflect::set(&options, &name.into(), &JsValue::TRUE);
        }
        let filter = ["class", "dir", "hidden", "style"]
            .into_iter()
            .map(JsValue::from_str)
            .collect::<Array>();
        let _ = Reflect::set(&options, &"attributeFilter".into(), &filter);
        observation.observer.observe(root, &options).ok()?;
        Some(observation)
    }
}

impl Drop for RegionMutations {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn object_property(object: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(object, &name.into())
        .ok()
        .filter(JsValue::is_object)
}
