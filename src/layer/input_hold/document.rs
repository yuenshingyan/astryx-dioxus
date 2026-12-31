use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Reflect};
use web_sys::{Document, Element, Event, Node, Window};

use crate::utils::flat_tree::contains_along_flat_tree;
use crate::utils::input_stream::{
    InputClaim, InputSubscription, InputSubscriptionOptions, get_down_presses, subscribe_input,
};
use crate::utils::node_type::is_node;
use crate::utils::touch_end_mark::mark_touch_end_cancelled;

use super::policy::HeldPresses;
use super::shield::Shield;
use super::{InputHoldScope, REGISTRY, is_input_shield, is_mouse_last};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Window)]
    type ClockWindow;

    #[wasm_bindgen(method, structural, getter)]
    fn performance(this: &ClockWindow) -> Clock;

    type Clock;

    #[wasm_bindgen(method, structural)]
    fn now(this: &Clock) -> f64;
}

struct Layer {
    element: Element,
    entries: Vec<(Rc<()>, InputHoldScope)>,
    shield: Shield,
}

impl Layer {
    fn holds_press_at(&self, target: &JsValue) -> bool {
        self.entries
            .iter()
            .any(|(_, scope)| *scope == InputHoldScope::Viewport)
            || (is_node(target) && contains_along_flat_tree(&self.element, target.unchecked_ref()))
    }
}

/// The document registry owns one controller, including while it drains held
/// presses. Subscriptions and timeout callbacks hold weak references to it.
pub(super) struct DocumentHold {
    document: Document,
    view: Option<Window>,
    layers: Vec<Layer>,
    presses: HeldPresses,
    subscriptions: Vec<InputSubscription>,
    timeout: Option<TailTimeout>,
}

impl DocumentHold {
    pub(super) fn register(doc: &Document) -> Array {
        let hold = Rc::new(RefCell::new(Self {
            document: doc.clone(),
            view: doc.default_view(),
            layers: Vec::new(),
            presses: HeldPresses::default(),
            subscriptions: Vec::new(),
            timeout: None,
        }));
        let controller = hold.clone();
        let begin: Closure<dyn Fn(Element, bool) -> Result<JsValue, JsValue>> =
            Closure::own_aborting(move |layer, is_full| Self::begin(&controller, layer, is_full));
        let contains: Closure<dyn Fn(Node) -> bool> = Closure::own_aborting(move |target| {
            Self::prune(&hold);
            hold.borrow()
                .layers
                .iter()
                .any(|layer| contains_along_flat_tree(&layer.element, &target))
        });
        let entry = Array::new();
        entry.push(&begin.into_js_value());
        entry.push(&contains.into_js_value());
        entry
    }

    fn begin(
        owner: &Rc<RefCell<Self>>,
        element: Element,
        is_full: bool,
    ) -> Result<JsValue, JsValue> {
        let ticket = Rc::new(());
        let top_layer = match Self::add_layer(owner, element, is_full, ticket.clone()) {
            Ok(top_layer) => top_layer,
            Err(error) => {
                Self::settle(owner);
                return Err(error);
            }
        };
        let current = Rc::downgrade(owner);
        let release: Closure<dyn FnMut()> = Closure::once_aborting(move || {
            if let Some(owner) = current.upgrade() {
                Self::remove_entry(&owner, &ticket);
            }
        });
        // Native showPopover can dispatch beforetoggle. Publish the stacked
        // hold and leave the RefCell before calling out to browser listeners.
        if let Some(target) = top_layer {
            Shield::show_top_layer(&target);
        }
        Ok(release.into_js_value())
    }

