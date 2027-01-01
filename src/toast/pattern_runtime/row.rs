use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::Number;
use web_sys::{
    Document, Element, Event, EventTarget, FocusEvent as DomFocusEvent, HtmlElement, Node, Window,
};

use super::viewport::ViewportLink;
use crate::theme::pattern_media::PatternMedia;
use crate::toast::browser::{Listener, Timeout, field, now};

mod gesture;

use self::gesture::Swipe;

pub(super) fn use_row(on_remove: EventHandler<()>) -> (impl Fn(MountedEvent), impl Fn()) {
    let notify = use_callback(move |()| {
        // Let native event/transition dispatch finish before the caller changes its entries.
        spawn(async move { on_remove.call(()) });
    });
    let viewport = ViewportLink::current();
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Row>)));
    let cleanup = slot.clone();
    use_drop(move || drop(cleanup.take()));
    let mounted = slot.clone();
    (
        move |event: MountedEvent| {
            let data = event.data();
            let Some(row) = data.downcast::<Element>() else {
                return;
            };
            drop(mounted.take());
            mounted.replace(Row::new(row, viewport.clone(), notify));
        },
        move || {
            let state = slot.borrow().as_ref().map(|row| row.state.clone());
            if let Some(state) = state {
                state.dismiss();
            }
        },
    )
}

struct Row {
    listeners: Vec<Listener>,
    media: Option<PatternMedia>,
    announcement: Option<Frame>,
    state: Rc<State>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Active,
    Exiting,
    Removed,
    Disposed,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Hold {
    Pointer,
    Focus,
    Window,
    Gesture,
}

struct State {
    row: Element,
    card: HtmlElement,
    root: Element,
    viewport: ViewportLink,
    doc: Document,
    view: Window,
    notify: EventHandler<()>,
    phase: Cell<Phase>,
    holds: RefCell<HashSet<Hold>>,
    remaining: Cell<f64>,
    running: RefCell<Option<(f64, Timeout)>>,
    settle: RefCell<Option<Timeout>>,
    exit: RefCell<Option<Timeout>>,
    swipe: Swipe,
}

impl Row {
    fn new(row: &Element, viewport: ViewportLink, notify: EventHandler<()>) -> Option<Self> {
        let root = row.closest(".astryx-demo-toast-viewport").ok()??;
        let card: HtmlElement = row.query_selector(".astryx-toast").ok()??.dyn_into().ok()?;
        let media = row.query_selector(".astryx-demo-toast-media").ok()??;
        let doc = row.owner_document()?;
        let view = doc.default_view()?;
        let media = PatternMedia::watch(&view, &card, &media);
        let state = Rc::new(State {
            row: row.clone(),
            card,
            root,
            viewport,
            doc,
            view,
            notify,
            phase: Cell::new(Phase::Active),
            holds: RefCell::default(),
            remaining: Cell::new(5000.0),
            running: RefCell::default(),
            settle: RefCell::default(),
            exit: RefCell::default(),
            swipe: Swipe::default(),
        });
        let listeners = state.listeners()?;
        if !state.doc.has_focus().unwrap_or(false) {
            state.pause(Hold::Window);
        }
        state.start();
        let weak = Rc::downgrade(&state);
        state
            .settle
            .replace(Timeout::new(&state.view, state.timing(), move || {
                if let Some(state) = weak.upgrade() {
                    state.settle();
                }
            }));
        let weak = Rc::downgrade(&state);
        // The child-list observer opens the popover before the polite writer queues text.
        let announcement = Frame::new(&state.view, move || {
            if let Some(state) = weak.upgrade() {
                state.announce();
            }
        });
        Some(Self {
            listeners,
            media,
            announcement,
            state,
        })
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        self.state.phase.set(Phase::Disposed);
        self.listeners.clear();
        drop(self.media.take());
        drop(self.announcement.take());
        self.state.running.take();
        self.state.exit.take();
        self.state.settle.take();
        self.state.handoff();
    }
}

impl State {
    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &'static str,
        passive: Option<bool>,
        run: fn(&Rc<Self>, Event),
    ) -> Option<Listener> {
        let weak = Rc::downgrade(self);
        Listener::new(target, name, passive, move |event| {
            if let Some(state) = weak.upgrade() {
                run(&state, event);
            }
        })
        .ok()
    }

