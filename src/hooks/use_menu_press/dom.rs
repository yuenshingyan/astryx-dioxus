// Adapted from Astryx useMenuPress and menuPressGesture. See THIRD_PARTY_NOTICES.md.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::js_sys::{WeakRef, WeakSet};
use web_sys::{
    Document, Element as DomElement, Event as DomEvent, EventTarget, HtmlElement, Node,
    PointerEvent as DomPointerEvent, Window,
};

use super::policy::{
    Handoff, Origin, Phase, Point, Release, ReleaseTarget, edge_direction, exceeds_drift,
    trigger_delay,
};
use super::{
    MenuPressElement, MenuPressPointerType, MenuPressRelease, UseMenuPress, UseMenuPressOptions,
};

mod browser;
mod guard;

use browser::{
    Listener, Timer, Touches, click_detail, click_row, client_position, clock, focus_target,
    hit_element, html_element, is_in_scroll_view, pointer_event, scroll_step, target_node,
    vertical_rect,
};

const ROOT: &str = "[data-astryx-menu-press]";
const AUTOSCROLL_MS: i32 = 16;
const AUTOSCROLL_STEP_PX: f64 = 6.0;

thread_local! {
    static CLAIMED_DOWNS: WeakSet<DomPointerEvent> = WeakSet::new_typed();
}

struct Binding {
    element: DomElement,
    _listeners: Vec<Listener>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuDownMode {
    Native,
    DelegatedItems,
}

struct Model {
    options: UseMenuPressOptions,
    menu_down_mode: MenuDownMode,
    menu: Option<Binding>,
    trigger: Option<Binding>,
    press: Option<Rc<Press>>,
    ignored_down: Option<WeakRef<DomPointerEvent>>,
    spent_trigger_id: Option<i32>,
    trigger_click_event: Option<WeakRef<DomEvent>>,
}

struct Press {
    source: DomElement,
    origin: Origin,
    id: i32,
    pointer: MenuPressPointerType,
    doc: Document,
    view: Window,
    state: RefCell<PressState>,
}

struct PressState {
    phase: Phase,
    last: Point,
    highlight: Highlight,
    touch_id: Option<i32>,
    listeners: Vec<Listener>,
    timer: Option<Timer>,
    touch_lock: Option<Listener>,
    scroll: Option<Scroll>,
}

#[derive(PartialEq)]
enum Highlight {
    Unreported,
    Clear,
    Row(HtmlElement),
}

struct Scroll {
    scroller: DomElement,
    direction: i8,
    _timer: Timer,
}

#[derive(Default)]
struct Hit {
    row: Option<HtmlElement>,
    is_in_menu: bool,
    is_on_trigger: bool,
}

pub(super) fn is_menu_press_activation() -> bool {
    guard::is_active()
}

#[derive(Clone)]
pub(super) struct Controller(Rc<RefCell<Model>>);

impl Controller {
    fn new(options: UseMenuPressOptions) -> Self {
        Self(Rc::new(RefCell::new(Model {
            options,
            menu_down_mode: MenuDownMode::Native,
            menu: None,
            trigger: None,
            press: None,
            ignored_down: None,
            spent_trigger_id: None,
            trigger_click_event: None,
        })))
    }

    pub(super) fn only_menu_items(&self) {
        self.0.borrow_mut().menu_down_mode = MenuDownMode::DelegatedItems;
    }

    pub(super) fn menu_pointer_down(&self, event: DomPointerEvent) {
        self.down_menu(event.into());
    }

    fn configure(&self, options: UseMenuPressOptions) {
        if !options.is_enabled {
            self.cancel();
        }
        self.0.borrow_mut().options = options;
    }

    fn menu(&self) -> Option<DomElement> {
        self.0
            .borrow()
            .menu
            .as_ref()
            .map(|binding| binding.element.clone())
    }

    fn trigger(&self) -> Option<DomElement> {
        self.0
            .borrow()
            .trigger
            .as_ref()
            .map(|binding| binding.element.clone())
    }

    fn set_menu(&self, menu: &DomElement) {
        let previous = self.menu();
        if previous.as_ref() == Some(menu) {
            return;
        }
        // A closed (and detached) menu may be replaced by the open callback.
        // Cancel when replacing a live root or a press originating in the menu.
        if previous.is_some_and(|previous| previous.is_connected())
            || self.is_pressed_from(Origin::Menu)
        {
            self.cancel();
        }
        let listeners = if self.0.borrow().menu_down_mode == MenuDownMode::Native {
            self.listen(menu, "pointerdown", false, Self::down_menu)
                .into_iter()
                .collect()
        } else {
            Vec::new()
        };
        self.0.borrow_mut().menu = Some(Binding {
            element: menu.clone(),
            _listeners: listeners,
        });
    }

