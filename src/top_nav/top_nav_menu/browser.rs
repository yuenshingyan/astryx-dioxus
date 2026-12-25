use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::{EventHandler, MountedEvent, use_callback, use_drop, use_hook};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect, global};
use web_sys::{Element, Event, EventTarget, FocusOptions, Node, Window};

use crate::dropdown_menu::menu_platform::{
    Timer, closest, field, is_open, listen, matches, now, query,
};
use crate::utils::input_stream::InputSubscription;
use crate::utils::node_type::{is_element, is_node};

use super::glyph::GlyphLease;
use super::pick::is_mouse_pick;

const PEER_OPEN: &str = "astryx-top-nav-menu-open";
const SHOW_DELAY_MS: i32 = 150;
const HIDE_DELAY_MS: i32 = 200;
const HOVER_COOLDOWN_MS: f64 = 300.0;

pub(super) fn use_controller(request: EventHandler<bool>) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let cleanup = Rc::clone(&controller);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    use_callback(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        let mounted = event
            .data()
            .downcast::<Element>()
            .cloned()
            .and_then(|panel| Controller::mount(panel, request));
        *controller.borrow_mut() = mounted;
    })
}

struct Controller {
    state: Rc<State>,
    _glyph: GlyphLease,
    listeners: Vec<InputSubscription>,
}

impl Controller {
    fn mount(panel: Element, request: EventHandler<bool>) -> Option<Self> {
        let document = panel.owner_document()?;
        let view = document.default_view()?;
        let trigger = document.get_element_by_id(&format!("{}-trigger", panel.id()))?;
        let glyph = GlyphLease::new(&trigger)?;
        let state = Rc::new(State {
            nav: closest(&trigger, ".astryx-top-nav"),
            panel,
            trigger,
            view,
            request,
            hover_timer: RefCell::default(),
            pick_timer: RefCell::default(),
            pressed: RefCell::default(),
            last_release: RefCell::default(),
            is_hover_open: Cell::new(false),
            suppress_hover_until: Cell::new(0.0),
        });
        let mut controller = Self {
            state: Rc::clone(&state),
            _glyph: glyph,
            listeners: Vec::new(),
        };
        for (name, is_capture, handler) in [
            ("beforetoggle", false, State::before_toggle as Handler),
            ("toggle", false, State::toggle),
            ("pointerdown", false, State::pointer_down),
            ("pointerup", true, State::pointer_up),
            ("click", true, State::pick),
        ] {
            controller.listen(state.panel.as_ref(), name, is_capture, handler)?;
        }
        for name in ["pointerup", "pointercancel"] {
            controller.listen(state.view.as_ref(), name, false, State::clear_press)?;
        }
        controller.listen(document.as_ref(), "keydown", false, State::tab)?;
        if let Some(nav) = &state.nav {
            controller.listen(nav.as_ref(), PEER_OPEN, false, State::peer_open)?;
        }
        controller.listen(state.trigger.as_ref(), "click", true, State::activate)?;
        for target in [&state.trigger, &state.panel] {
            controller.listen(target.as_ref(), "pointerenter", false, State::enter)?;
            controller.listen(target.as_ref(), "pointerleave", false, State::leave)?;
        }
        Some(controller)
    }

    fn listen(
        &mut self,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
        handler: Handler,
    ) -> Option<()> {
        let state = Rc::downgrade(&self.state);
        self.listeners
            .push(listen(target, name, is_capture, false, move |event| {
                if let Some(state) = state.upgrade() {
                    handler(&state, event);
                }
            })?);
        Some(())
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        self.state.reset_pending();
    }
}

type Handler = fn(&Rc<State>, Event);

struct Press {
    id: f64,
    pointer_type: Option<String>,
}

struct Release {
    row: Option<Element>,
    pointer_type: Option<String>,
}

#[derive(Clone, Copy)]
enum PreviewAction {
    Show,
    Hide,
}

struct State {
    panel: Element,
    trigger: Element,
    nav: Option<Element>,
    view: Window,
    request: EventHandler<bool>,
    hover_timer: RefCell<Option<Timer>>,
    pick_timer: RefCell<Option<Timer>>,
    pressed: RefCell<Option<Press>>,
    last_release: RefCell<Option<Release>>,
    is_hover_open: Cell<bool>,
    suppress_hover_until: Cell<f64>,
}

