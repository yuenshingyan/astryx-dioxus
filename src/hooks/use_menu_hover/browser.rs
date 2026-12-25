use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure, prelude::wasm_bindgen};
use web_sys::{
    Element as DomElement, Event as DomEvent, EventTarget, KeyboardEvent, MediaQueryList,
    MouseEvent, Node, PointerEvent, UiEvent, Window,
};

use super::policy::Preview;

#[wasm_bindgen]
extern "C" {
    type ClockWindow;
    type Performance;

    #[wasm_bindgen(method, getter, structural)]
    fn performance(this: &ClockWindow) -> Option<Performance>;

    #[wasm_bindgen(method, structural)]
    fn now(this: &Performance) -> f64;
}

pub(super) fn use_controller(request: EventHandler<bool>) -> EventHandler<MountedEvent> {
    let active = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = Rc::clone(&active);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let request = use_callback(move |next| request.call(next));
    use_callback(move |event: MountedEvent| {
        drop(active.borrow_mut().take());
        let controller = event
            .data()
            .downcast::<DomElement>()
            .cloned()
            .and_then(|panel| Controller::install(panel, request));
        *active.borrow_mut() = controller;
    })
}

struct Controller {
    _listeners: Vec<Listener>,
}

impl Controller {
    fn install(panel: DomElement, request: EventHandler<bool>) -> Option<Self> {
        let document = panel.owner_document()?;
        let trigger = document.get_element_by_id(&format!("{}-trigger", panel.id()))?;
        let view = document.default_view()?;
        let hover = view.match_media("(hover: hover)").ok()??;
        let clock = view.unchecked_ref::<ClockWindow>().performance()?;
        let session = Rc::new_cyclic(|session: &Weak<Session>| {
            let session = session.clone();
            let on_timeout = Closure::<dyn Fn()>::own_assert_unwind_safe(move || {
                if let Some(session) = session.upgrade() {
                    session.fire_timer();
                }
            });
            Session {
                panel,
                trigger,
                view,
                clock,
                hover,
                request,
                preview: Cell::new(Preview::default()),
                pending: Cell::new(None),
                on_timeout,
            }
        });
        let mut listeners = Vec::new();
        for element in [&session.trigger, &session.panel] {
            listeners.push(session.listen(
                element.as_ref(),
                "pointerenter",
                false,
                Session::enter,
            )?);
            listeners.push(session.listen(
                element.as_ref(),
                "pointerleave",
                false,
                Session::leave,
            )?);
        }
        listeners.push(session.listen(
            session.trigger.as_ref(),
            "click",
            true,
            Session::activate,
        )?);
        listeners.push(session.listen(session.panel.as_ref(), "toggle", false, Session::toggle)?);
        listeners.push(session.listen(document.as_ref(), "pointerdown", true, Session::press)?);
        listeners.push(session.listen(document.as_ref(), "keydown", true, Session::key)?);
        Some(Self {
            _listeners: listeners,
        })
    }
}

#[derive(Clone, Copy)]
enum Action {
    Show,
    Hide,
}

impl Action {
    fn delay_attribute(self) -> &'static str {
        match self {
            Self::Show => "data-show-delay",
            Self::Hide => "data-hide-delay",
        }
    }
}

#[derive(Clone, Copy)]
struct Pending {
    id: i32,
    action: Action,
}

struct Session {
    panel: DomElement,
    trigger: DomElement,
    view: Window,
    clock: Performance,
    hover: MediaQueryList,
    request: EventHandler<bool>,
    preview: Cell<Preview>,
    pending: Cell<Option<Pending>>,
    on_timeout: Closure<dyn Fn()>,
}

