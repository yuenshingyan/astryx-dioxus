use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, EventTarget, Node, Window};

use super::bindings::{ScrollWindow, supports_condition};
use super::pan::Pan;

#[wasm_bindgen]
extern "C" {
    type TouchWindow;
    type VisualViewport;
    type PointerQuery;
    type TouchEvent;
    type TouchList;
    type Touch;
    type FlatNode;
    type ScrollOffset;

    #[wasm_bindgen(js_name = Object)]
    type ListenerOptions;

    #[wasm_bindgen(constructor)]
    fn new() -> ListenerOptions;

    #[wasm_bindgen(method, setter = "capture", structural)]
    fn set_capture(this: &ListenerOptions, capture: bool);

    #[wasm_bindgen(method, setter = "passive", structural)]
    fn set_passive(this: &ListenerOptions, passive: bool);

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn add_touch_listener(
        this: &TouchWindow,
        name: &str,
        callback: &JsValue,
        options: &ListenerOptions,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = matchMedia)]
    fn match_media(this: &TouchWindow, query: &str) -> Result<Option<PointerQuery>, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn add_change_listener(
        this: &PointerQuery,
        name: &str,
        callback: &JsValue,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = removeEventListener)]
    fn remove_change_listener(
        this: &PointerQuery,
        name: &str,
        callback: &JsValue,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = addListener)]
    fn add_legacy_listener(this: &PointerQuery, callback: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = removeListener)]
    fn remove_legacy_listener(this: &PointerQuery, callback: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(method, getter, structural)]
    fn matches(this: &PointerQuery) -> bool;

    #[wasm_bindgen(method, getter, structural, js_name = visualViewport)]
    fn visual_viewport(this: &TouchWindow) -> Option<VisualViewport>;

    #[wasm_bindgen(method, getter, structural)]
    fn scale(this: &VisualViewport) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn touches(this: &TouchEvent) -> Option<TouchList>;

    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &TouchList) -> u32;

    #[wasm_bindgen(method, structural)]
    fn item(this: &TouchList, index: u32) -> Option<Touch>;

    #[wasm_bindgen(method, getter, structural)]
    fn identifier(this: &Touch) -> i32;

    #[wasm_bindgen(method, getter, structural, js_name = clientX)]
    fn client_x(this: &Touch) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = clientY)]
    fn client_y(this: &Touch) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = assignedSlot)]
    fn assigned_slot(this: &FlatNode) -> Option<Node>;

    #[wasm_bindgen(method, getter, structural)]
    fn host(this: &FlatNode) -> Option<Node>;

    #[wasm_bindgen(method, getter, structural, js_name = scrollLeft)]
    fn scroll_left(this: &ScrollOffset) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = scrollTop)]
    fn scroll_top(this: &ScrollOffset) -> f64;
}

type TouchListeners = Rc<RefCell<Option<Vec<TouchListener>>>>;

pub(super) struct TouchGuard {
    _pointer_subscription: PointerSubscription,
    // Drop the pointer subscription before releasing the currently armed listeners.
    _listeners: TouchListeners,
}

impl TouchGuard {
    pub(super) fn install(document: &Document, view: &Window) -> Option<Self> {
        let pointer = Rc::new(
            view.unchecked_ref::<TouchWindow>()
                .match_media("(pointer: coarse)")
                .ok()
                .flatten()?,
        );
        let context = Rc::new(TouchContext {
            document: document.clone(),
            view: view.clone(),
            gesture: RefCell::new(None),
        });
        let listeners = TouchListeners::default();
        let listener_state = Rc::clone(&listeners);
        let listener_pointer = Rc::clone(&pointer);
        let listener_context = Rc::clone(&context);
        let callback = Closure::own_assert_unwind_safe(move || {
            sync_listeners(&listener_pointer, &listener_context, &listener_state);
        });
        let subscription = PointerSubscription::listen(Rc::clone(&pointer), callback);
        sync_listeners(&pointer, &context, &listeners);
        Some(Self {
            _pointer_subscription: subscription,
            _listeners: listeners,
        })
    }
}