    fn add_layer(
        owner: &Rc<RefCell<Self>>,
        element: Element,
        is_full: bool,
        ticket: Rc<()>,
    ) -> Result<Option<Element>, JsValue> {
        let mut hold = owner.borrow_mut();
        hold.prune_layers();
        let index = hold
            .layers
            .iter()
            .position(|layer| layer.element == element);
        let needs_shield = index.is_none_or(|index| is_full && !hold.layers[index].shield.is_full);
        let shield = if needs_shield {
            let mut shield = Shield::new(&element, is_full, is_mouse_last(&hold.document))?;
            if let Some(view) = &hold.view {
                if is_full {
                    // The stream already saw these downs. Do not punch a hole
                    // for a press we swallowed on behalf of an earlier layer.
                    shield.press_openings = get_down_presses(view)
                        .into_iter()
                        .map(|(id, _)| id as i32)
                        .filter(|&id| !hold.presses.has_pointer(id))
                        .collect();
                }
                shield.update_openings(view);
            }
            Some(shield)
        } else {
            None
        };
        if hold.subscriptions.is_empty()
            && let Some(view) = &hold.view
        {
            hold.subscriptions = Self::subscribe(owner, view)?;
        }
        hold.timeout = None;
        let scope = if is_full {
            InputHoldScope::Viewport
        } else {
            InputHoldScope::Surface
        };
        let top_layer = shield.as_ref().and_then(Shield::top_layer_target);
        if let Some(index) = index {
            let layer = &mut hold.layers[index];
            if let Some(shield) = shield {
                layer.shield = shield;
            }
            layer.entries.push((ticket, scope));
            if let Some(view) = &hold.view {
                hold.layers[index].shield.update_openings(view);
            }
        } else if let Some(shield) = shield {
            hold.layers.push(Layer {
                element,
                entries: vec![(ticket, scope)],
                shield,
            });
        }
        Ok(top_layer)
    }

    fn remove_entry(owner: &Rc<RefCell<Self>>, ticket: &Rc<()>) {
        let removed = {
            let mut hold = owner.borrow_mut();
            if let Some(index) = hold.layers.iter().position(|layer| {
                layer
                    .entries
                    .iter()
                    .any(|(entry, _)| Rc::ptr_eq(entry, ticket))
            }) {
                let layer = &mut hold.layers[index];
                layer
                    .entries
                    .retain(|(entry, _)| !Rc::ptr_eq(entry, ticket));
                if layer.entries.is_empty() {
                    hold.layers.remove(index);
                }
                hold.prune_layers();
                true
            } else {
                // Settlement from a detached/replaced layer cannot affect
                // a later presentation, including a reinserted element.
                false
            }
        };
        if removed {
            Self::settle(owner);
        }
    }

    fn prune(owner: &Rc<RefCell<Self>>) {
        if owner.borrow_mut().prune_layers() {
            Self::settle(owner);
        }
    }

    fn prune_layers(&mut self) -> bool {
        let previous = self.layers.len();
        self.layers.retain(|layer| {
            layer.element.is_connected()
                && layer.element.owner_document().as_ref() == Some(&self.document)
        });
        self.layers.len() != previous
    }

    fn settle(owner: &Rc<RefCell<Self>>) {
        let mut hold = owner.borrow_mut();
        if !hold.layers.is_empty() {
            return;
        }
        hold.timeout = None;
        if let Some(view) = hold.view.as_ref()
            && let Some(wait) = hold.presses.tail_delay(now(view))
        {
            let current = Rc::downgrade(owner);
            if let Ok(timeout) = TailTimeout::new(view, wait, move || {
                if let Some(owner) = current.upgrade() {
                    owner.borrow_mut().stop();
                }
            }) {
                hold.timeout = Some(timeout);
                return;
            }
        }
        hold.stop();
    }

    fn stop(&mut self) {
        REGISTRY.with(|registry| registry.documents.delete(&self.document));
        self.timeout = None;
        self.subscriptions.clear();
    }

    fn subscribe(
        owner: &Rc<RefCell<Self>>,
        view: &Window,
    ) -> Result<Vec<InputSubscription>, JsValue> {
        INPUTS
            .iter()
            .map(|&(name, kind, can_cancel)| {
                let current = Rc::downgrade(owner);
                subscribe_input(
                    view,
                    name,
                    move |event| {
                        let Some(owner) = current.upgrade() else {
                            return Ok(InputClaim::Continue);
                        };
                        Self::prune(&owner);
                        let mut hold = owner.borrow_mut();
                        let (claim, should_settle) = hold.on_input(kind, &event);
                        drop(hold);
                        if should_settle {
                            Self::settle(&owner);
                        }
                        Ok(claim)
                    },
                    InputSubscriptionOptions {
                        can_cancel,
                        is_first: true,
                    },
                )
            })
            .collect()
    }

