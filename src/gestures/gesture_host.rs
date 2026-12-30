//! Rust DOM adapter for Astryx `gestures/GestureHost.ts` at
//! 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

mod dom;
mod presentation;
mod style;
mod timer;

pub(crate) use self::dom::input as pointer_input;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Function, Reflect, WeakSet};
use web_sys::{Document, Element, Event, EventTarget, MouseEvent, MouseEventInit, Node, Window};

use crate::layer::input_hold::holds_touch;
use crate::motion::presentation::offsets::{
    WatchPresented, presented_elements, watch_presented_elements,
};
use crate::motion::uikit::gestures::{PRESS_SLOP, TAP_ALLOWABLE_MOVEMENT};
use crate::utils::click_guard::{
    CLICK_GUARD_WINDOW_MS, ClickGuardOptions, arm_click_guard, disarm_click_guard,
    without_click_guard,
};
use crate::utils::coarse_pointer::{PointerSubscription, is_coarse_pointer, watch_coarse_pointer};
use crate::utils::flat_tree::{contains_along_flat_tree, parent_across_shadow};
use crate::utils::input_age::clock_of;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::is_apple_platform::is_apple_platform;
use crate::utils::node_type::{is_element, is_html_element, is_node};
use crate::utils::selection_lock::{
    DragSelectionHold, SelectionRanges, lock_drag_selection, selection_ranges_of,
    starts_on_selectable_text,
};

use self::dom::{
    TouchSnapshot, event_time, input, invoke, landed_on, number, pointer_kind, property,
    same_place, touch_input, touches,
};
use crate::utils::touch_queries::is_ios_webkit;

use self::presentation::presented_target;
use self::style::TouchActionStyle;
use self::timer::Timer;
use super::gesture_arena::{ArenaBeganInput, ArenaReport, GestureArena};
use super::gesture_recognizer::RecognizerId;
use super::host_registry::{attach_existing_host, get_gesture_host, register_gesture_host};
use super::native_scroll::DomNativeScrollProbe;
use super::touch_action::intersect_touch_action;
use super::types::{PanGestureAxis, PanGestureEvent, PointerKind, TouchInput};

struct Registration {
    element: Element,
    listener: Rc<dyn Fn(PanGestureEvent)>,
    is_attached: bool,
}

struct ElementRegistration {
    element: Element,
    style: TouchActionStyle,
    _listeners: Vec<InputSubscription>,
    arm: Option<InputSubscription>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BrowserOwnership {
    Available,
    SelectableText,
    SelectingText,
    Native,
}

struct Contact {
    kind: PointerKind,
    native: TouchSnapshot,
    target: Option<Node>,
    start: TouchInput,
    latest: TouchInput,
    pointer_id: Option<i32>,
    touch_id: Option<i32>,
    is_pointer_fed: bool,
    lift: Option<TouchInput>,
    is_claimed: bool,
    should_suppress_click: bool,
    browser: BrowserOwnership,
    has_judged_uncancelable: bool,
    selection: SelectionRanges,
    drag_hold: Option<DragSelectionHold>,
    _listeners: Vec<InputSubscription>,
    scroll: DomNativeScrollProbe,
}

struct SuppressedClick {
    target: Option<Node>,
    x: f64,
    y: f64,
    until: f64,
}

struct LiftedSelection {
    _hold: DragSelectionHold,
    _timer: Timer,
}

#[derive(Default)]
struct HostState {
    registrations: BTreeMap<RecognizerId, Registration>,
    elements: Vec<ElementRegistration>,
    contacts: BTreeMap<i32, Contact>,
    lifted_selections: BTreeMap<i32, LiftedSelection>,
    pending_pointers: BTreeMap<i32, TouchSnapshot>,
    cancelled_touches: BTreeSet<i32>,
    cancelled_pointers: BTreeMap<i32, PointerKind>,
    page: Vec<InputSubscription>,
    pointer_watch: Option<PointerSubscription>,
    mover_watch: Option<WatchPresented>,
    mover_callback: Option<Closure<dyn Fn()>>,
    mover_blocker: Option<InputSubscription>,
    suppressed: Option<SuppressedClick>,
    click_timer: Option<Timer>,
    is_coarse: bool,
    next_contact: i32,
}

/// One host per owner document. User callbacks are invoked only by `drain`,
/// with neither the arena nor DOM bookkeeping mutably borrowed.
pub(crate) struct GestureHost {
    document: Document,
    view: Window,
    arena: RefCell<GestureArena>,
    state: RefCell<HostState>,
    processed: WeakSet,
    uses_touch_events: bool,
}

/// Crate-private attachment. Detach/drop cancels an in-flight pan exactly once.
pub(crate) struct GestureAttachment {
    owner: AttachmentOwner,
    is_detached: Cell<bool>,
}

enum AttachmentOwner {
    Local {
        host: Rc<GestureHost>,
        recognizer: RecognizerId,
    },
    Remote {
        detach: Function,
        _callback: JsValue,
    },
}

impl GestureAttachment {
    pub(crate) fn detach(&self) -> Result<(), JsValue> {
        if self.is_detached.replace(true) {
            return Ok(());
        }
        match &self.owner {
            AttachmentOwner::Local { host, recognizer } => host.detach(*recognizer),
            AttachmentOwner::Remote { detach, .. } => detach.call0(&JsValue::UNDEFINED).map(|_| ()),
        }
    }

