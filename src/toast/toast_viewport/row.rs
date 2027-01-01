use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::EventHandler;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Object;
use web_sys::{Document, Element, Event, FocusEvent, HtmlElement, Node, Window};

use crate::toast::ToastDismissReason;
use crate::toast::browser::{Listener, Timeout, field, matches, now};
use crate::toast::toast_gesture::{Swipe, SwipeDirection};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Hold {
    Pointer,
    Focus,
    Window,
    Gesture,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Active,
    Requested,
    Exiting,
}

pub(super) enum RowEvent {
    Dismiss(u64, ToastDismissReason),
    Exited(u64),
}

pub(super) struct Row {
    _listeners: Vec<Listener>,
    swipe: Swipe,
    state: Rc<State>,
}

struct State {
    row: Element,
    card: HtmlElement,
    doc: Document,
    view: Window,
    notify: EventHandler<RowEvent>,
    notification: Cell<Option<(u64, Phase)>>,
    holds: RefCell<HashSet<Hold>>,
    remaining: Cell<Option<f64>>,
    running: RefCell<Option<(f64, Timeout)>>,
    transition: RefCell<Option<Timeout>>,
}

impl Row {
    pub(super) fn new(
        row: Element,
        viewport: &HtmlElement,
        doc: &Document,
        view: &Window,
        notify: EventHandler<RowEvent>,
    ) -> Result<Self, JsValue> {
        let card = row
            .first_element_child()
            .and_then(|clip| clip.first_element_child())
            .and_then(|card| card.dyn_into::<HtmlElement>().ok())
            .ok_or_else(|| JsValue::from_str("Toast row has no card"))?;
        let state = Rc::new(State {
            row,
            card,
            doc: doc.clone(),
            view: view.clone(),
            notify,
            notification: Cell::new(None),
            holds: RefCell::new(HashSet::new()),
            remaining: Cell::new(None),
            running: RefCell::new(None),
            transition: RefCell::new(None),
        });
        let position = viewport.clone();
        let enabled = Rc::downgrade(&state);
        let hold = enabled.clone();
        let dismiss = enabled.clone();
        let swipe = Swipe::new(
            &state.card,
            move || {
                if position
                    .get_attribute("data-position")
                    .is_some_and(|position| position.starts_with("top"))
                {
                    SwipeDirection::Up
                } else {
                    SwipeDirection::Down
                }
            },
            move || {
                enabled
                    .upgrade()
                    .is_some_and(|state| state.active_id().is_some())
            },
            move |is_held| {
                if let Some(state) = hold.upgrade() {
                    if is_held {
                        state.pause(Hold::Gesture);
                    } else {
                        state.resume(Hold::Gesture);
                    }
                }
            },
            move || {
                if let Some(state) = dismiss.upgrade() {
                    state.request_dismiss(ToastDismissReason::Manual);
                }
            },
        )?;
        let listen = |target, name, run: fn(&Rc<State>, Event)| {
            let weak = Rc::downgrade(&state);
            Listener::new(target, name, None, move |event| {
                if let Some(state) = weak.upgrade() {
                    run(&state, event);
                }
            })
        };
        let listeners = vec![
            listen(state.row.as_ref(), "transitionend", |state, event| {
                if event
                    .target()
                    .as_ref()
                    .is_some_and(|target| Object::is(target.as_ref(), state.row.as_ref()))
                    && field(event.as_ref(), "propertyName").as_string().as_deref()
                        == Some("grid-template-rows")
                {
                    state.settle();
                }
            })?,
            listen(state.card.as_ref(), "mouseenter", |state, _| {
                state.pause(Hold::Pointer)
            })?,
            listen(state.card.as_ref(), "mouseleave", |state, _| {
                state.resume(Hold::Pointer)
            })?,
            listen(state.card.as_ref(), "focusin", |state, _| {
                state.pause(Hold::Focus)
            })?,
            listen(state.card.as_ref(), "focusout", |state, event| {
                let related = event
                    .dyn_ref::<FocusEvent>()
                    .and_then(FocusEvent::related_target)
                    .and_then(|target| target.dyn_into::<Node>().ok());
                if !state.card.contains(related.as_ref()) {
                    state.resume(Hold::Focus);
                }
            })?,
            listen(state.view.as_ref(), "blur", |state, _| {
                state.pause(Hold::Window)
            })?,
            listen(state.view.as_ref(), "focus", |state, _| {
                state.resume(Hold::Window)
            })?,
        ];
        Ok(Self {
            _listeners: listeners,
            swipe,
            state,
        })
    }

    pub(super) fn element(&self) -> &Element {
        &self.state.row
    }