    fn on_input(&mut self, kind: InputKind, event: &Event) -> (InputClaim, bool) {
        let Some(view) = self.view.as_ref() else {
            return (InputClaim::Continue, false);
        };
        match kind {
            InputKind::Pointer(phase) => self.on_pointer(event, phase),
            InputKind::Touch(phase) => self.on_touch(event, phase),
            InputKind::Press => {
                let detail = property(event.as_ref(), "detail").as_f64();
                let pointer = PointerKind::of(event);
                if detail != Some(0.0)
                    && matches!(pointer, PointerKind::Held | PointerKind::Unspecified)
                    && self.presses.claims_compatibility_press(now(view))
                {
                    (claim(event, true), false)
                } else {
                    (InputClaim::Continue, false)
                }
            }
        }
    }

    fn on_pointer(&mut self, event: &Event, phase: Phase) -> (InputClaim, bool) {
        let Some(view) = self.view.as_ref() else {
            return (InputClaim::Continue, false);
        };
        let Some(id) = property(event.as_ref(), "pointerId")
            .as_f64()
            .map(|id| id as i32)
        else {
            return (InputClaim::Continue, false);
        };
        let pointer = PointerKind::of(event);
        let is_held = self.presses.has_pointer(id);
        if pointer == PointerKind::Held && phase != Phase::Start && !is_held {
            for layer in &mut self.layers {
                let openings = &mut layer.shield.press_openings;
                if openings.contains(&id) {
                    if phase.is_end() {
                        openings.retain(|&opening| opening != id);
                    }
                    layer.shield.update_openings(view);
                }
            }
        }
        let follows = match pointer {
            PointerKind::Held => matches!(phase, Phase::Start | Phase::Move),
            PointerKind::Mouse => {
                phase == Phase::Move && property(event.as_ref(), "buttons").as_f64() == Some(0.0)
            }
            _ => false,
        };
        if follows {
            for layer in &self.layers {
                layer
                    .shield
                    .follow_pointer(pointer == PointerKind::Mouse, view);
            }
        }
        if phase == Phase::Start {
            let target = press_target(event, None);
            let should_hold = pointer == PointerKind::Held && self.holds_press_at(&target);
            self.presses.pointer_started(id, should_hold);
            if !should_hold {
                return (InputClaim::Continue, true);
            }
            if event.is_trusted()
                && !(is_node(&target) && is_input_shield(target.unchecked_ref()))
                && let Some(top) = self.layers.last()
            {
                top.shield.capture_pointer(id);
            }
        } else if !is_held {
            return (InputClaim::Continue, false);
        }
        if phase.is_end() {
            self.presses.pointer_ended(id, now(view));
        }
        (claim(event, true), phase.is_end())
    }

    fn on_touch(&mut self, event: &Event, phase: Phase) -> (InputClaim, bool) {
        let changed = touch_list(event, "changedTouches");
        let ids: Vec<_> = changed
            .iter()
            .filter_map(|touch| touch_id(&touch))
            .collect();
        if phase == Phase::Start {
            self.presses.retain_live_touches(
                touch_list(event, "touches")
                    .iter()
                    .filter_map(|touch| touch_id(&touch)),
            );
            let held: Vec<_> = changed
                .iter()
                .filter_map(|touch| {
                    let target = press_target(event, Some(property(&touch, "target")));
                    self.holds_press_at(&target)
                        .then(|| touch_id(&touch))
                        .flatten()
                })
                .collect();
            self.presses.touches_started(&ids, &held);
            return if held.is_empty() {
                (InputClaim::Continue, true)
            } else {
                // Keep touchstart passive so native pinch zoom stays available.
                (claim(event, false), false)
            };
        }
        if !ids.iter().any(|&id| self.presses.has_touch(id)) {
            return (InputClaim::Continue, false);
        }
        if phase == Phase::Move {
            // A single finger pans nothing. Two may still pinch-zoom.
            return (
                claim(event, touch_list(event, "touches").length() == 1),
                false,
            );
        }
        if let Some(view) = self.view.as_ref() {
            self.presses.touches_ended(&ids, now(view));
        }
        (claim(event, phase == Phase::End), true)
    }