    pub(super) fn remote(detach: Function, callback: JsValue) -> Self {
        Self {
            owner: AttachmentOwner::Remote {
                detach,
                _callback: callback,
            },
            is_detached: Cell::new(false),
        }
    }
}

impl Drop for GestureAttachment {
    fn drop(&mut self) {
        let _ = self.detach();
    }
}

impl GestureHost {
    pub(crate) fn attach(
        element: &Element,
        axis: Option<PanGestureAxis>,
        listener: Rc<dyn Fn(PanGestureEvent)>,
    ) -> Result<GestureAttachment, JsValue> {
        let document = element
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Pan target has no owner document"))?;
        let view = document
            .default_view()
            .ok_or_else(|| JsValue::from_str("Pan document has no browser window"))?;
        if let Some(attachment) = attach_existing_host(&document, element, axis, listener.clone())?
        {
            return Ok(attachment);
        }
        let host = get_gesture_host(&document).unwrap_or_else(|| {
            let host = Rc::new(Self {
                uses_touch_events: Reflect::has(&view, &"ontouchstart".into()).unwrap_or(false),
                document,
                view,
                arena: RefCell::new(GestureArena::default()),
                state: RefCell::new(HostState::default()),
                processed: WeakSet::new(),
            });
            register_gesture_host(&host);
            host
        });
        Self::attach_local(&host, element, axis, listener)
    }

    pub(super) fn attach_local(
        host: &Rc<Self>,
        element: &Element,
        axis: Option<PanGestureAxis>,
        listener: Rc<dyn Fn(PanGestureEvent)>,
    ) -> Result<GestureAttachment, JsValue> {
        if !is_element(element.as_ref())
            || element.owner_document().as_ref() != Some(&host.document)
        {
            return Err(JsValue::from_str(
                "A shared pan target must belong to its gesture host document",
            ));
        }
        let id = host.arena.borrow_mut().attach(axis);
        host.state.borrow_mut().registrations.insert(
            id,
            Registration {
                element: element.clone(),
                listener,
                is_attached: true,
            },
        );
        let result = host
            .ensure_element(element)
            .and_then(|()| host.sync_lifetime());
        if let Err(error) = result {
            let _ = host.detach(id);
            return Err(error);
        }
        Ok(GestureAttachment {
            owner: AttachmentOwner::Local {
                host: host.clone(),
                recognizer: id,
            },
            is_detached: Cell::new(false),
        })
    }

    pub(super) fn document(&self) -> &Document {
        &self.document
    }

    pub(super) fn report_callback_error(&self, error: JsValue) {
        report_error(&self.view, error);
    }

    fn now(&self) -> f64 {
        clock_of(self.document.as_ref()).map_or(0.0, |clock| clock.now())
    }