impl State {
    fn requested_open(&self) -> bool {
        self.panel.get_attribute("data-open").as_deref() == Some("true")
    }

    fn focus_first(&self) {
        let first = query(&self.panel, "[role=menuitem]:not([aria-disabled=true])");
        focus(first.as_ref().unwrap_or(&self.panel));
    }

    fn reset_pending(&self) {
        self.hover_timer.borrow_mut().take();
        self.pick_timer.borrow_mut().take();
        self.pressed.borrow_mut().take();
        self.last_release.borrow_mut().take();
    }

    fn before_toggle(self: &Rc<Self>, event: Event) {
        if field(event.as_ref(), "newState").as_string().as_deref() == Some("closed") {
            // Closing an overlapping panel can expose a trigger under a stationary mouse.
            self.suppress_hover_until
                .set(now(&self.view) + HOVER_COOLDOWN_MS);
            self.is_hover_open.set(false);
            self.reset_pending();
        }
    }

    fn toggle(self: &Rc<Self>, _: Event) {
        if !is_open(&self.panel) {
            return;
        }
        if let Some(nav) = &self.nav {
            let _ = announce_open(&self.view, nav, &self.panel);
        }
        if !self.is_hover_open.get() {
            self.focus_first();
        }
    }

    fn peer_open(self: &Rc<Self>, event: Event) {
        if Object::is(&field(event.as_ref(), "detail"), self.panel.as_ref()) {
            return;
        }
        self.hover_timer.borrow_mut().take();
        if self.requested_open() {
            self.request.call(false);
        }
    }

    fn schedule_hover(self: &Rc<Self>, action: PreviewAction) {
        let delay = match action {
            PreviewAction::Show => SHOW_DELAY_MS,
            PreviewAction::Hide => HIDE_DELAY_MS,
        };
        let state = Rc::downgrade(self);
        let timer = Timer::new(&self.view, delay, move || {
            if let Some(state) = state.upgrade() {
                state.hover_timer.borrow_mut().take();
                match action {
                    PreviewAction::Show => {
                        state.is_hover_open.set(true);
                        state.request.call(true);
                    }
                    PreviewAction::Hide => state.request.call(false),
                }
            }
        });
        *self.hover_timer.borrow_mut() = timer;
    }

    fn enter(self: &Rc<Self>, event: Event) {
        if !is_mouse_pointer(&event) {
            return;
        }
        self.hover_timer.borrow_mut().take();
        if self.is_trigger_target(&event)
            && !self.requested_open()
            && now(&self.view) >= self.suppress_hover_until.get()
        {
            self.schedule_hover(PreviewAction::Show);
        }
    }

    fn leave(self: &Rc<Self>, event: Event) {
        if !is_mouse_pointer(&event) {
            return;
        }
        if self.is_trigger_target(&event) {
            self.suppress_hover_until.set(0.0);
        }
        self.hover_timer.borrow_mut().take();
        if self.is_hover_open.get() {
            self.schedule_hover(PreviewAction::Hide);
        }
    }

    fn is_trigger_target(&self, event: &Event) -> bool {
        let trigger: &EventTarget = self.trigger.as_ref();
        event.current_target().as_ref() == Some(trigger)
    }

    fn activate(self: &Rc<Self>, event: Event) {
        self.hover_timer.borrow_mut().take();
        if self.is_hover_open.get() && is_open(&self.panel) {
            // Promote a preview to persistent open without reaching the trigger's toggle.
            event.stop_propagation();
            self.is_hover_open.set(false);
            self.focus_first();
        }
    }

    fn pointer_down(self: &Rc<Self>, event: Event) {
        if !event.default_prevented()
            && field(event.as_ref(), "isPrimary").as_bool() == Some(true)
            && field(event.as_ref(), "button").as_f64() == Some(0.0)
            && let Some(id) = pointer_id(&event)
        {
            *self.pressed.borrow_mut() = Some(Press {
                id,
                pointer_type: pointer_type(&event),
            });
        }
    }

    fn pointer_up(self: &Rc<Self>, event: Event) {
        *self.last_release.borrow_mut() = Some(Release {
            row: event_row(&event),
            pointer_type: pointer_type(&event),
        });
    }

    fn clear_press(self: &Rc<Self>, event: Event) {
        let mut pressed = self.pressed.borrow_mut();
        if pressed
            .as_ref()
            .is_some_and(|press| Some(press.id) == pointer_id(&event))
        {
            pressed.take();
        }
    }