    fn set_trigger(&self, trigger: &DomElement) {
        if self.trigger().as_ref() == Some(trigger) {
            return;
        }
        if self.is_pressed_from(Origin::Trigger) {
            self.cancel();
        }
        let mut listeners = Vec::new();
        if let Some(view) = trigger.owner_document().and_then(|doc| doc.default_view()) {
            listeners.extend(
                [
                    self.listen(&view, "pointerdown", true, Self::reset_trigger),
                    self.listen(&view, "keydown", true, Self::reset_trigger),
                    self.listen(&view, "pointercancel", true, Self::reset_canceled_trigger),
                ]
                .into_iter()
                .flatten(),
            );
        }
        listeners.extend(
            [
                self.listen(trigger, "pointerdown", false, Self::down_trigger),
                self.listen(trigger, "click", true, Self::record_trigger_click),
                self.listen(trigger, "contextmenu", false, Self::suppress_context_menu),
            ]
            .into_iter()
            .flatten(),
        );
        let mut model = self.0.borrow_mut();
        model.spent_trigger_id = None;
        model.trigger = Some(Binding {
            element: trigger.clone(),
            _listeners: listeners,
        });
    }

    fn listen(
        &self,
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        callback: fn(&Self, DomEvent),
    ) -> Option<Listener> {
        let owner = Rc::downgrade(&self.0);
        Listener::bind(target, name, is_capture, move |event| {
            if let Some(owner) = owner.upgrade() {
                callback(&Self(owner), event);
            }
        })
    }

    fn reset_trigger(&self, _: DomEvent) {
        self.0.borrow_mut().spent_trigger_id = None;
    }

    fn reset_canceled_trigger(&self, event: DomEvent) {
        let Some(event) = pointer_event(event) else {
            return;
        };
        let mut model = self.0.borrow_mut();
        if model.spent_trigger_id == Some(event.pointer_id()) {
            model.spent_trigger_id = None;
        }
    }

    fn record_trigger_click(&self, event: DomEvent) {
        let mut model = self.0.borrow_mut();
        if model.spent_trigger_id.is_some() && click_detail(&event) != Some(0) {
            model.trigger_click_event = Some(WeakRef::new(&event));
            model.spent_trigger_id = None;
        }
    }

    fn suppress_context_menu(&self, event: DomEvent) {
        if self.0.borrow().press.as_ref().is_some_and(|press| {
            press.origin == Origin::Trigger && press.pointer != MenuPressPointerType::Mouse
        }) {
            event.prevent_default();
        }
    }

    pub(super) fn is_trigger_click_from_press(&self) -> bool {
        self.0
            .borrow()
            .trigger_click_event
            .as_ref()
            .and_then(WeakRef::deref)
            .is_some_and(|event| event.event_phase() != DomEvent::NONE)
    }

    pub(super) fn cancel(&self) {
        let press = self.0.borrow_mut().press.take();
        if let Some(press) = press {
            let mut state = press.state.borrow_mut();
            state.scroll = None;
            state.listeners.clear();
            state.timer = None;
            state.touch_lock = None;
        }
    }

    fn disconnect(&self) {
        self.cancel();
        let mut model = self.0.borrow_mut();
        model.menu = None;
        model.trigger = None;
        model.spent_trigger_id = None;
        model.options = UseMenuPressOptions::new("");
    }

    fn is_pressed_from(&self, origin: Origin) -> bool {
        self.0
            .borrow()
            .press
            .as_ref()
            .is_some_and(|press| press.origin == origin)
    }

    fn owns(&self, press: &Rc<Press>) -> bool {
        self.0
            .borrow()
            .press
            .as_ref()
            .is_some_and(|active| Rc::ptr_eq(active, press))
    }

    fn can_start(&self, event: &DomPointerEvent) -> Option<MenuPressPointerType> {
        let model = self.0.borrow();
        if !model.options.is_enabled
            || model.press.is_some()
            || event.default_prevented()
            || !event.is_primary()
            || event.button() != 0
            || model
                .ignored_down
                .as_ref()
                .and_then(WeakRef::deref)
                .as_ref()
                == Some(event)
            || CLAIMED_DOWNS.with(|downs| downs.has(event))
        {
            return None;
        }
        match event.pointer_type().as_str() {
            "mouse" => Some(MenuPressPointerType::Mouse),
            "touch" => Some(MenuPressPointerType::Touch),
            "pen" => Some(MenuPressPointerType::Pen),
            _ => None,
        }
    }