    fn time(&self, event: &Event) -> f64 {
        event_time(event, clock_of(self.document.as_ref()).as_ref())
    }

    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
        is_passive: bool,
    ) -> Result<InputSubscription, JsValue> {
        let weak = Rc::downgrade(self);
        listen_input(
            target,
            name,
            move |event| {
                if let Some(host) = weak.upgrade() {
                    host.handle(event, !is_passive)?;
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture,
                is_passive,
                ..InputListenerOptions::default()
            },
        )
    }

    fn ensure_element(self: &Rc<Self>, element: &Element) -> Result<(), JsValue> {
        let exists = self
            .state
            .borrow()
            .elements
            .iter()
            .any(|entry| entry.element == *element);
        if !exists {
            let style = TouchActionStyle::new(element)?;
            let listeners = ["touchmove", "touchend"]
                .into_iter()
                .map(|name| self.listen(element.unchecked_ref(), name, false, false))
                .collect::<Result<_, _>>()?;
            self.state.borrow_mut().elements.push(ElementRegistration {
                element: element.clone(),
                style,
                _listeners: listeners,
                arm: None,
            });
        }
        self.refresh_style(element)
    }

    fn refresh_style(&self, element: &Element) -> Result<(), JsValue> {
        let state = self.state.borrow();
        let arena = self.arena.borrow();
        let mut derived = "auto".to_owned();
        for (id, registration) in &state.registrations {
            if registration.element != *element || !registration.is_attached {
                continue;
            }
            if let Some(recognizer) = arena.recognizer(*id) {
                let behavior = recognizer.native_touch_behavior();
                let mut parts = Vec::new();
                if behavior.pan_x {
                    parts.push("pan-x");
                }
                if behavior.pan_y {
                    parts.push("pan-y");
                }
                if behavior.pinch_zoom {
                    parts.push("pinch-zoom");
                }
                let value = if parts.is_empty() {
                    "none".into()
                } else {
                    parts.join(" ")
                };
                derived = intersect_touch_action(&derived, &value);
            }
        }
        if let Some(entry) = state
            .elements
            .iter()
            .find(|entry| entry.element == *element)
        {
            entry.style.update(&derived)?;
        }
        Ok(())
    }

    fn detach(self: &Rc<Self>, id: RecognizerId) -> Result<(), JsValue> {
        let element = {
            let mut state = self.state.borrow_mut();
            let Some(registration) = state.registrations.get_mut(&id) else {
                return Ok(());
            };
            if !registration.is_attached {
                return Ok(());
            }
            registration.is_attached = false;
            registration.element.clone()
        };
        self.arena.borrow_mut().detach(id);
        // Keep the listener through its cancellation. A nested destroy sees an
        // already detached handle, not a borrowed listener or pending detach.
        self.drain()?;
        let (registration, removed) = {
            let mut state = self.state.borrow_mut();
            let registration = state.registrations.remove(&id);
            let removed = if state
                .registrations
                .values()
                .any(|entry| entry.element == element && entry.is_attached)
            {
                None
            } else {
                state
                    .elements
                    .iter()
                    .position(|entry| entry.element == element)
                    .map(|index| state.elements.remove(index))
            };
            (registration, removed)
        };
        drop(removed);
        drop(registration);
        if self
            .state
            .borrow()
            .elements
            .iter()
            .any(|entry| entry.element == element)
        {
            self.refresh_style(&element)?;
        }
        self.sync_lifetime()
    }

    fn participants_at(&self, target: Option<&Node>) -> Vec<RecognizerId> {
        if target.is_some_and(holds_touch) {
            return Vec::new();
        }
        let state = self.state.borrow();
        let mut result = Vec::new();
        let mut current = target.cloned();
        while let Some(node) = current {
            for (id, registration) in &state.registrations {
                if registration.is_attached && registration.element.unchecked_ref::<Node>() == &node
                {
                    result.push(*id);
                }
            }
            current = parent_across_shadow(&node);
        }
        result
    }

    fn drain(self: &Rc<Self>) -> Result<(), JsValue> {
        loop {
            let report = self.arena.borrow_mut().next_report();
            match report {
                Some(ArenaReport::Transition {
                    recognizer,
                    event: Some(event),
                    ..
                }) => {
                    let listener = self
                        .state
                        .borrow()
                        .registrations
                        .get(&recognizer)
                        .map(|registration| registration.listener.clone());
                    if let Some(listener) = listener {
                        listener(event);
                    }
                }
                Some(ArenaReport::Claim {
                    recognizer,
                    touch_ids,
                }) => self.claim(recognizer, &touch_ids)?,
                Some(ArenaReport::Release { touch_ids }) => {
                    let holds: Vec<_> = {
                        let mut state = self.state.borrow_mut();
                        touch_ids
                            .iter()
                            .filter_map(|id| {
                                state.contacts.get_mut(id).and_then(|contact| {
                                    contact.is_claimed = false;
                                    contact.drag_hold.take()
                                })
                            })
                            .collect()
                    };
                    drop(holds);
                }
                Some(ArenaReport::Idle) | Some(ArenaReport::Transition { .. }) => {}
                None => break,
            }
        }
        Ok(())
    }

    fn claim(&self, recognizer: RecognizerId, ids: &[i32]) -> Result<(), JsValue> {
        for id in ids {
            let (kind, elements) = {
                let arena = self.arena.borrow();
                let state = self.state.borrow();
                let kind = arena.touch(*id).map(|touch| touch.pointer_kind);
                let elements: Vec<_> = arena
                    .participants_of(*id)
                    .iter()
                    .filter(|id| {
                        **id == recognizer
                            || arena
                                .recognizer(**id)
                                .is_some_and(|recognizer| recognizer.state.is_active())
                    })
                    .filter_map(|id| {
                        state
                            .registrations
                            .get(id)
                            .map(|registration| registration.element.clone())
                    })
                    .collect();
                (kind, elements)
            };
            let selection = {
                let mut state = self.state.borrow_mut();
                state.contacts.get_mut(id).and_then(|contact| {
                    contact.is_claimed = true;
                    contact.should_suppress_click = true;
                    (kind.is_some_and(|kind| kind != PointerKind::Touch)
                        && contact.drag_hold.is_none())
                    .then(|| contact.selection.clone())
                })
            };
            if let Some(selection) = selection {
                if elements.is_empty() {
                    continue;
                }
                let hold = lock_drag_selection(&elements, &self.view, selection)?;
                if let Some(contact) = self.state.borrow_mut().contacts.get_mut(id) {
                    contact.drag_hold = Some(hold);
                }
            }
        }
        Ok(())
    }

    fn sync_lifetime(self: &Rc<Self>) -> Result<(), JsValue> {
        if self
            .state
            .borrow()
            .registrations
            .values()
            .all(|entry| !entry.is_attached)
        {
            self.cancel_all(false)?;
            // Cancellation listeners can attach again. Never clear resources
            // belonging to a replacement attachment created by such a callback.
            if self
                .state
                .borrow()
                .registrations
                .values()
                .any(|entry| entry.is_attached)
            {
                return self.sync_lifetime();
            }
            let mut old = take(&mut *self.state.borrow_mut());
            let registrations = take(&mut old.registrations);
            drop(old);
            drop(registrations);
            return Ok(());
        }
        if self.state.borrow().pointer_watch.is_none() {
            let weak = Rc::downgrade(self);
            let watch = watch_coarse_pointer(&self.view, move |is_coarse| {
                if let Some(host) = weak.upgrade() {
                    host.state.borrow_mut().is_coarse = is_coarse;
                    let result = if is_coarse {
                        Ok(())
                    } else {
                        host.cancel_all(true)
                    };
                    if let Err(error) = result.and_then(|()| host.sync_lifetime()) {
                        report_error(&host.view, error);
                    }
                }
            })?;
            let mut state = self.state.borrow_mut();
            state.is_coarse = is_coarse_pointer(Some(&self.view));
            state.pointer_watch = watch;
        }
        let (is_coarse, has_contacts, has_page) = {
            let state = self.state.borrow();
            (
                state.is_coarse,
                !state.contacts.is_empty()
                    || !state.pending_pointers.is_empty()
                    || !state.cancelled_touches.is_empty()
                    || !state.cancelled_pointers.is_empty(),
                !state.page.is_empty(),
            )
        };
        let elements: Vec<_> = self
            .state
            .borrow()
            .elements
            .iter()
            .map(|entry| (entry.element.clone(), entry.arm.is_some()))
            .collect();
        for (element, has_arm) in elements {
            if !is_coarse && !has_arm {
                let arm = self.listen(element.unchecked_ref(), "pointerdown", true, true)?;
                if let Some(entry) = self
                    .state
                    .borrow_mut()
                    .elements
                    .iter_mut()
                    .find(|entry| entry.element == element)
                {
                    entry.arm = Some(arm);
                }
            } else if is_coarse && has_arm {
                let arm = self
                    .state
                    .borrow_mut()
                    .elements
                    .iter_mut()
                    .find(|entry| entry.element == element)
                    .and_then(|entry| entry.arm.take());
                drop(arm);
            }
        }
        if (is_coarse || has_contacts) && !has_page {
            self.install_page()?;
        } else if !is_coarse && !has_contacts && has_page {
            let page = take(&mut self.state.borrow_mut().page);
            drop(page);
        }
        self.sync_movers()
    }

    fn install_page(self: &Rc<Self>) -> Result<(), JsValue> {
        if !self.state.borrow().page.is_empty() {
            return Ok(());
        }
        let mut page = Vec::new();
        for name in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "touchstart",
            "touchmove",
            "touchend",
            "touchcancel",
            "scroll",
            "blur",
            "visibilitychange",
            "contextmenu",
        ] {
            page.push(self.listen(
                self.view.unchecked_ref(),
                name,
                true,
                !matches!(name, "touchend" | "contextmenu"),
            )?);
        }
        self.state.borrow_mut().page = page;
        Ok(())
    }