    fn listeners(self: &Rc<Self>) -> Option<Vec<Listener>> {
        let card = self.card.as_ref();
        let mut listeners = vec![
            self.listen(&self.row, "transitionend", None, Self::transition_end)?,
            self.listen(card, "mouseenter", None, |state, _| {
                state.pause(Hold::Pointer)
            })?,
            self.listen(card, "mouseleave", None, |state, _| {
                state.resume(Hold::Pointer)
            })?,
            self.listen(card, "focusin", None, |state, _| state.pause(Hold::Focus))?,
            self.listen(card, "focusout", None, Self::focus_out)?,
            self.listen(&self.view, "blur", None, |state, _| {
                state.pause(Hold::Window)
            })?,
            self.listen(&self.view, "focus", None, |state, _| {
                state.resume(Hold::Window)
            })?,
        ];
        self.listen_swipe(&mut listeners)?;
        Some(listeners)
    }

    fn focus_out(self: &Rc<Self>, event: Event) {
        let related = event
            .dyn_ref::<DomFocusEvent>()
            .and_then(DomFocusEvent::related_target)
            .and_then(|target| target.dyn_into::<Node>().ok());
        if !self.card.contains(related.as_ref()) {
            self.resume(Hold::Focus);
        }
    }

    fn start(self: &Rc<Self>) {
        if self.phase.get() != Phase::Active || !self.holds.borrow().is_empty() {
            return;
        }
        self.running.take();
        let started = now(&self.view);
        let weak = Rc::downgrade(self);
        let timer = Timeout::new(&self.view, self.remaining.get(), move || {
            if let Some(state) = weak.upgrade() {
                state.dismiss();
            }
        });
        self.running.replace(timer.map(|timer| (started, timer)));
    }

    fn pause(&self, hold: Hold) {
        let mut holds = self.holds.borrow_mut();
        let was_running = holds.is_empty();
        holds.insert(hold);
        if was_running && let Some((started, _timer)) = self.running.take() {
            self.remaining
                .set((self.remaining.get() - (now(&self.view) - started)).max(1000.0));
        }
    }

    fn resume(self: &Rc<Self>, hold: Hold) {
        let mut holds = self.holds.borrow_mut();
        if !holds.remove(&hold) {
            return;
        }
        if holds.contains(&Hold::Focus) && !self.card.contains(self.doc.active_element().as_deref())
        {
            holds.remove(&Hold::Focus);
        }
        drop(holds);
        self.start();
    }

    fn dismiss(self: &Rc<Self>) {
        if self.phase.get() != Phase::Active {
            return;
        }
        self.phase.set(Phase::Exiting);
        self.running.take();
        self.handoff();
        if self.phase.get() == Phase::Disposed {
            return;
        }
        let _ = self.row.set_attribute("data-exiting", "");
        let weak = Rc::downgrade(self);
        // A throttled tab may never deliver a transitionend.
        self.exit
            .replace(Timeout::new(&self.view, self.timing(), move || {
                if let Some(state) = weak.upgrade() {
                    state.remove();
                }
            }));
    }

    fn remove(&self) {
        if self.phase.get() == Phase::Exiting {
            self.phase.set(Phase::Removed);
            self.notify.call(());
        }
    }

    fn settle(&self) {
        if self.phase.get() == Phase::Active {
            let _ = self.row.set_attribute("data-settled", "");
        }
    }

    fn transition_end(self: &Rc<Self>, event: Event) {
        if event.target().as_ref() != Some(self.row.as_ref())
            || field(event.as_ref(), "propertyName").as_string().as_deref()
                != Some("grid-template-rows")
        {
            return;
        }
        if self.phase.get() == Phase::Exiting {
            self.remove();
        } else {
            self.settle();
        }
    }

    fn timing(&self) -> f64 {
        // Use the first computed duration (in seconds), including reduced motion.
        let duration = self
            .view
            .get_computed_style(&self.row)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("transition-duration").ok())
            .map_or(f64::NAN, |duration| Number::parse_float(&duration));
        duration * 1000.0 + 50.0
    }

    fn handoff(&self) {
        if let Some(viewport) = self.viewport.for_root(&self.root) {
            viewport.handoff(&self.row);
        }
    }

    fn is_eligible(&self) -> bool {
        self.phase.get() == Phase::Active
            && self.row.is_connected()
            && !self.row.has_attribute("data-exiting")
    }

    fn announce(self: &Rc<Self>) {
        if self.is_eligible()
            && let Some(viewport) = self.viewport.for_root(&self.root)
        {
            let weak = Rc::downgrade(self);
            viewport.announce(&self.row, move || {
                weak.upgrade().is_some_and(|state| state.is_eligible())
            });
        }
    }
}

struct Frame {
    view: Window,
    handle: i32,
    _callback: Closure<dyn Fn()>,
}

impl Frame {
    fn new(view: &Window, handler: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(handler);
        let handle = view
            .request_animation_frame(callback.as_js_value().unchecked_ref())
            .ok()?;
        Some(Self {
            view: view.clone(),
            handle,
            _callback: callback,
        })
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        let _ = self.view.cancel_animation_frame(self.handle);
    }
}