    fn down_menu(&self, event: DomEvent) {
        let Some(event) = pointer_event(event) else {
            return;
        };
        let Some(pointer) = self.can_start(&event) else {
            return;
        };
        let Some(menu) = self.menu() else { return };
        let root = target_node(&event)
            .filter(|node| node.node_type() == Node::ELEMENT_NODE)
            .and_then(|node| {
                node.unchecked_into::<DomElement>()
                    .closest(ROOT)
                    .ok()
                    .flatten()
            });
        if root.as_ref() != Some(&menu) {
            return;
        }
        {
            let model = self.0.borrow();
            if model.menu_down_mode == MenuDownMode::DelegatedItems {
                let row = target_node(&event)
                    .and_then(|node| node.dyn_into::<DomElement>().ok())
                    .and_then(|target| target.closest(&model.options.item_selector).ok().flatten());
                if row.is_none_or(|row| !menu.contains(Some(&row))) {
                    return;
                }
            }
        }
        // Only the highlight model moves focus; touch-action remains browser-owned.
        event.prevent_default();
        if let Some(press) = self.start(&event, menu, pointer, Origin::Menu, Phase::Tracking) {
            let hit = self.hit(&press, &event);
            self.track(&press, coordinates(&event), hit.row);
        }
    }

    fn down_trigger(&self, event: DomEvent) {
        let Some(event) = pointer_event(event) else {
            return;
        };
        let Some(pointer) = self.can_start(&event) else {
            return;
        };
        let override_ms = {
            let model = self.0.borrow();
            if model.options.on_trigger_press.is_none() {
                return;
            }
            model.options.long_press_delay_ms
        };
        let is_mouse = pointer == MenuPressPointerType::Mouse;
        if is_mouse && event.ctrl_key() {
            return;
        }
        let Some(trigger) = self.trigger() else {
            return;
        };
        let Some(press) = self.start(&event, trigger, pointer, Origin::Trigger, Phase::Pending)
        else {
            return;
        };
        let delay = trigger_delay(pointer, override_ms, || {
            is_in_scroll_view(&press.source, &press.doc, &press.view)
        });
        let handoff = Handoff::new(pointer, override_ms);
        if delay > 0 {
            self.start_delay(&press, delay, handoff);
        } else {
            if !is_mouse {
                event.prevent_default();
            }
            self.open_from_press(&press, handoff);
        }
    }

    fn start_delay(&self, press: &Rc<Press>, delay: i32, handoff: Handoff) {
        let listener = Listener::bind_passive(
            &press.doc,
            "scroll",
            true,
            false,
            self.press_callback(press, Self::pending_scroll),
        );
        let owner = Rc::downgrade(&self.0);
        let active = Rc::downgrade(press);
        let timer = Timer::start(&press.view, delay, false, move || {
            if let (Some(owner), Some(press)) = (owner.upgrade(), active.upgrade()) {
                Self(owner).open_from_press(&press, handoff);
            }
        });
        if let (Some(listener), Some(timer)) = (listener, timer) {
            let mut state = press.state.borrow_mut();
            state.listeners.push(listener);
            state.timer = Some(timer);
        } else {
            self.cancel();
        }
    }

    fn pending_scroll(&self, press: &Rc<Press>, event: DomEvent) {
        if matches!(press.state.borrow().phase, Phase::Pending)
            && target_node(&event).is_some_and(|target| {
                &target == press.doc.unchecked_ref::<Node>() || target.contains(Some(&press.source))
            })
        {
            self.cancel();
        }
    }

