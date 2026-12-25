use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlElement, Window};

use super::ToastDismissReason;
use super::browser::{Listener, Observation, Timeout, matches, now};
use super::toast_gesture::{Swipe, SwipeDirection};

pub(super) fn use_timer(dismiss: EventHandler<ToastDismissReason>) -> impl Fn(MountedEvent) {
    let notify = use_callback(move |reason| {
        // Deliver after the native event so swipe cleanup precedes the caller's callback.
        spawn(async move { dismiss.call(reason) });
    });
    let controller = use_hook(|| Rc::new(RefCell::new(None::<InlineTimer>)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.take()));
    move |event| {
        let data = event.data();
        let Some(card) = data
            .downcast::<Element>()
            .and_then(|node| node.dyn_ref::<HtmlElement>())
        else {
            return;
        };
        drop(controller.take());
        controller.replace(InlineTimer::new(card, notify).ok());
    }
}

struct InlineTimer {
    _duration: Observation,
    _listeners: Vec<Listener>,
    _swipe: Swipe,
    state: Rc<State>,
}

struct State {
    card: HtmlElement,
    doc: Document,
    view: Window,
    dismiss: EventHandler<ToastDismissReason>,
    has_dismissed: Cell<bool>,
    is_live: Cell<bool>,
    is_hovered: Cell<bool>,
    is_gesturing: Cell<bool>,
    remaining: Cell<Option<f64>>,
    running: RefCell<Option<(f64, Timeout)>>,
}

impl InlineTimer {
    fn new(card: &HtmlElement, dismiss: EventHandler<ToastDismissReason>) -> Result<Self, JsValue> {
        let doc = card
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Toast has no owner document"))?;
        let view = doc
            .default_view()
            .ok_or_else(|| JsValue::from_str("Toast has no owner window"))?;
        let state = Rc::new(State {
            card: card.clone(),
            doc,
            view,
            dismiss,
            has_dismissed: Cell::new(false),
            is_live: Cell::new(true),
            is_hovered: Cell::new(matches(card, ":hover")),
            is_gesturing: Cell::new(false),
            remaining: Cell::new(None),
            running: RefCell::new(None),
        });
        let weak = Rc::downgrade(&state);
        let hold = weak.clone();
        let swipe_dismiss = weak.clone();
        let swipe = Swipe::new(
            card,
            || SwipeDirection::Down,
            move || weak.upgrade().is_some_and(|state| state.can_dismiss()),
            move |is_held| {
                if let Some(state) = hold.upgrade() {
                    state.is_gesturing.set(is_held);
                    state.sync();
                }
            },
            move || {
                if let Some(state) = swipe_dismiss.upgrade() {
                    state.request_dismiss(ToastDismissReason::Manual);
                }
            },
        )?;
        let weak = Rc::downgrade(&state);
        let duration = Observation::new(
            &state.view,
            card,
            &["data-duration"],
            false,
            false,
            move |_| {
                if let Some(state) = weak.upgrade() {
                    state.reset();
                }
            },
        )?;
        let listen = |target, name, run: fn(&Rc<State>)| {
            let weak = Rc::downgrade(&state);
            Listener::new(target, name, None, move |_| {
                if let Some(state) = weak.upgrade() {
                    run(&state);
                }
            })
        };
        let listeners = vec![
            listen(card.as_ref(), "mouseenter", |state| {
                state.is_hovered.set(true);
                state.sync();
            })?,
            listen(card.as_ref(), "mouseleave", |state| {
                state.is_hovered.set(false);
                state.sync();
            })?,
            listen(card.as_ref(), "focusin", State::sync)?,
            listen(card.as_ref(), "focusout", State::after_focusout)?,
            listen(state.view.as_ref(), "blur", State::sync)?,
            listen(state.view.as_ref(), "focus", State::sync)?,
        ];
        state.reset();
        Ok(Self {
            _duration: duration,
            _listeners: listeners,
            _swipe: swipe,
            state,
        })
    }
}

impl Drop for InlineTimer {
    fn drop(&mut self) {
        self.state.is_live.set(false);
        self.state.stop();
    }
}

impl State {
    fn can_dismiss(&self) -> bool {
        self.is_live.get()
            && !self.has_dismissed.get()
            && !self.card.has_attribute("data-dismissed")
    }

    fn request_dismiss(&self, reason: ToastDismissReason) {
        if self.can_dismiss() {
            self.has_dismissed.set(true);
            self.stop();
            self.dismiss.call(reason);
        }
    }

    fn stop(&self) {
        if let Some((started, _)) = self.running.take()
            && let Some(remaining) = self.remaining.get()
        {
            // Keep a full second to read after a pause near the original deadline.
            self.remaining
                .set(Some((remaining - (now(&self.view) - started)).max(1000.0)));
        }
    }

    fn reset(self: &Rc<Self>) {
        self.stop();
        self.remaining.set(
            self.card
                .get_attribute("data-duration")
                .and_then(|value| value.parse().ok()),
        );
        self.sync();
    }

    fn sync(self: &Rc<Self>) {
        if !self.can_dismiss()
            || self.is_hovered.get()
            || self.is_gesturing.get()
            || !self.doc.has_focus().unwrap_or(false)
            || self
                .doc
                .active_element()
                .is_some_and(|active| self.card.contains(Some(&active)))
        {
            self.stop();
        } else if self.running.borrow().is_none()
            && let Some(remaining) = self.remaining.get()
        {
            let started = now(&self.view);
            let weak = Rc::downgrade(self);
            let timer = Timeout::new(&self.view, remaining, move || {
                if let Some(state) = weak.upgrade() {
                    state.request_dismiss(ToastDismissReason::Auto);
                }
            });
            self.running.replace(timer.map(|timer| (started, timer)));
        }
    }

    fn after_focusout(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let callback = Closure::once_into_js(move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        });
        self.view.queue_microtask(callback.unchecked_ref());
    }
}