    fn holds_press_at(&self, target: &JsValue) -> bool {
        self.layers.iter().any(|layer| layer.holds_press_at(target))
    }
}

#[derive(Clone, Copy)]
enum InputKind {
    Pointer(Phase),
    Touch(Phase),
    Press,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Start,
    Move,
    End,
    Cancel,
}

impl Phase {
    fn is_end(self) -> bool {
        matches!(self, Self::End | Self::Cancel)
    }
}

const INPUTS: &[(&str, InputKind, bool)] = &[
    ("pointerdown", InputKind::Pointer(Phase::Start), true),
    ("pointermove", InputKind::Pointer(Phase::Move), true),
    ("pointerup", InputKind::Pointer(Phase::End), true),
    ("pointercancel", InputKind::Pointer(Phase::Cancel), true),
    ("touchstart", InputKind::Touch(Phase::Start), false),
    ("touchmove", InputKind::Touch(Phase::Move), true),
    ("touchend", InputKind::Touch(Phase::End), true),
    ("touchcancel", InputKind::Touch(Phase::Cancel), false),
    ("mousedown", InputKind::Press, true),
    ("mouseup", InputKind::Press, true),
    ("click", InputKind::Press, true),
    ("auxclick", InputKind::Press, true),
    ("dblclick", InputKind::Press, true),
    ("contextmenu", InputKind::Press, true),
];

#[derive(PartialEq, Eq)]
enum PointerKind {
    Held,
    Mouse,
    Unspecified,
    Other,
}

impl PointerKind {
    fn of(event: &Event) -> Self {
        match property(event.as_ref(), "pointerType")
            .as_string()
            .as_deref()
        {
            Some("touch" | "pen") => Self::Held,
            Some("mouse") => Self::Mouse,
            None | Some("") => Self::Unspecified,
            Some(_) => Self::Other,
        }
    }
}

fn claim(event: &Event, should_cancel: bool) -> InputClaim {
    if should_cancel && event.cancelable() {
        if event.type_() == "touchend" {
            mark_touch_end_cancelled();
        }
        event.prevent_default();
    }
    event.stop_immediate_propagation();
    InputClaim::Claim
}

fn press_target(event: &Event, touch_target: Option<JsValue>) -> JsValue {
    // Window capture sees the retargeted shadow host. Unwrap that event
    // target, but respect a distinct target from a grouped touch event.
    let event_target = event.target().map_or(JsValue::NULL, JsValue::from);
    if let Some(target) = touch_target
        && target != event_target
    {
        return target;
    }
    event.composed_path().get_checked(0).unwrap_or(event_target)
}

fn touch_list(event: &Event, name: &str) -> Array {
    let value = property(event.as_ref(), name);
    if value.is_object() {
        Array::from(&value)
    } else {
        Array::new()
    }
}

fn touch_id(touch: &JsValue) -> Option<i32> {
    property(touch, "identifier").as_f64().map(|id| id as i32)
}

fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn now(view: &Window) -> f64 {
    view.unchecked_ref::<ClockWindow>().performance().now()
}

struct TailTimeout {
    view: Window,
    id: i32,
    _callback: Closure<dyn Fn()>,
}

impl TailTimeout {
    fn new(view: &Window, wait: f64, expire: impl Fn() + 'static) -> Result<Self, JsValue> {
        let callback: Closure<dyn Fn()> = Closure::own_aborting(expire);
        let id = view.set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            wait as i32,
        )?;
        Ok(Self {
            view: view.clone(),
            id,
            _callback: callback,
        })
    }
}

impl Drop for TailTimeout {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.id);
    }
}