fn sync_listeners(pointer: &PointerQuery, context: &Rc<TouchContext>, listeners: &TouchListeners) {
    let mut listeners = listeners.borrow_mut();
    if !pointer.matches() {
        *listeners = None;
        *context.gesture.borrow_mut() = None;
    } else if listeners.is_none() {
        *listeners = [
            TouchPhase::Start,
            TouchPhase::End,
            TouchPhase::Cancel,
            TouchPhase::Move,
        ]
        .into_iter()
        .map(|phase| TouchListener::listen(context, phase))
        .collect();
    }
}

enum PointerRegistration {
    Change,
    Legacy,
    Unavailable,
}

struct PointerSubscription {
    pointer: Rc<PointerQuery>,
    callback: Closure<dyn Fn()>,
    registration: PointerRegistration,
}

impl PointerSubscription {
    fn listen(pointer: Rc<PointerQuery>, callback: Closure<dyn Fn()>) -> Self {
        let function = callback.as_js_value();
        let registration = if pointer.add_change_listener("change", function).is_ok() {
            PointerRegistration::Change
        } else if pointer.add_legacy_listener(function).is_ok() {
            PointerRegistration::Legacy
        } else {
            PointerRegistration::Unavailable
        };
        Self {
            pointer,
            callback,
            registration,
        }
    }
}

impl Drop for PointerSubscription {
    fn drop(&mut self) {
        let callback = self.callback.as_js_value();
        let _ = match self.registration {
            PointerRegistration::Change => self.pointer.remove_change_listener("change", callback),
            PointerRegistration::Legacy => self.pointer.remove_legacy_listener(callback),
            PointerRegistration::Unavailable => return,
        };
    }
}

#[derive(Clone, Copy)]
enum TouchPhase {
    Start,
    End,
    Cancel,
    Move,
}

impl TouchPhase {
    fn event_name(self) -> &'static str {
        match self {
            Self::Start => "touchstart",
            Self::End => "touchend",
            Self::Cancel => "touchcancel",
            Self::Move => "touchmove",
        }
    }
}

struct TouchListener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(Event)>,
}

impl TouchListener {
    fn listen(context: &Rc<TouchContext>, phase: TouchPhase) -> Option<Self> {
        let context = Rc::clone(context);
        let view = context.view.clone();
        let callback: Closure<dyn Fn(Event)> = Closure::own_assert_unwind_safe(move |event| {
            context.handle_event(phase, event);
        });
        let name = phase.event_name();
        let options = ListenerOptions::new();
        options.set_capture(true);
        // WebKit needs a blocking touchmove listener registered before the first touch.
        options.set_passive(!matches!(phase, TouchPhase::Move));
        view.unchecked_ref::<TouchWindow>()
            .add_touch_listener(name, callback.as_js_value(), &options)
            .ok()?;
        Some(Self {
            target: view.unchecked_into(),
            name,
            callback,
        })
    }
}

impl Drop for TouchListener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
            true,
        );
    }
}

struct TouchContext {
    document: Document,
    view: Window,
    gesture: RefCell<Option<Gesture>>,
}

struct Gesture {
    id: i32,
    x: f64,
    y: f64,
    origin: Option<Node>,
    decision: PanDecision,
}

enum PanDecision {
    Pending,
    Allow,
    Block,
}

impl TouchContext {
    fn handle_event(&self, phase: TouchPhase, event: Event) {
        let Some(touches) = event.unchecked_ref::<TouchEvent>().touches() else {
            return;
        };
        match phase {
            TouchPhase::Start => {
                if let Some(finger) = single_touch(&touches) {
                    let origin = event
                        .composed_path()
                        .get(0)
                        .dyn_into()
                        .ok()
                        .or_else(|| event.target().and_then(|target| target.dyn_into().ok()));
                    *self.gesture.borrow_mut() = Some(Gesture {
                        id: finger.identifier(),
                        x: finger.client_x(),
                        y: finger.client_y(),
                        origin,
                        decision: PanDecision::Pending,
                    });
                }
            }
            TouchPhase::End | TouchPhase::Cancel => {
                let mut gesture = self.gesture.borrow_mut();
                if gesture.as_ref().is_some_and(|gesture| {
                    !(0..touches.length())
                        .filter_map(|index| touches.item(index))
                        .any(|finger| finger.identifier() == gesture.id)
                }) {
                    *gesture = None;
                }
            }
            TouchPhase::Move => {
                if let Some(finger) = single_touch(&touches) {
                    self.handle_move(&event, &finger);
                }
            }
        }
    }