    fn open_from_press(&self, press: &Rc<Press>, handoff: Handoff) {
        if !self.owns(press) {
            return;
        }
        if !press.source.is_connected() {
            self.cancel();
            return;
        }
        let callback = {
            let mut model = self.0.borrow_mut();
            // Retain the click mark even if opening synchronously closes the menu.
            model.spent_trigger_id = Some(press.id);
            model.options.on_trigger_press
        };
        let is_open = callback.is_some_and(|callback| callback.call(press.pointer));
        if !self.owns(press) {
            return;
        }
        press.state.borrow_mut().phase = if is_open {
            Phase::Open {
                opened_at: clock(&press.view),
                handoff,
            }
        } else {
            Phase::Closed
        };
        if is_open && press.pointer == MenuPressPointerType::Touch {
            // Only a trigger that opened may take over its touch; menu-origin
            // touches still follow the caller's touch-action declarations.
            let active = Rc::downgrade(press);
            press.state.borrow_mut().touch_lock =
                Listener::bind_passive(&press.doc, "touchmove", false, false, move |event| {
                    let (Some(press), Some(touches)) = (active.upgrade(), Touches::active(&event))
                    else {
                        return;
                    };
                    if touches.len() == 1
                        && event.cancelable()
                        && press
                            .state
                            .borrow()
                            .touch_id
                            .is_none_or(|id| touches.id(0) == Some(id))
                    {
                        event.prevent_default();
                    }
                });
        }
    }

    fn start(
        &self,
        event: &DomPointerEvent,
        source: DomElement,
        pointer: MenuPressPointerType,
        origin: Origin,
        phase: Phase,
    ) -> Option<Rc<Press>> {
        let doc = source.owner_document()?;
        let view = doc.default_view()?;
        let press = Rc::new(Press {
            source,
            origin,
            id: event.pointer_id(),
            pointer,
            doc,
            view,
            state: RefCell::new(PressState {
                phase,
                last: coordinates(event),
                highlight: Highlight::Unreported,
                touch_id: None,
                listeners: Vec::new(),
                timer: None,
                touch_lock: None,
                scroll: None,
            }),
        });
        let mut listeners = Vec::new();
        if pointer == MenuPressPointerType::Touch {
            listeners.push(Listener::bind_passive(
                &press.view,
                "touchstart",
                true,
                true,
                self.press_callback(&press, Self::capture_touch_id),
            )?);
        }
        listeners.extend([
            Listener::bind(
                &press.doc,
                "pointermove",
                true,
                self.press_callback(&press, Self::move_pointer),
            )?,
            Listener::bind(
                &press.doc,
                "pointerup",
                true,
                self.press_callback(&press, Self::release),
            )?,
            Listener::bind(
                &press.doc,
                "pointercancel",
                true,
                self.press_callback(&press, Self::cancel_pointer),
            )?,
            Listener::bind(
                &press.doc,
                "pointerdown",
                true,
                self.press_callback(&press, Self::other_down),
            )?,
            Listener::bind(
                &press.view,
                "blur",
                false,
                self.press_callback(&press, |owner, press, _| owner.interrupt(press, true)),
            )?,
        ]);
        press.state.borrow_mut().listeners = listeners;
        CLAIMED_DOWNS.with(|downs| {
            downs.add(event);
        });
        self.0.borrow_mut().press = Some(press.clone());
        Some(press)
    }

    fn press_callback(
        &self,
        press: &Rc<Press>,
        callback: fn(&Self, &Rc<Press>, DomEvent),
    ) -> impl Fn(DomEvent) + 'static + use<> {
        let owner = Rc::downgrade(&self.0);
        let active = Rc::downgrade(press);
        move |event| {
            if let (Some(owner), Some(press)) = (owner.upgrade(), active.upgrade()) {
                let controller = Self(owner);
                if controller.owns(&press) {
                    callback(&controller, &press, event);
                }
            }
        }
    }

    fn capture_touch_id(&self, press: &Rc<Press>, event: DomEvent) {
        let Some(touches) = Touches::changed(&event) else {
            return;
        };
        press.state.borrow_mut().touch_id = if touches.has_id(press.id) {
            Some(press.id)
        } else if touches.len() == 1 {
            touches.id(0)
        } else {
            None
        };
    }

    fn other_down(&self, press: &Rc<Press>, event: DomEvent) {
        let Some(event) = pointer_event(event) else {
            return;
        };
        if matches!(press.state.borrow().phase, Phase::Withdrawn { .. }) {
            self.cancel();
        } else if event.pointer_id() != press.id {
            self.0.borrow_mut().ignored_down = Some(WeakRef::new(&event));
            self.interrupt(press, false);
        }
    }

    fn cancel_pointer(&self, press: &Rc<Press>, event: DomEvent) {
        if pointer_event(event).is_some_and(|event| event.pointer_id() == press.id) {
            self.interrupt(press, false);
        }
    }