    fn sync_movers(self: &Rc<Self>) -> Result<(), JsValue> {
        let should_watch = is_ios_webkit(&self.view) && !self.state.borrow().page.is_empty();
        if should_watch && self.state.borrow().mover_watch.is_none() {
            let weak = Rc::downgrade(self);
            let callback: Closure<dyn Fn()> = Closure::own_assert_unwind_safe(move || {
                if let Some(host) = weak.upgrade()
                    && let Err(error) = host.sync_movers()
                {
                    report_error(&host.view, error);
                }
            });
            let watch = watch_presented_elements(
                callback.as_js_value().unchecked_ref::<Function>().clone(),
            );
            let mut state = self.state.borrow_mut();
            state.mover_callback = Some(callback);
            state.mover_watch = Some(watch);
        }
        let should_block = should_watch
            && presented_elements()
                .iter()
                .filter(is_element)
                .map(JsCast::unchecked_into::<Element>)
                .any(|mover| {
                    let state = self.state.borrow();
                    mover.owner_document().as_ref() == Some(&self.document)
                        && state.elements.iter().any(|entry| {
                            contains_along_flat_tree(&mover, &entry.element)
                                || contains_along_flat_tree(&entry.element, &mover)
                        })
                });
        if should_block && self.state.borrow().mover_blocker.is_none() {
            let blocker = self.listen(self.view.unchecked_ref(), "touchmove", true, false)?;
            self.state.borrow_mut().mover_blocker = Some(blocker);
        } else if !should_block {
            let blocker = self.state.borrow_mut().mover_blocker.take();
            drop(blocker);
        }
        if !should_watch {
            let (watch, callback) = {
                let mut state = self.state.borrow_mut();
                (state.mover_watch.take(), state.mover_callback.take())
            };
            drop(watch);
            drop(callback);
        }
        Ok(())
    }

    fn handle(self: &Rc<Self>, event: Event, can_cancel: bool) -> Result<(), JsValue> {
        // The target and document see the same touch. Control duties may run
        // repeatedly, but exactly one channel feeds a sample to the arena.
        let is_new = !self.processed.has(event.unchecked_ref());
        if is_new {
            self.processed.add(event.unchecked_ref());
        }
        if is_new {
            match event.type_().as_str() {
                "pointerdown" => self.pointer_down(&event)?,
                "pointermove" => self.pointer_move(&event)?,
                "pointerup" => self.pointer_up(&event)?,
                "pointercancel" => self.pointer_cancel(&event)?,
                "touchstart" => self.touch_start(&event)?,
                "touchmove" => self.touch_move(&event)?,
                "touchend" => self.touch_end(&event, false)?,
                "touchcancel" => self.touch_end(&event, true)?,
                "scroll" => self.scroll(&event)?,
                "blur"
                    if event.target().as_ref()
                        == Some(self.view.unchecked_ref::<EventTarget>()) =>
                {
                    self.cancel_all(true)?
                }
                "visibilitychange"
                    if property(&self.document, "visibilityState")
                        .as_string()
                        .as_deref()
                        == Some("hidden") =>
                {
                    self.cancel_all(true)?
                }
                "contextmenu"
                    if self
                        .state
                        .borrow()
                        .contacts
                        .values()
                        .any(|contact| contact.is_claimed) =>
                {
                    event.prevent_default();
                }
                _ => {}
            }
        }
        if can_cancel && event.type_() == "touchmove" && event.cancelable() {
            self.block_claimed_move(&event);
        }
        self.sync_lifetime()
    }

    fn next_id(&self) -> i32 {
        let mut state = self.state.borrow_mut();
        state.next_contact = state.next_contact.checked_add(1).unwrap_or(1);
        while state.contacts.contains_key(&state.next_contact) {
            state.next_contact = state.next_contact.checked_add(1).unwrap_or(1);
        }
        state.next_contact
    }