    pub(super) fn sync(&self, announce: impl FnOnce(&Element, &HtmlElement, u64)) {
        let state = &self.state;
        let Some(id) = state
            .row
            .get_attribute("data-toast-id")
            .and_then(|id| id.parse::<u64>().ok())
        else {
            return;
        };
        let previous = state.notification.get();
        if previous.is_none_or(|(previous_id, _)| previous_id != id) {
            state.notification.set(Some((id, Phase::Active)));
            state.running.take();
            let _ = state.card.style().remove_property("--_toast-swipe-exit-y");
            state.remaining.set(
                state
                    .row
                    .get_attribute("data-duration")
                    .and_then(|value| value.parse::<f64>().ok())
                    .filter(|value| value.is_finite()),
            );
            for (source, is_held) in [
                (Hold::Window, !state.doc.has_focus().unwrap_or(false)),
                (Hold::Pointer, matches(&state.card, ":hover")),
                (Hold::Focus, state.contains_focus()),
            ] {
                let mut holds = state.holds.borrow_mut();
                if is_held {
                    holds.insert(source);
                } else {
                    holds.remove(&source);
                }
            }
            self.swipe.reset();
            if previous.is_none() {
                state.schedule_settle();
            }
            state.start();
        }
        if !state.row.has_attribute("data-exiting") {
            announce(&state.row, &state.card, id);
        } else if state.notification.get() != Some((id, Phase::Exiting)) {
            state.notification.set(Some((id, Phase::Exiting)));
            self.swipe.reset();
            state.running.take();
            state.schedule_settle();
        }
        // Reconciliation may remove the active element without dispatching focusout.
        if state.holds.borrow().contains(&Hold::Focus) && !state.contains_focus() {
            state.resume(Hold::Focus);
        }
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        self.state.notification.set(None);
        self.state.running.take();
        self.state.transition.take();
    }
}

impl State {
    fn contains_focus(&self) -> bool {
        self.doc
            .active_element()
            .is_some_and(|active| self.card.contains(Some(&active)))
    }

    fn active_id(&self) -> Option<u64> {
        self.notification
            .get()
            .and_then(|(id, phase)| (phase == Phase::Active).then_some(id))
    }

    fn start(self: &Rc<Self>) {
        if self.running.borrow().is_some()
            || !self.holds.borrow().is_empty()
            || self.active_id().is_none()
        {
            return;
        }
        let Some(remaining) = self.remaining.get() else {
            return;
        };
        let started = now(&self.view);
        let weak = Rc::downgrade(self);
        let timer = Timeout::new(&self.view, remaining, move || {
            if let Some(state) = weak.upgrade() {
                state.request_dismiss(ToastDismissReason::Auto);
            }
        });
        self.running.replace(timer.map(|timer| (started, timer)));
    }

    fn pause(&self, source: Hold) {
        self.holds.borrow_mut().insert(source);
        if let Some((started, _)) = self.running.take()
            && let Some(remaining) = self.remaining.get()
        {
            self.remaining
                .set(Some((remaining - (now(&self.view) - started)).max(1000.0)));
        }
    }

    fn resume(self: &Rc<Self>, source: Hold) {
        {
            let mut holds = self.holds.borrow_mut();
            holds.remove(&source);
            if !self.contains_focus() {
                holds.remove(&Hold::Focus);
            }
        }
        self.start();
    }

    fn request_dismiss(&self, reason: ToastDismissReason) {
        if let Some(id) = self.active_id() {
            self.notification.set(Some((id, Phase::Requested)));
            self.running.take();
            self.notify.call(RowEvent::Dismiss(id, reason));
        }
    }

    fn settle(&self) {
        self.transition.take();
        match self.notification.get() {
            Some((id, Phase::Exiting)) => self.notify.call(RowEvent::Exited(id)),
            Some(_) => {
                let _ = self.row.set_attribute("data-settled", "");
            }
            None => {}
        }
    }

    fn schedule_settle(self: &Rc<Self>) {
        self.transition.take();
        // Read the CSS duration so the fallback follows reduced motion and theme overrides.
        let duration = self
            .view
            .get_computed_style(&self.row)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("transition-duration").ok())
            .map_or(0.0, |duration| transition_ms(&duration));
        let weak = Rc::downgrade(self);
        self.transition
            .replace(Timeout::new(&self.view, duration + 50.0, move || {
                if let Some(state) = weak.upgrade() {
                    state.settle();
                }
            }));
    }
}

fn transition_ms(duration: &str) -> f64 {
    let duration = duration.split(',').next().unwrap_or_default().trim();
    if let Some(value) = duration.strip_suffix("ms") {
        value.parse().unwrap_or(0.0)
    } else {
        duration.trim_end_matches('s').parse::<f64>().unwrap_or(0.0) * 1000.0
    }
}