impl Session {
    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        handler: fn(&Self, DomEvent),
    ) -> Option<Listener> {
        let session = Rc::clone(self);
        Listener::bind(target, name, is_capture, move |event| {
            handler(&session, event)
        })
    }

    fn is_open(&self) -> bool {
        self.panel.matches(":popover-open").unwrap_or(false)
    }

    fn owns(&self, target: Option<EventTarget>) -> bool {
        target
            .and_then(|target| target.dyn_into::<Node>().ok())
            .is_some_and(|node| {
                self.trigger.contains(Some(&node)) || self.panel.contains(Some(&node))
            })
    }

    fn update_preview<T>(&self, update: impl FnOnce(&mut Preview) -> T) -> T {
        let mut preview = self.preview.get();
        let result = update(&mut preview);
        self.preview.set(preview);
        result
    }

    fn schedule(&self, action: Action) {
        // Read on each transition so prop updates apply without rebinding the panel.
        let delay = self
            .panel
            .get_attribute(action.delay_attribute())
            .and_then(|delay| delay.parse().ok())
            .unwrap_or_default();
        if let Ok(id) = self
            .view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                self.on_timeout.as_js_value().unchecked_ref(),
                delay,
            )
        {
            self.pending.set(Some(Pending { id, action }));
        }
    }

    fn cancel_timer(&self) {
        if let Some(pending) = self.pending.take() {
            self.view.clear_timeout_with_handle(pending.id);
        }
    }

    fn fire_timer(&self) {
        match self.pending.take().map(|pending| pending.action) {
            Some(Action::Show) if !self.is_open() && self.trigger.is_connected() => {
                self.update_preview(|preview| preview.open(self.clock.now()));
                self.request.call(true);
            }
            Some(Action::Hide) => {
                self.update_preview(Preview::hide);
                self.request.call(false);
            }
            _ => {}
        }
    }

    fn enter(&self, event: DomEvent) {
        if !mouse_pointer(&event) || !self.hover.matches() {
            return;
        }
        self.cancel_timer();
        let trigger: &EventTarget = self.trigger.as_ref();
        if event.current_target().as_ref() == Some(trigger)
            && !self.is_open()
            && self.preview.get().can_open(self.clock.now())
        {
            self.schedule(Action::Show);
        }
    }

    fn leave(&self, event: DomEvent) {
        if !mouse_pointer(&event) {
            return;
        }
        self.cancel_timer();
        let related = event.unchecked_ref::<MouseEvent>().related_target();
        if self.update_preview(|preview| preview.leave(self.owns(related))) {
            self.schedule(Action::Hide);
        }
    }

    fn toggle(&self, _: DomEvent) {
        if !self.is_open() {
            self.cancel_timer();
            self.update_preview(|preview| preview.closed(self.clock.now()));
        }
    }

    fn activate(&self, event: DomEvent) {
        self.cancel_timer();
        let detail = event.dyn_ref::<UiEvent>().map(UiEvent::detail);
        if self.update_preview(|preview| preview.activate(detail, self.clock.now())) {
            event.stop_propagation();
        }
    }

    fn press(&self, event: DomEvent) {
        if !self.is_open() && !self.owns(event.target()) {
            self.cancel_timer();
        }
    }

    fn key(&self, event: DomEvent) {
        if event
            .dyn_ref::<KeyboardEvent>()
            .is_some_and(|event| event.key() == "Escape")
            && (!self.is_open() || self.owns(event.target()))
        {
            self.cancel_timer();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.cancel_timer();
    }
}

fn mouse_pointer(event: &DomEvent) -> bool {
    event
        .dyn_ref::<PointerEvent>()
        .is_some_and(|event| event.pointer_type() == "mouse")
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    is_capture: bool,
    callback: Closure<dyn Fn(DomEvent)>,
}

impl Listener {
    fn bind(
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        callback: impl Fn(DomEvent) + 'static,
    ) -> Option<Self> {
        let callback = Closure::<dyn Fn(DomEvent)>::own_assert_unwind_safe(callback);
        target
            .add_event_listener_with_callback_and_bool(
                name,
                callback.as_js_value().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            is_capture,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
            self.is_capture,
        );
    }
}