    fn pointer_down(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        let Some(kind) = pointer_kind(event) else {
            return Ok(());
        };
        if kind != PointerKind::Touch
            && (number(event, "button") != 0.0
                || (is_apple_platform() && property(event, "ctrlKey").as_bool() == Some(true)))
        {
            return Ok(());
        }
        self.install_page()?;
        let pointer = number(event, "pointerId") as i32;
        let place = TouchSnapshot {
            identifier: pointer,
            x: number(event, "clientX"),
            y: number(event, "clientY"),
            target: landed_on(event, None),
            is_stylus: kind == PointerKind::Pen,
        };
        disarm_click_guard(&self.document);
        self.clear_release_marker();
        {
            let mut state = self.state.borrow_mut();
            let is_second_finger =
                kind == PointerKind::Touch && property(event, "isPrimary").as_bool() == Some(false);
            state.cancelled_pointers.retain(|id, kind| {
                *id != pointer && is_second_finger && *kind == PointerKind::Touch
            });
            if kind == PointerKind::Touch && self.uses_touch_events {
                if let Some(contact) = state.contacts.values_mut().find(|contact| {
                    contact.kind == PointerKind::Touch
                        && contact.pointer_id.is_none()
                        && same_place(&place, &contact.native)
                }) {
                    contact.pointer_id = Some(pointer);
                    contact.is_pointer_fed = true;
                } else {
                    state.pending_pointers.insert(pointer, place);
                }
                return Ok(());
            }
        }
        let id = self.next_id();
        let input = input(event, id, clock_of(self.document.as_ref()).as_ref(), false);
        if !input.is_valid() {
            return Ok(());
        }
        let target = presented_target(
            &self.document,
            place.target.clone(),
            place.x,
            place.y,
            self.time(event),
        );
        let participants = self.participants_at(target.as_ref());
        if participants.is_empty() {
            return Ok(());
        }
        let selection = selection_ranges_of(&self.view);
        let is_selecting = kind != PointerKind::Touch
            && starts_on_selectable_text(&self.document, input.x, input.y, place.target.as_ref());
        let contact = Contact {
            kind,
            native: place,
            target: target.clone(),
            start: input.clone(),
            latest: input.clone(),
            pointer_id: Some(pointer),
            touch_id: None,
            is_pointer_fed: true,
            lift: None,
            is_claimed: false,
            should_suppress_click: false,
            browser: if is_selecting {
                BrowserOwnership::SelectableText
            } else {
                BrowserOwnership::Available
            },
            has_judged_uncancelable: false,
            selection,
            drag_hold: None,
            _listeners: Vec::new(),
            scroll: DomNativeScrollProbe::new(target.as_ref(), true),
        };
        self.state.borrow_mut().contacts.insert(id, contact);
        self.arena.borrow_mut().began(vec![ArenaBeganInput {
            input,
            pointer_kind: kind,
            recognizers: participants,
        }]);
        self.drain()
    }

    fn pointer_move(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        let pointer = number(event, "pointerId") as i32;
        let id = self
            .state
            .borrow()
            .contacts
            .iter()
            .find(|(_, contact)| contact.pointer_id == Some(pointer))
            .map(|(id, _)| *id);
        if let Some(id) = id {
            let input = input(event, id, clock_of(self.document.as_ref()).as_ref(), true);
            self.feed_moves(vec![input])?;
        }
        Ok(())
    }

    fn pointer_up(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        let pointer = number(event, "pointerId") as i32;
        let id = self
            .state
            .borrow()
            .contacts
            .iter()
            .find(|(_, contact)| contact.pointer_id == Some(pointer))
            .map(|(id, _)| *id);
        self.state.borrow_mut().pending_pointers.remove(&pointer);
        let Some(id) = id else {
            let is_cancelled = self
                .state
                .borrow_mut()
                .cancelled_pointers
                .remove(&pointer)
                .is_some();
            if is_cancelled {
                self.suppress(
                    None,
                    number(event, "clientX"),
                    number(event, "clientY"),
                    pointer_kind(event) == Some(PointerKind::Touch),
                )?;
            }
            return Ok(());
        };
        let input = input(event, id, clock_of(self.document.as_ref()).as_ref(), false);
        let is_touch = self
            .state
            .borrow()
            .contacts
            .get(&id)
            .is_some_and(|contact| contact.touch_id.is_some());
        if is_touch {
            if let Some(contact) = self.state.borrow_mut().contacts.get_mut(&id) {
                contact.lift = Some(input);
                contact.pointer_id = None;
            }
            return Ok(());
        }
        self.finish_contacts(vec![input], false, event)
    }

    fn pointer_cancel(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        let pointer = number(event, "pointerId") as i32;
        let target = landed_on(event, None);
        let id = {
            let state = self.state.borrow();
            state
                .contacts
                .iter()
                .find(|(_, contact)| contact.pointer_id == Some(pointer))
                .map(|(id, _)| *id)
                .or_else(|| {
                    if !self.uses_touch_events || pointer_kind(event) != Some(PointerKind::Touch) {
                        return None;
                    }
                    state
                        .contacts
                        .iter()
                        .filter(|(_, contact)| {
                            contact.kind == PointerKind::Touch && contact.native.target == target
                        })
                        .min_by(|(_, a), (_, b)| {
                            let distance = |contact: &Contact| {
                                (contact.latest.x - number(event, "clientX"))
                                    .hypot(contact.latest.y - number(event, "clientY"))
                            };
                            distance(a).total_cmp(&distance(b))
                        })
                        .map(|(id, _)| *id)
                        .or_else(|| {
                            state
                                .contacts
                                .iter()
                                .find(|(_, contact)| contact.touch_id == Some(pointer))
                                .map(|(id, _)| *id)
                        })
                })
        };
        {
            let mut state = self.state.borrow_mut();
            state.pending_pointers.remove(&pointer);
            state.cancelled_pointers.remove(&pointer);
        }
        let Some(id) = id else { return Ok(()) };
        let is_touch = self
            .state
            .borrow()
            .contacts
            .get(&id)
            .is_some_and(|contact| contact.touch_id.is_some());
        if is_touch {
            if let Some(contact) = self.state.borrow_mut().contacts.get_mut(&id) {
                contact.pointer_id = None;
                contact.is_pointer_fed = false;
                contact.browser = BrowserOwnership::Native;
            }
            self.arena
                .borrow_mut()
                .browser_took_over(vec![id], self.time(event));
            return self.drain();
        }
        self.finish_contacts(
            vec![input(
                event,
                id,
                clock_of(self.document.as_ref()).as_ref(),
                false,
            )],
            true,
            event,
        )
    }