    fn move_pointer(&self, press: &Rc<Press>, event: DomEvent) {
        let Some(event) = pointer_event(event).filter(|event| event.pointer_id() == press.id)
        else {
            return;
        };
        if !press.source.is_connected() {
            self.cancel();
            return;
        }
        let position = coordinates(&event);
        let phase = press.state.borrow().phase;
        match phase {
            Phase::Withdrawn { .. } | Phase::Closed => return,
            Phase::Pending => {
                let start = press.state.borrow().last;
                if exceeds_drift(start, position) {
                    self.cancel();
                }
                return;
            }
            _ => {}
        }
        let hit = self.hit(press, &event);
        if let Phase::Open {
            opened_at,
            mut handoff,
        } = phase
        {
            let can_track = handoff.can_track(position, hit.is_in_menu);
            press.state.borrow_mut().phase = Phase::Open { opened_at, handoff };
            if !can_track {
                return;
            }
        }
        self.track(press, position, hit.row);
    }

    fn hit(&self, press: &Press, event: &DomPointerEvent) -> Hit {
        let doc = target_node(event)
            .and_then(|node| node.owner_document())
            .unwrap_or_else(|| press.doc.clone());
        self.hit_at(&doc, coordinates(event))
    }

    fn hit_at(&self, doc: &Document, point: Point) -> Hit {
        let menu = self.menu();
        let Some(element) = hit_element(doc, menu.as_ref(), point.x, point.y) else {
            return Hit::default();
        };
        let is_on_trigger = self
            .trigger()
            .is_some_and(|trigger| trigger.contains(Some(&element)));
        let Some(mut root) = menu.filter(|menu| menu.is_connected()) else {
            return Hit {
                is_on_trigger,
                ..Hit::default()
            };
        };
        while let Some(parent) = root
            .parent_element()
            .and_then(|parent| parent.closest(ROOT).ok().flatten())
        {
            root = parent;
        }
        let is_in_menu = root.contains(Some(&element));
        let row = if is_in_menu {
            let model = self.0.borrow();
            let selector = model.options.item_selector.trim();
            // A malformed caller selector is inert, not a native input error.
            (!selector.is_empty())
                .then(|| element.closest(selector).ok().flatten())
                .flatten()
                .filter(|row| root.contains(Some(row)))
                .and_then(|row| html_element(row, doc))
        } else {
            None
        };
        Hit {
            row,
            is_in_menu,
            is_on_trigger,
        }
    }

    fn set_highlight(&self, row: Option<HtmlElement>) {
        let callback = self.0.borrow().options.on_highlight;
        if let Some(callback) = callback {
            callback.call(row.map(MenuPressElement::from_element));
        } else {
            focus_target(self.menu().as_ref(), row.as_ref());
        }
    }

    fn update_row(&self, press: &Press, row: Option<HtmlElement>) {
        let should_highlight = {
            let mut state = press.state.borrow_mut();
            let highlight = row.clone().map_or(Highlight::Clear, Highlight::Row);
            if state.highlight == highlight {
                false
            } else {
                state.highlight = highlight;
                true
            }
        };
        if should_highlight {
            self.set_highlight(row);
        }
    }

    fn track(&self, press: &Rc<Press>, point: Point, row: Option<HtmlElement>) {
        {
            let mut state = press.state.borrow_mut();
            state.phase = Phase::Tracking;
            state.last = point;
        }
        self.update_row(press, row);
        if self.owns(press) {
            self.update_scrolling(press);
        }
    }

    fn interrupt(&self, press: &Rc<Press>, is_blur: bool) {
        let is_finger = press.pointer != MenuPressPointerType::Mouse;
        let had_row = matches!(press.state.borrow().highlight, Highlight::Row(_));
        if is_blur && is_finger {
            let mut state = press.state.borrow_mut();
            if matches!(state.phase, Phase::Withdrawn { .. }) {
                return;
            }
            state.phase = Phase::Withdrawn {
                allows_tap: matches!(state.phase, Phase::Pending),
            };
            state.highlight = Highlight::Clear;
            state.timer = None;
            state.touch_lock = None;
            state.scroll = None;
        } else {
            self.cancel();
        }
        if is_finger && had_row {
            self.set_highlight(None);
        }
    }

