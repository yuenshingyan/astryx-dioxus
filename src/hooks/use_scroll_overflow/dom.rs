use std::cell::RefCell;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element as DomElement, EventTarget, Node, Window};

use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

#[path = "edges.rs"]
mod edges;

use self::edges::{TOLERANCE, scroll_edges};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type MutationRecord;

    #[wasm_bindgen(method, getter, structural)]
    fn target(this: &MutationRecord) -> Node;

    #[wasm_bindgen(method, getter, structural, js_name = "type")]
    fn kind(this: &MutationRecord) -> String;

    #[wasm_bindgen(extends = DomElement, js_name = Element)]
    type ScrollElement;

    // web-sys's stable scroll_left getter truncates subpixel scroll positions.
    #[wasm_bindgen(method, getter, structural, js_name = scrollLeft)]
    fn scroll_left(this: &ScrollElement) -> f64;

    #[wasm_bindgen(extends = EventTarget, js_name = EventTarget)]
    type ListeningTarget;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn add_with_options(
        this: &ListeningTarget,
        event: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

type EdgeState = [bool; 3];

struct Listener {
    target: EventTarget,
    event: &'static str,
    callback: Closure<dyn Fn()>,
}

impl Listener {
    fn new(
        target: &EventTarget,
        event: &'static str,
        is_passive: bool,
        callback: impl Fn() + 'static,
    ) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        let handler = callback.as_js_value().unchecked_ref();
        if is_passive {
            let options = Object::new();
            let _ = Reflect::set(&options, &"passive".into(), &JsValue::TRUE);
            target
                .unchecked_ref::<ListeningTarget>()
                .add_with_options(event, handler, &options)
                .ok()?;
        } else {
            target
                .add_event_listener_with_callback(event, handler)
                .ok()?;
        }
        Some(Self {
            target: target.clone(),
            event,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(
            self.event,
            self.callback.as_js_value().unchecked_ref(),
        );
    }
}

struct AncestorObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl AncestorObservation {
    fn new(view: &Window, root: &DomElement, callback: impl Fn(Array) + 'static) -> Option<Self> {
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let args = Array::of1(callback.as_js_value());
        let observation = Self {
            observer: Reflect::construct(&constructor, &args)
                .ok()?
                .unchecked_into(),
            _callback: callback,
        };
        let options = Object::new();
        let filter = ["class", "style", "dir"]
            .into_iter()
            .map(JsValue::from_str)
            .collect::<Array>();
        let _ = Reflect::set(&options, &"childList".into(), &JsValue::TRUE);
        let _ = Reflect::set(&options, &"attributes".into(), &JsValue::TRUE);
        let _ = Reflect::set(&options, &"attributeFilter".into(), &filter);
        let parent_or_host = |node: &Node| {
            node.parent_node().or_else(|| {
                let host = Reflect::get(node.as_ref(), &"host".into()).ok()?;
                host.is_object().then(|| host.unchecked_into())
            })
        };
        // Watch only the ancestor chain, including across a shadow root.
        let root_node: &Node = root.as_ref();
        for node in std::iter::successors(Some(root_node.clone()), parent_or_host) {
            observation.observer.observe(&node, &options).ok()?;
        }
        Some(observation)
    }
}

impl Drop for AncestorObservation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

struct Subscriptions {
    sizes: Option<ResizeObservation>,
    children: Vec<DomElement>,
    _mutations: Option<AncestorObservation>,
    _on_scroll: Option<Listener>,
    _on_resize: Option<Listener>,
}

struct ScrollOverflowObserver {
    root: DomElement,
    view: Window,
    subscriptions: RefCell<Option<Subscriptions>>,
    report: Signal<EdgeState>,
}

impl ScrollOverflowObserver {
    fn new(root: DomElement, report: Signal<EdgeState>) -> Option<Rc<Self>> {
        let Some(view) = root
            .owner_document()
            .and_then(|document| document.default_view())
        else {
            publish(report, [false; 3]);
            return None;
        };
        let owner = Rc::new_cyclic(|owner: &Weak<Self>| {
            let size_owner = owner.clone();
            let sizes = ResizeObservation::new(&view, move |_| {
                if let Some(owner) = size_owner.upgrade() {
                    owner.measure(false);
                }
            });
            let mutation_owner = owner.clone();
            let mutations = AncestorObservation::new(&view, &root, move |records| {
                if let Some(owner) = mutation_owner.upgrade() {
                    owner.mutated(&records);
                }
            });
            let scroll_owner = owner.clone();
            let on_scroll = Listener::new(root.as_ref(), "scroll", true, move || {
                if let Some(owner) = scroll_owner.upgrade() {
                    owner.measure(true);
                }
            });
            let viewport_owner = owner.clone();
            let on_resize = Listener::new(view.as_ref(), "resize", false, move || {
                if let Some(owner) = viewport_owner.upgrade() {
                    owner.measure(false);
                }
            });
            if let Some(sizes) = &sizes {
                sizes.observe(&root, ResizeBox::Content);
            }
            Self {
                root,
                view,
                subscriptions: RefCell::new(Some(Subscriptions {
                    sizes,
                    children: Vec::new(),
                    _mutations: mutations,
                    _on_scroll: on_scroll,
                    _on_resize: on_resize,
                })),
                report,
            }
        });
        owner.follow_children();
        if !owner.measure(false) {
            publish(report, [false; 3]);
        }
        Some(owner)
    }

    fn follow_children(&self) {
        let mut subscriptions = self.subscriptions.borrow_mut();
        let Some(subscriptions) = subscriptions.as_mut() else {
            return;
        };
        let Some(sizes) = &subscriptions.sizes else {
            return;
        };
        let children: Vec<_> = std::iter::successors(
            self.root.first_element_child(),
            DomElement::next_element_sibling,
        )
        .collect();
        for child in &subscriptions.children {
            if !children.contains(child) {
                sizes.unobserve(child);
            }
        }
        for child in &children {
            if !subscriptions.children.contains(child) {
                sizes.observe(child, ResizeBox::Border);
            }
        }
        subscriptions.children = children;
    }

    fn mutated(&self, records: &Array) {
        let mut should_follow = false;
        let mut should_measure = !self.root.is_connected();
        for record in records.iter() {
            let record: MutationRecord = record.unchecked_into();
            let is_root = record.target().is_same_node(Some(&self.root));
            let kind = record.kind();
            should_follow |= is_root && kind == "childList";
            should_measure |= is_root || kind == "attributes";
        }
        if should_follow {
            self.follow_children();
        }
        if should_measure {
            self.measure(false);
        }
    }

    fn measure(&self, is_scroll: bool) -> bool {
        if !self.root.is_connected() {
            self.subscriptions.borrow_mut().take();
            publish(self.report, [false; 3]);
            return true;
        }
        if !is_scroll && !is_rendered(&self.root) {
            return false;
        }
        let range = f64::from(self.root.scroll_width()) - f64::from(self.root.client_width());
        if range <= TOLERANCE {
            publish(self.report, [false; 3]);
            return true;
        }
        let is_rtl = self
            .view
            .get_computed_style(&self.root)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("direction").ok())
            .is_some_and(|direction| direction == "rtl");
        let offset = self.root.unchecked_ref::<ScrollElement>().scroll_left();
        publish(self.report, scroll_edges(range, offset, is_rtl));
        true
    }
}

fn is_rendered(root: &DomElement) -> bool {
    let method = Reflect::get(root.as_ref(), &"checkVisibility".into())
        .ok()
        .and_then(|method| method.dyn_into::<Function>().ok());
    method
        .and_then(|method| method.call0(root.as_ref()).ok())
        .and_then(|value| value.as_bool())
        != Some(false)
}

fn publish(mut report: Signal<EdgeState>, next: EdgeState) {
    if *report.peek() != next {
        report.set(next);
    }
}

pub(super) fn use_controller() -> (EventHandler<MountedEvent>, EdgeState) {
    let edges = use_signal(|| [false; 3]);
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Rc<ScrollOverflowObserver>>)));
    let mounted = binding.clone();
    let scroll_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        mounted.borrow_mut().take();
        *mounted.borrow_mut() = ScrollOverflowObserver::new(root.clone(), edges);
    });
    use_drop(move || {
        binding.borrow_mut().take();
    });
    (scroll_ref, edges())
}