    fn touch_start(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        if !self.uses_touch_events {
            return Ok(());
        }
        let mut inputs = Vec::new();
        for touch in touches(event, "changedTouches")
            .into_iter()
            .filter(|touch| !touch.is_stylus)
        {
            self.state
                .borrow_mut()
                .cancelled_touches
                .remove(&touch.identifier);
            let previous = self
                .state
                .borrow()
                .contacts
                .iter()
                .find(|(_, contact)| contact.touch_id == Some(touch.identifier))
                .map(|(id, _)| *id);
            if let Some(previous) = previous {
                self.cancel_ids(vec![previous], self.time(event))?;
            }
            let target = presented_target(
                &self.document,
                touch.target.clone(),
                touch.x,
                touch.y,
                self.time(event),
            );
            let participants = self.participants_at(target.as_ref());
            if participants.is_empty() {
                continue;
            }
            let id = self.next_id();
            let input = touch_input(&touch, id, self.time(event));
            let listeners = if let Some(target) = &touch.target {
                [
                    "touchmove",
                    "touchend",
                    "touchcancel",
                    "pointermove",
                    "pointerup",
                    "pointercancel",
                ]
                .into_iter()
                .map(|name| {
                    self.listen(
                        target.unchecked_ref(),
                        name,
                        false,
                        !matches!(name, "touchmove" | "touchend"),
                    )
                })
                .collect::<Result<_, _>>()?
            } else {
                Vec::new()
            };
            let pointer_id = {
                let state = self.state.borrow();
                state
                    .pending_pointers
                    .iter()
                    .find(|(_, pending)| same_place(pending, &touch))
                    .map(|(id, _)| *id)
            };
            let mut state = self.state.borrow_mut();
            if let Some(pointer) = pointer_id {
                state.pending_pointers.remove(&pointer);
            }
            state.contacts.insert(
                id,
                Contact {
                    kind: PointerKind::Touch,
                    native: touch.clone(),
                    target: target.clone(),
                    start: input.clone(),
                    latest: input.clone(),
                    pointer_id,
                    touch_id: Some(touch.identifier),
                    is_pointer_fed: pointer_id.is_some(),
                    lift: None,
                    is_claimed: false,
                    should_suppress_click: false,
                    browser: BrowserOwnership::Available,
                    has_judged_uncancelable: false,
                    selection: SelectionRanges::default(),
                    drag_hold: None,
                    _listeners: listeners,
                    scroll: DomNativeScrollProbe::new(target.as_ref(), true),
                },
            );
            inputs.push(ArenaBeganInput {
                input,
                pointer_kind: PointerKind::Touch,
                recognizers: participants,
            });
        }
        if !inputs.is_empty() {
            self.arena.borrow_mut().began(inputs);
            self.drain()?;
        }
        self.drop_missing_touches(event)
    }

    fn touch_move(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        self.drop_missing_touches(event)?;
        let changed = touches(event, "changedTouches");
        let mut inputs = Vec::new();
        let mut taken = Vec::new();
        {
            let mut state = self.state.borrow_mut();
            for touch in &changed {
                let Some((id, contact)) = state
                    .contacts
                    .iter_mut()
                    .find(|(_, contact)| contact.touch_id == Some(touch.identifier))
                else {
                    continue;
                };
                if !event.cancelable()
                    && !contact.has_judged_uncancelable
                    && !contact.is_claimed
                    && contact.browser != BrowserOwnership::Native
                {
                    contact.has_judged_uncancelable = true;
                    let dx = touch.x - contact.start.x;
                    let dy = touch.y - contact.start.y;
                    if contact.scroll.allows_native_pan()
                        && if dx.abs() >= dy.abs() {
                            contact.scroll.can_scroll(dx, 0.0)
                        } else {
                            contact.scroll.can_scroll(0.0, dy)
                        }
                    {
                        contact.browser = BrowserOwnership::Native;
                        taken.push(*id);
                    }
                }
                if !contact.is_pointer_fed {
                    inputs.push(touch_input(touch, *id, self.time(event)));
                }
            }
        }
        if !taken.is_empty() {
            self.arena
                .borrow_mut()
                .browser_took_over(taken, self.time(event));
            self.drain()?;
        }
        self.feed_moves(inputs)
    }

    fn feed_moves(self: &Rc<Self>, inputs: Vec<TouchInput>) -> Result<(), JsValue> {
        let mut taken = Vec::new();
        let inputs: Vec<_> = {
            let mut state = self.state.borrow_mut();
            inputs
                .into_iter()
                .filter(|input| {
                    let Some(contact) = state.contacts.get_mut(&input.id) else {
                        return false;
                    };
                    if !input.is_valid() || input.time < contact.latest.time {
                        return false;
                    }
                    contact.latest = input.clone();
                    if contact.browser == BrowserOwnership::SelectableText
                        && !contact.is_claimed
                        && (input.x != contact.start.x || input.y != contact.start.y)
                    {
                        contact.browser = BrowserOwnership::SelectingText;
                        taken.push(input.id);
                    }
                    true
                })
                .collect()
        };
        if !taken.is_empty() {
            self.arena.borrow_mut().browser_took_over(taken, self.now());
            self.drain()?;
        }
        if !inputs.is_empty() {
            self.arena.borrow_mut().moved(inputs);
            self.drain()?;
        }
        Ok(())
    }