    fn release(&self, press: &Rc<Press>, event: DomEvent) {
        let Some(event) = pointer_event(event).filter(|event| event.pointer_id() == press.id)
        else {
            return;
        };
        if !press.source.is_connected() {
            self.cancel();
            return;
        }
        let (phase, touch_id) = {
            let state = press.state.borrow();
            (state.phase, state.touch_id)
        };
        let hit = self.hit(press, &event);
        let target = match hit.row {
            Some(row) => ReleaseTarget::Row(row),
            None if hit.is_in_menu || hit.is_on_trigger => ReleaseTarget::Surface,
            None => ReleaseTarget::Outside,
        };
        let release = phase.release(clock(&press.view), press.pointer, press.origin, target);
        self.cancel();
        let trigger_click = match release {
            Release::Tap => return,
            Release::Guard {
                allows_trigger_click: true,
            } => self.trigger(),
            _ => None,
        };
        guard::install(&press.view, press.pointer, touch_id, trigger_click);
        match release {
            Release::Activate(row) => self.activate_row(row, event),
            Release::Dismiss => {
                let callback = self.0.borrow().options.on_dismiss;
                if let Some(callback) = callback {
                    callback.call(());
                }
            }
            _ => {}
        }
    }

    fn activate_row(&self, row: HtmlElement, event: DomPointerEvent) {
        let _activation = guard::Activation::enter();
        let callback = self.0.borrow().options.on_activate;
        if let Some(callback) = callback {
            callback.call((
                MenuPressElement::from_element(row),
                MenuPressRelease { event },
            ));
        } else {
            let _ = click_row(&row, &event);
        }
    }

    fn update_scrolling(&self, press: &Rc<Press>) {
        let callback = self.0.borrow().options.get_scroller;
        let scroller = if let Some(callback) = callback {
            callback.call(()).map(|scroller| scroller.element.into())
        } else {
            self.menu()
                .filter(|menu| menu.scroll_height() - menu.client_height() > 1)
        };
        if !self.owns(press) {
            return;
        }
        let direction =
            scroller
                .as_ref()
                .and_then(vertical_rect)
                .map_or(0, |(top, bottom, height)| {
                    edge_direction(press.state.borrow().last.y, top, bottom, height)
                });
        {
            let mut state = press.state.borrow_mut();
            if state.scroll.as_ref().is_some_and(|scroll| {
                Some(&scroll.scroller) == scroller.as_ref() && scroll.direction == direction
            }) {
                return;
            }
            state.scroll = None;
        }
        let Some(scroller) = scroller.filter(|_| direction != 0) else {
            return;
        };
        let owner = Rc::downgrade(&self.0);
        let active = Rc::downgrade(press);
        let Some(timer) = Timer::start(&press.view, AUTOSCROLL_MS, true, move || {
            if let (Some(owner), Some(press)) = (owner.upgrade(), active.upgrade()) {
                Self(owner).scroll_once(&press);
            }
        }) else {
            return;
        };
        press.state.borrow_mut().scroll = Some(Scroll {
            scroller,
            direction,
            _timer: timer,
        });
        self.scroll_once(press);
    }

    fn scroll_once(&self, press: &Rc<Press>) {
        let Some((scroller, direction, last)) = ({
            let state = press.state.borrow();
            state
                .scroll
                .as_ref()
                .map(|scroll| (scroll.scroller.clone(), scroll.direction, state.last))
        }) else {
            return;
        };
        if !scroller.is_connected()
            || !press.source.is_connected()
            || scroll_step(&scroller, f64::from(direction) * AUTOSCROLL_STEP_PX) != Some(true)
        {
            press.state.borrow_mut().scroll = None;
            return;
        }
        self.update_row(press, self.hit_at(&press.doc, last).row);
    }
}

fn coordinates(event: &DomPointerEvent) -> Point {
    let (x, y) = client_position(event);
    Point { x, y }
}

pub(super) fn use_controller(options: UseMenuPressOptions) -> UseMenuPress {
    let controller = use_hook(|| Controller::new(options.clone()));
    let configured = controller.clone();
    use_effect(use_reactive(&options, move |options| {
        configured.configure(options)
    }));

    let cleanup = controller.clone();
    use_drop(move || cleanup.disconnect());

    let menu = controller.clone();
    let menu_ref = use_callback(move |event: MountedEvent| {
        if let Some(element) = event.data().downcast::<DomElement>() {
            menu.set_menu(element);
        }
    });
    let trigger = controller.clone();
    let trigger_ref = use_callback(move |event: MountedEvent| {
        if let Some(element) = event.data().downcast::<DomElement>() {
            trigger.set_trigger(element);
        }
    });

    UseMenuPress {
        menu_ref,
        trigger_ref,
        controller,
    }
}