    fn handle_move(&self, event: &Event, finger: &Touch) {
        let mut gesture = self.gesture.borrow_mut();
        let Some(gesture) = gesture.as_mut() else {
            return;
        };
        let is_zoomed = self
            .view
            .unchecked_ref::<TouchWindow>()
            .visual_viewport()
            .is_some_and(|viewport| viewport.scale() > 1.0);
        if finger.identifier() != gesture.id || is_zoomed {
            return;
        }
        if matches!(gesture.decision, PanDecision::Pending) {
            let Some(pan) = Pan::from_displacement(
                finger.client_x() - gesture.x,
                finger.client_y() - gesture.y,
            ) else {
                return;
            };
            gesture.decision =
                if pan_is_absorbed(&self.document, &self.view, gesture.origin.clone(), pan) {
                    PanDecision::Allow
                } else {
                    PanDecision::Block
                };
        }
        if matches!(gesture.decision, PanDecision::Block) && event.cancelable() {
            event.prevent_default();
        }
    }
}

fn single_touch(touches: &TouchList) -> Option<Touch> {
    (touches.length() == 1).then(|| touches.item(0)).flatten()
}

fn flat_parent(node: &Node) -> Option<Node> {
    node.unchecked_ref::<FlatNode>()
        .assigned_slot()
        .or_else(|| {
            let parent = node.parent_node()?;
            if parent.node_type() == Node::DOCUMENT_FRAGMENT_NODE {
                parent.unchecked_ref::<FlatNode>().host().or(Some(parent))
            } else {
                Some(parent)
            }
        })
}

fn pan_is_absorbed(document: &Document, view: &Window, origin: Option<Node>, pan: Pan) -> bool {
    let root = document.document_element();
    let body = document.body().map(Element::from);
    let scroller = document.scrolling_element();
    let view: &ScrollWindow = view.unchecked_ref();
    for node in std::iter::successors(origin, flat_parent) {
        let Some(element) = node.dyn_ref::<Element>() else {
            continue;
        };
        if element
            .matches("input[type=\"range\"]:not(:disabled)")
            .unwrap_or(false)
        {
            return true;
        }
        if [root.as_ref(), body.as_ref(), scroller.as_ref()].contains(&Some(element)) {
            break;
        }
        let Some(style) = view.computed_style(element).ok().flatten() else {
            continue;
        };
        let (overflow, behavior, extent, offset) = match pan {
            Pan::Vertical(_) => (
                "overflow-y",
                "overscroll-behavior-y",
                element.scroll_height() - element.client_height(),
                element.unchecked_ref::<ScrollOffset>().scroll_top(),
            ),
            Pan::Horizontal(_) => (
                "overflow-x",
                "overscroll-behavior-x",
                element.scroll_width() - element.client_width(),
                element.unchecked_ref::<ScrollOffset>().scroll_left(),
            ),
        };
        if matches!(
            style.value(overflow).as_str(),
            "auto" | "scroll" | "overlay"
        ) && pan.is_absorbed(
            f64::from(extent),
            offset,
            style.value("direction") == "rtl",
            matches!(style.value(behavior).as_str(), "contain" | "none"),
        ) {
            return true;
        }
        // Fixed and top-layer elements chain to the viewport rather than a DOM ancestor.
        if style.value("position") == "fixed"
            || [
                (":modal", "selector(:modal)"),
                (":popover-open", "selector(:popover-open)"),
            ]
            .into_iter()
            .any(|(selector, condition)| {
                supports_condition(condition).unwrap_or(false)
                    && element.matches(selector).unwrap_or(false)
            })
        {
            break;
        }
    }
    false
}