    fn block_claimed_move(&self, event: &Event) {
        let changed = touches(event, "changedTouches");
        let state = self.state.borrow();
        let should_cancel = changed.iter().any(|touch| {
            if touch.is_stylus {
                return state
                    .contacts
                    .values()
                    .any(|contact| contact.is_claimed && contact.kind == PointerKind::Pen);
            }
            if let Some(contact) = state
                .contacts
                .values()
                .find(|contact| contact.touch_id == Some(touch.identifier))
            {
                return contact.is_claimed;
            }
            if self.uses_touch_events {
                return false;
            }
            // Pointer-only input has no Touch.identifier. Match the nearest
            // live finger, not merely any claimed finger on the same element.
            state
                .contacts
                .values()
                .filter(|contact| {
                    contact.kind == PointerKind::Touch
                        && contact.touch_id.is_none()
                        && touch
                            .target
                            .as_ref()
                            .zip(contact.native.target.as_ref())
                            .is_some_and(|(a, b)| {
                                contains_along_flat_tree(a, b) || contains_along_flat_tree(b, a)
                            })
                })
                .min_by(|a, b| {
                    let distance = |contact: &Contact| {
                        (contact.latest.x - touch.x).hypot(contact.latest.y - touch.y)
                    };
                    distance(a).total_cmp(&distance(b))
                })
                .is_some_and(|contact| contact.is_claimed)
        });
        if should_cancel {
            event.prevent_default();
        }
    }

    fn touch_end(self: &Rc<Self>, event: &Event, is_cancel: bool) -> Result<(), JsValue> {
        let changed = touches(event, "changedTouches");
        let mut inputs = Vec::new();
        let mut is_refused = false;
        {
            let mut state = self.state.borrow_mut();
            for touch in &changed {
                is_refused |= state.cancelled_touches.remove(&touch.identifier);
                if let Some((id, contact)) = state
                    .contacts
                    .iter()
                    .find(|(_, contact)| contact.touch_id == Some(touch.identifier))
                {
                    inputs.push(
                        contact
                            .lift
                            .clone()
                            .unwrap_or_else(|| touch_input(touch, *id, self.time(event))),
                    );
                } else if !self.uses_touch_events
                    && state.suppressed.as_ref().is_some_and(|guard| {
                        guard.until >= self.now()
                            && (guard.x - touch.x).abs() <= 1.0
                            && (guard.y - touch.y).abs() <= 1.0
                            && (guard.target.is_none() || guard.target == touch.target)
                    })
                {
                    is_refused = true;
                }
            }
            if is_cancel && changed.is_empty() {
                state.cancelled_touches.clear();
                inputs.extend(
                    state
                        .contacts
                        .iter()
                        .filter(|(_, contact)| contact.kind == PointerKind::Touch)
                        .map(|(id, contact)| TouchInput {
                            id: *id,
                            ..contact.latest.clone()
                        }),
                );
            }
        }
        if is_refused && !is_cancel {
            event.prevent_default();
            self.suppress(
                landed_on(event, None),
                changed.first().map_or(0.0, |touch| touch.x),
                changed.first().map_or(0.0, |touch| touch.y),
                true,
            )?;
        }
        inputs.sort_by(|a, b| a.time.total_cmp(&b.time));
        self.finish_contacts(inputs, is_cancel, event)?;
        self.drop_missing_touches(event)
    }

    fn finish_contacts(
        self: &Rc<Self>,
        inputs: Vec<TouchInput>,
        is_cancel: bool,
        event: &Event,
    ) -> Result<(), JsValue> {
        if inputs.is_empty() {
            return Ok(());
        }
        let ends: Vec<_> = {
            let state = self.state.borrow();
            inputs
                .iter()
                .filter_map(|input| {
                    state.contacts.get(&input.id).map(|contact| {
                        (
                            input.clone(),
                            contact.target.clone(),
                            contact.native.target.clone(),
                            contact.kind,
                            contact.should_suppress_click
                                || self.arena.borrow().is_claimed(input.id),
                            contact.browser == BrowserOwnership::Native,
                            contact.start.clone(),
                        )
                    })
                })
                .collect()
        };
        let mut holds = BTreeMap::new();
        if !is_cancel {
            let mut state = self.state.borrow_mut();
            for input in &inputs {
                if let Some(mut hold) = state
                    .contacts
                    .get_mut(&input.id)
                    .and_then(|contact| contact.drag_hold.take())
                {
                    hold.lift();
                    holds.insert(input.id, hold);
                }
            }
        }
        if is_cancel {
            self.arena.borrow_mut().cancelled(
                inputs.iter().map(|input| input.id).collect(),
                self.time(event),
            );
        } else {
            self.arena.borrow_mut().ended(inputs.clone());
        }
        self.drain()?;
        for (input, target, native, kind, is_claimed, is_taken, start) in ends {
            let contact = self.state.borrow_mut().contacts.remove(&input.id);
            if !is_cancel {
                if is_claimed || is_taken {
                    self.suppress(native, input.x, input.y, kind == PointerKind::Touch)?;
                    if event.type_() == "touchend" {
                        event.prevent_default();
                    }
                } else if !is_taken
                    && target != native
                    && (input.x - start.x).hypot(input.y - start.y) <= TAP_ALLOWABLE_MOVEMENT
                {
                    self.suppress(native, input.x, input.y, kind == PointerKind::Touch)?;
                    if event.type_() == "touchend" {
                        event.prevent_default();
                    }
                    if let Some(target) = target {
                        self.replay_click(&target, &input)?;
                    }
                }
            }
            if !is_cancel
                && kind != PointerKind::Touch
                && let Some(hold) = holds.remove(&input.id)
            {
                hold.keep_lift_selection();
                // A listener may have destroyed the last attachment. In
                // that case no mouseup/click is ours to intercept anymore.
                if !self.state.borrow().registrations.is_empty() {
                    let weak = Rc::downgrade(self);
                    let id = input.id;
                    let timer = Timer::new(&self.view, 0, move || {
                        if let Some(host) = weak.upgrade() {
                            let held = host.state.borrow_mut().lifted_selections.remove(&id);
                            drop(held);
                        }
                    })?;
                    self.state.borrow_mut().lifted_selections.insert(
                        id,
                        LiftedSelection {
                            _hold: hold,
                            _timer: timer,
                        },
                    );
                }
            }
            drop(contact);
        }
        Ok(())
    }