    fn pick(self: &Rc<Self>, event: Event) {
        let row = event_row(&event);
        let release = self.last_release.borrow_mut().take();
        let Some(row) = row.filter(|row| {
            closest(row, "[role=menu]").as_ref() == Some(&self.panel)
                && !matches(row, "[aria-disabled=true],[data-top-nav-keep-open=true]")
        }) else {
            return;
        };
        if self.is_mouse_pick(&event, &row, release.as_ref()) {
            return;
        }
        // The capture listener sees the pick before the row callback. Canceling
        // navigation doesn't cancel dismissal; should_keep_open opts out instead.
        self.pick_timer.borrow_mut().take();
        let state = Rc::downgrade(self);
        let timer = Timer::new(&self.view, 0, move || {
            if let Some(state) = state.upgrade() {
                state.pick_timer.borrow_mut().take();
                if state.trigger.is_connected() && is_open(&state.panel) {
                    focus(&state.trigger);
                    state.request.call(false);
                }
            }
        });
        *self.pick_timer.borrow_mut() = timer;
    }

    fn is_mouse_pick(&self, event: &Event, row: &Element, release: Option<&Release>) -> bool {
        let detail = field(event.as_ref(), "detail").as_f64();
        let constructor = field(event.as_ref(), "constructor");
        // NavHeadingMenu emits a plain MouseEvent in window pointerup capture,
        // before pointerup reaches the panel and before the press is cleared.
        let is_menu_press_click = !event.is_trusted()
            && detail == Some(0.0)
            && (has_constructor(&constructor, self.view.as_ref(), "MouseEvent")
                || has_constructor(&constructor, global().as_ref(), "MouseEvent"));
        let pressed = self.pressed.borrow();
        let pressed_pointer = pressed
            .as_ref()
            .filter(|_| is_menu_press_click)
            .and_then(|press| press.pointer_type.as_deref());
        let released_pointer = release
            .filter(|release| release.row.as_ref() == Some(row))
            .and_then(|release| release.pointer_type.as_deref());
        let capabilities = field(event.as_ref(), "sourceCapabilities");
        is_mouse_pick(
            pointer_type(event).as_deref(),
            pressed_pointer,
            released_pointer,
            detail.unwrap_or_default(),
            field(&capabilities, "firesTouchEvents").as_bool() == Some(true),
        )
    }

    fn tab(self: &Rc<Self>, event: Event) {
        if event.default_prevented()
            || field(event.as_ref(), "key").as_string().as_deref() != Some("Tab")
            || !event.target().is_some_and(|target| {
                is_node(target.as_ref())
                    && self.panel.contains(Some(target.unchecked_ref::<Node>()))
            })
        {
            return;
        }
        // Resume native Tab/Shift+Tab order from the trigger, without canceling the key.
        focus(&self.trigger);
        self.request.call(false);
    }
}

fn pointer_type(event: &Event) -> Option<String> {
    field(event.as_ref(), "pointerType").as_string()
}

fn is_mouse_pointer(event: &Event) -> bool {
    pointer_type(event).as_deref() == Some("mouse")
}

fn pointer_id(event: &Event) -> Option<f64> {
    field(event.as_ref(), "pointerId").as_f64()
}

fn event_row(event: &Event) -> Option<Element> {
    let target = event.target()?;
    is_element(target.as_ref())
        .then(|| closest(target.unchecked_ref(), "[role=menuitem]"))
        .flatten()
}

fn has_constructor(constructor: &JsValue, realm: &JsValue, name: &str) -> bool {
    let expected = field(realm, name);
    expected.is_function() && Object::is(constructor, &expected)
}

fn announce_open(view: &Window, nav: &Element, panel: &Element) -> Result<(), JsValue> {
    let constructor = field(view.as_ref(), "CustomEvent").dyn_into::<Function>()?;
    let init = Object::new();
    Reflect::set(init.as_ref(), &"detail".into(), panel.as_ref())?;
    let event = Reflect::construct(&constructor, &Array::of2(&PEER_OPEN.into(), init.as_ref()))?;
    nav.dispatch_event(event.unchecked_ref())?;
    Ok(())
}

fn focus(element: &Element) {
    if let Ok(method) = field(element.as_ref(), "focus").dyn_into::<Function>() {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = method.call1(element.as_ref(), options.as_ref());
    }
}