    fn drop_missing_touches(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        if property(event, "touches").is_null_or_undefined() {
            return Ok(());
        }
        let listed: BTreeSet<_> = touches(event, "touches")
            .into_iter()
            .chain(touches(event, "changedTouches"))
            .map(|touch| touch.identifier)
            .collect();
        self.state
            .borrow_mut()
            .cancelled_touches
            .retain(|id| listed.contains(id));
        let gone = self
            .state
            .borrow()
            .contacts
            .iter()
            .filter(|(_, contact)| contact.touch_id.is_some_and(|id| !listed.contains(&id)))
            .map(|(id, _)| *id)
            .collect();
        self.cancel_ids(gone, self.time(event))
    }

    fn cancel_ids(self: &Rc<Self>, ids: Vec<i32>, time: f64) -> Result<(), JsValue> {
        if ids.is_empty() {
            return Ok(());
        }
        self.arena.borrow_mut().cancelled(ids.clone(), time);
        self.drain()?;
        let removed: Vec<_> = {
            let mut state = self.state.borrow_mut();
            ids.iter()
                .filter_map(|id| state.contacts.remove(id))
                .collect()
        };
        drop(removed);
        Ok(())
    }

    fn cancel_all(self: &Rc<Self>, should_refuse_lifts: bool) -> Result<(), JsValue> {
        let ids = {
            let mut state = self.state.borrow_mut();
            if should_refuse_lifts {
                let touches: Vec<_> = state
                    .contacts
                    .values()
                    .filter_map(|contact| contact.touch_id)
                    .collect();
                let pointers: Vec<_> = state
                    .contacts
                    .values()
                    .filter(|contact| {
                        contact.kind != PointerKind::Mouse && contact.touch_id.is_none()
                    })
                    .filter_map(|contact| contact.pointer_id.map(|id| (id, contact.kind)))
                    .collect();
                state.cancelled_touches.extend(touches);
                state.cancelled_pointers.extend(pointers);
            }
            state.pending_pointers.clear();
            state.contacts.keys().copied().collect()
        };
        self.cancel_ids(ids, self.now())
    }

    fn scroll(self: &Rc<Self>, event: &Event) -> Result<(), JsValue> {
        let scroller = event
            .target()
            .filter(|target| is_node(target.as_ref()))
            .map(JsCast::unchecked_into::<Node>);
        let Some(scroller) = scroller else {
            return Ok(());
        };
        let taken = {
            let mut state = self.state.borrow_mut();
            state
                .contacts
                .iter_mut()
                .filter_map(|(id, contact)| {
                    if contact.kind == PointerKind::Touch
                        && !contact.is_claimed
                        && contact.browser != BrowserOwnership::Native
                        && contact
                            .target
                            .as_ref()
                            .is_some_and(|target| contains_along_flat_tree(&scroller, target))
                        && (contact.latest.x - contact.start.x)
                            .hypot(contact.latest.y - contact.start.y)
                            >= PRESS_SLOP
                    {
                        contact.browser = BrowserOwnership::Native;
                        Some(*id)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        if !taken.is_empty() {
            self.arena
                .borrow_mut()
                .browser_took_over(taken, self.time(event));
            self.drain()?;
        }
        Ok(())
    }

    fn suppress(
        self: &Rc<Self>,
        target: Option<Node>,
        x: f64,
        y: f64,
        takes_late_mouse: bool,
    ) -> Result<(), JsValue> {
        arm_click_guard(&self.document, ClickGuardOptions { takes_late_mouse })?;
        self.clear_release_marker();
        let weak = Rc::downgrade(self);
        let timer = Timer::new(&self.view, CLICK_GUARD_WINDOW_MS, move || {
            if let Some(host) = weak.upgrade() {
                host.clear_release_marker();
            }
        })?;
        let mut state = self.state.borrow_mut();
        // This marker handles a touchend echo in pointer-only mode. The shared
        // click guard owns suppression and can outlive this host's final detach.
        state.suppressed = Some(SuppressedClick {
            target,
            x,
            y,
            until: self.now() + f64::from(CLICK_GUARD_WINDOW_MS),
        });
        state.click_timer = Some(timer);
        Ok(())
    }

    fn clear_release_marker(&self) {
        let timer = {
            let mut state = self.state.borrow_mut();
            state.suppressed = None;
            state.click_timer.take()
        };
        drop(timer);
    }

    fn replay_click(&self, target: &Node, input: &TouchInput) -> Result<(), JsValue> {
        if !target.is_connected() {
            return Ok(());
        }
        if is_html_element(target.as_ref())
            && target
                .unchecked_ref::<Element>()
                .matches("input, textarea, select, [contenteditable]")?
        {
            invoke(target, "focus", &[])?;
        }
        let init = MouseEventInit::new();
        init.set_bubbles(true);
        init.set_cancelable(true);
        init.set_composed(true);
        init.set_detail(1);
        init.set_client_x(input.x as i32);
        init.set_client_y(input.y as i32);
        let click = MouseEvent::new_with_mouse_event_init_dict("click", &init)?;
        without_click_guard(|| target.dispatch_event(&click)).map(|_| ())
    }
}

fn report_error(view: &Window, error: JsValue) {
    let throw = Closure::once_into_js(move || Err::<(), _>(error));
    view.queue_microtask(throw.unchecked_ref());
}
