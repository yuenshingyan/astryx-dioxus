mod dom;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::mem::take;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::Reflect;
use web_sys::{
    Element as DomElement, Event as DomEvent, EventTarget, HtmlElement, KeyboardEvent, MouseEvent,
};

use self::dom::{
    Dom, Listener, ScrollBehavior, ScrollPort, Timeout, bounds_top, closest_link, scroll_top,
};
use super::SpyConfig;

const SETTLE_TIMEOUT_MS: i32 = 1200;
const LANDING_TOLERANCE: f64 = 1.0;
const BOTTOM_TOLERANCE: f64 = 2.0;

type Ticket = u64;
type EndHandler = Option<EventHandler<String>>;

pub(super) fn use_controller(
    config: &SpyConfig,
    root: Signal<Option<MountedEvent>>,
    mut active: Signal<Option<String>>,
    on_active_id_change: Option<EventHandler<String>>,
    on_navigate_start: Option<EventHandler<String>>,
    on_navigate_end: EndHandler,
) {
    let is_controlled = config.is_controlled;
    let start = use_callback(move |id: String| {
        if let Some(handler) = on_navigate_start {
            handler.call(id.clone());
        }
        if is_controlled && let Some(handler) = on_active_id_change {
            handler.call(id);
        }
        on_navigate_end
    });
    let report_active = use_callback(move |(id, is_selection): (String, bool)| {
        if is_controlled {
            return;
        }
        let has_changed = active.peek().as_ref() != Some(&id);
        if has_changed {
            active.set(Some(id.clone()));
        }
        if (has_changed || is_selection)
            && let Some(handler) = on_active_id_change
        {
            handler.call(id);
        }
    });

    let owner = use_hook(|| Rc::new(RefCell::new(None::<Rc<Controller>>)));
    let cleanup = Rc::clone(&owner);
    use_drop(move || detach(&cleanup));

    use_effect(use_reactive(config, move |config: SpyConfig| {
        let outline = root.read().as_ref().and_then(mounted_element);
        let explicit = config
            .scroll_container_ref
            .and_then(|reference| reference.read().as_ref().and_then(mounted_element));
        let existing = owner.borrow().clone();
        let controller = match (existing, outline) {
            (Some(controller), Some(outline)) if controller.dom.outline == outline => controller,
            (_, Some(outline)) => {
                detach(&owner);
                let Some(dom) = Dom::new(outline) else {
                    return;
                };
                let controller = Controller::attach(dom, config.clone(), start, report_active);
                *owner.borrow_mut() = Some(Rc::clone(&controller));
                controller
            }
            (_, None) => {
                detach(&owner);
                return;
            }
        };
        controller.configure(config, explicit);
    }));
}

fn mounted_element(event: &MountedEvent) -> Option<DomElement> {
    event.data().downcast::<DomElement>().cloned()
}

fn detach(owner: &RefCell<Option<Rc<Controller>>>) {
    let previous = owner.borrow_mut().take();
    if let Some(controller) = previous {
        controller.close();
    }
}

struct Controller {
    dom: Dom,
    state: RefCell<State>,
    is_closed: Cell<bool>,
    frame: Cell<Option<i32>>,
    update_on_frame: Closure<dyn Fn(f64)>,
    spy_listeners: RefCell<Vec<Listener>>,
    activation_listeners: RefCell<Vec<Listener>>,
    sequence: Cell<Ticket>,
    pending_end: Cell<Option<(Ticket, EndHandler)>>,
    notices: RefCell<VecDeque<Notice>>,
    start: Callback<String, EndHandler>,
    report_active: Callback<(String, bool)>,
}

struct State {
    config: SpyConfig,
    explicit: Option<DomElement>,
    active: Option<String>,
    last_landing: Option<(DomElement, f64)>,
    navigation: Option<Navigation>,
}

struct Navigation {
    ticket: Ticket,
    id: String,
    hash: String,
    should_scroll: bool,
    motion: Option<Motion>,
}

struct Motion {
    landing: Rc<Landing>,
    _listeners: Vec<Listener>,
    _timeout: Timeout,
}

impl Motion {
    fn stop(self, dom: &Dom) {
        let landing = Rc::clone(&self.landing);
        // Detach manual/settle handlers before stopping the browser's animation.
        drop(self);
        landing.stop(dom);
    }
}

struct Landing {
    port: ScrollPort,
    top: f64,
}

impl Landing {
    fn has_arrived(&self, dom: &Dom) -> bool {
        (scroll_top(self.port.scroller(dom)) - self.top).abs() <= LANDING_TOLERANCE
    }

    fn stop(&self, dom: &Dom) {
        self.port.scroll_to(
            dom,
            scroll_top(self.port.scroller(dom)),
            ScrollBehavior::Instant,
        );
    }
}

enum Notice {
    Start(Ticket, String),
    Commit(Ticket),
    Active(String),
    Selected(String),
    End(Ticket, String),
}

enum Resolution {
    Selected,
    Missed,
    Interrupted,
}

impl Controller {
    fn attach(
        dom: Dom,
        config: SpyConfig,
        start: Callback<String, EndHandler>,
        report_active: Callback<(String, bool)>,
    ) -> Rc<Self> {
        let owner = Rc::new_cyclic(|weak: &Weak<Self>| {
            let weak = weak.clone();
            let update_on_frame = Closure::<dyn Fn(f64)>::new(move |_| {
                if let Some(owner) = weak.upgrade() {
                    owner.frame.set(None);
                    owner.update();
                }
            });
            Self {
                dom,
                state: RefCell::new(State {
                    config,
                    explicit: None,
                    active: None,
                    last_landing: None,
                    navigation: None,
                }),
                is_closed: Cell::new(false),
                frame: Cell::new(None),
                update_on_frame,
                spy_listeners: RefCell::new(Vec::new()),
                activation_listeners: RefCell::new(Vec::new()),
                sequence: Cell::new(0),
                pending_end: Cell::new(None),
                notices: RefCell::new(VecDeque::new()),
                start,
                report_active,
            }
        });
        // Listen after the renderer so canceling a link's native event still wins.
        *owner.activation_listeners.borrow_mut() = [
            owner.listen(owner.dom.view.as_ref(), "click", false, Self::click),
            owner.listen(owner.dom.view.as_ref(), "keydown", false, Self::space),
        ]
        .into_iter()
        .flatten()
        .collect();
        owner
    }

    fn configure(self: &Rc<Self>, config: SpyConfig, explicit: Option<DomElement>) {
        self.stop_spy();
        let should_track = !config.is_controlled && !config.ids.is_empty();
        let mut state = self.state.borrow_mut();
        if state.config.is_controlled && !config.is_controlled {
            state.active = None;
        }
        state.config = config;
        state.explicit = explicit;
        state.last_landing = None;
        drop(state);
        if !should_track {
            return;
        }
        let port = self.scroll_port();
        *self.spy_listeners.borrow_mut() = [
            self.listen(port.target(&self.dom), "scroll", true, |owner, _| {
                owner.on_scroll()
            }),
            self.listen(self.dom.view.as_ref(), "resize", true, |owner, _| {
                owner.schedule_update()
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.update();
    }

    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &'static str,
        is_passive: bool,
        event: impl Fn(&Rc<Self>, DomEvent) + 'static,
    ) -> Option<Listener> {
        let weak = Rc::downgrade(self);
        Listener::new(target, name, is_passive, move |value| {
            if let Some(owner) = weak.upgrade().filter(|owner| !owner.is_closed.get()) {
                event(&owner, value);
            }
        })
    }

    fn scroll_port(&self) -> ScrollPort {
        self.dom.scroll_port(self.state.borrow().explicit.as_ref())
    }

    fn update(self: &Rc<Self>) {
        let mut state = self.state.borrow_mut();
        let config = &state.config;
        if self.is_closed.get()
            || !self.dom.outline.is_connected()
            || config.is_controlled
            || state.navigation.is_some()
        {
            return;
        }
        let Some(first) = config.ids.first() else {
            return;
        };
        let port = self.dom.scroll_port(state.explicit.as_ref());
        let range = port.range(&self.dom);
        let top = match &port {
            ScrollPort::Viewport => self.dom.view.scroll_y().unwrap_or_default(),
            ScrollPort::Pane(pane) => scroll_top(pane),
        };
        let mut next = first;
        if range > BOTTOM_TOLERANCE && top >= range - BOTTOM_TOLERANCE {
            next = config.ids.last().unwrap_or(first);
        } else {
            for id in &config.ids {
                let Some(heading) = self
                    .dom
                    .document
                    .get_element_by_id(id)
                    .filter(|heading| port.contains(heading))
                else {
                    continue;
                };
                // Share the navigation landing line, including subpixel rounding at rest.
                if bounds_top(&heading)
                    > port.landing_line(&self.dom, &heading, config.offset) + LANDING_TOLERANCE
                {
                    break;
                }
                next = id;
            }
        }
        if state.active.as_ref() != Some(next) {
            let next = next.clone();
            state.active = Some(next.clone());
            drop(state);
            self.enqueue(Notice::Active(next));
        }
    }

    fn on_scroll(&self) {
        let port = self.scroll_port();
        let scroller = port.scroller(&self.dom);
        let mut state = self.state.borrow_mut();
        // An instant jump can dispatch its scroll event after navigation resolves.
        if state
            .last_landing
            .as_ref()
            .is_some_and(|(last, top)| last == scroller && *top == scroll_top(scroller))
        {
            return;
        }
        state.last_landing = None;
        self.schedule_update();
    }

    fn schedule_update(&self) {
        if !self.is_closed.get() && self.frame.get().is_none() {
            let handle = self
                .dom
                .view
                .request_animation_frame(self.update_on_frame.as_ref().unchecked_ref());
            self.frame.set(handle.ok());
        }
    }

    fn cancel_frame(&self) {
        if let Some(handle) = self.frame.take() {
            let _ = self.dom.view.cancel_animation_frame(handle);
        }
    }

    fn stop_spy(&self) {
        self.spy_listeners.borrow_mut().clear();
        self.cancel_frame();
    }

    fn owned_link(&self, event: &DomEvent, has_modifier: bool) -> Option<DomElement> {
        if event.default_prevented() || has_modifier || !self.dom.outline.is_connected() {
            return None;
        }
        let link = closest_link(event)?;
        let owner = link.closest("[data-astryx-outline-owner]").ok()??;
        (owner == self.dom.outline).then_some(link)
    }

    fn click(self: &Rc<Self>, event: DomEvent) {
        // A generic Event named "click" has no button and is not an activation.
        if Reflect::get(event.as_ref(), &"button".into())
            .ok()
            .and_then(|value| value.as_f64())
            != Some(0.0)
        {
            return;
        }
        let mouse = event.unchecked_ref::<MouseEvent>();
        let has_modifier =
            mouse.alt_key() || mouse.ctrl_key() || mouse.meta_key() || mouse.shift_key();
        let Some(link) = self.owned_link(&event, has_modifier) else {
            return;
        };
        let Some(hash) = link
            .get_attribute("href")
            .filter(|href| href.starts_with('#'))
        else {
            return;
        };
        if link.has_attribute("download")
            || link
                .get_attribute("target")
                .is_some_and(|target| !target.is_empty() && target != "_self")
        {
            return;
        }
        let Some(id) = link.get_attribute("data-astryx-outline-id") else {
            return;
        };
        let should_scroll = self.state.borrow().config.has_scroll_on_click;
        // Keep native fragment-link behavior for missing/out-of-pane targets.
        if should_scroll && self.heading_in(&id, &self.scroll_port()).is_none() {
            return;
        }
        event.prevent_default();
        self.begin(id, hash, should_scroll);
    }

    fn space(self: &Rc<Self>, event: DomEvent) {
        if !matches!(event_key(&event).as_deref(), Some(" " | "Spacebar")) {
            return;
        }
        let keyboard = event.unchecked_ref::<KeyboardEvent>();
        let has_modifier = keyboard.alt_key()
            || keyboard.ctrl_key()
            || keyboard.meta_key()
            || keyboard.shift_key();
        let Some(link) = self.owned_link(&event, has_modifier) else {
            return;
        };
        event.prevent_default();
        let should_scroll = self.state.borrow().config.has_scroll_on_click;
        if !keyboard.repeat()
            && (!should_scroll
                || link
                    .get_attribute("data-astryx-outline-id")
                    .is_some_and(|id| self.dom.document.get_element_by_id(&id).is_some()))
        {
            // Use the same renderer and click handler as Enter.
            link.unchecked_ref::<HtmlElement>().click();
        }
    }

    fn heading_in(&self, id: &str, port: &ScrollPort) -> Option<DomElement> {
        self.dom
            .document
            .get_element_by_id(id)
            .filter(|heading| port.contains(heading))
    }

    fn begin(self: &Rc<Self>, id: String, hash: String, should_scroll: bool) {
        self.cancel_frame();
        let ticket = self.sequence.get().wrapping_add(1);
        self.sequence.set(ticket);
        let mut state = self.state.borrow_mut();
        state.last_landing = None;
        let previous = state.navigation.replace(Navigation {
            ticket,
            id: id.clone(),
            hash,
            should_scroll,
            motion: None,
        });
        drop(state);
        let old_motion = previous.and_then(|nav| {
            self.enqueue(Notice::End(nav.ticket, nav.id));
            nav.motion
        });
        self.enqueue(Notice::Start(ticket, id));
        if let Some(motion) = old_motion {
            motion.stop(&self.dom);
        }
    }

    fn commit(self: &Rc<Self>, ticket: Ticket) {
        let (id, hash, should_scroll) = {
            let state = self.state.borrow();
            let Some(nav) = state.navigation.as_ref().filter(|nav| nav.ticket == ticket) else {
                return;
            };
            (nav.id.clone(), nav.hash.clone(), nav.should_scroll)
        };
        let heading = self.dom.document.get_element_by_id(&id);
        self.dom.push_fragment(&hash);
        if let Some(heading) = &heading {
            self.dom.focus_heading(heading);
        }
        if !self.is_current(ticket) {
            return;
        }
        if !should_scroll {
            self.finish(ticket, Resolution::Selected);
            return;
        }
        let port = self.scroll_port();
        let Some(heading) = heading.filter(|heading| port.contains(heading)) else {
            self.finish(ticket, Resolution::Missed);
            return;
        };
        let offset = self.state.borrow().config.offset;
        let top = (scroll_top(port.scroller(&self.dom)) + bounds_top(&heading)
            - port.landing_line(&self.dom, &heading, offset))
        .max(0.0)
        .min(port.range(&self.dom));
        let landing = Landing { port, top };
        if self.dom.prefers_reduced_motion() {
            landing
                .port
                .scroll_to(&self.dom, top, ScrollBehavior::Instant);
            self.resolve(ticket, &landing);
        } else if landing.has_arrived(&self.dom) {
            self.resolve(ticket, &landing);
        } else {
            self.start_motion(ticket, Rc::new(landing));
        }
    }

    fn start_motion(self: &Rc<Self>, ticket: Ticket, landing: Rc<Landing>) {
        let weak = Rc::downgrade(self);
        let timeout_landing = Rc::clone(&landing);
        let Some(timeout) = Timeout::new(&self.dom.view, SETTLE_TIMEOUT_MS, move || {
            if let Some(owner) = weak.upgrade() {
                owner.resolve(ticket, &timeout_landing);
            }
        }) else {
            self.resolve(ticket, &landing);
            return;
        };
        let target = landing.port.target(&self.dom);
        let settle_landing = Rc::clone(&landing);
        let listeners = [
            self.listen(
                landing.port.end_target(&self.dom),
                "scrollend",
                false,
                move |owner, _| {
                    if settle_landing.has_arrived(&owner.dom) {
                        owner.resolve(ticket, &settle_landing);
                    }
                },
            ),
            self.listen(target, "wheel", true, move |owner, _| {
                owner.finish(ticket, Resolution::Interrupted)
            }),
            self.listen(target, "touchmove", true, move |owner, _| {
                owner.finish(ticket, Resolution::Interrupted)
            }),
            self.listen(
                self.dom.view.as_ref(),
                "keydown",
                false,
                move |owner, event| {
                    if !event.default_prevented()
                        && event_key(&event).as_deref().is_some_and(is_scroll_key)
                    {
                        owner.finish(ticket, Resolution::Interrupted);
                    }
                },
            ),
        ];
        let mut state = self.state.borrow_mut();
        let Some(nav) = state.navigation.as_mut().filter(|nav| nav.ticket == ticket) else {
            return;
        };
        nav.motion = Some(Motion {
            landing: Rc::clone(&landing),
            _listeners: listeners.into_iter().flatten().collect(),
            _timeout: timeout,
        });
        drop(state);
        // Native scroll observers may run synchronously if scrollTo is wrapped by a caller.
        landing
            .port
            .scroll_to(&self.dom, landing.top, ScrollBehavior::Smooth);
    }

    fn is_current(&self, ticket: Ticket) -> bool {
        !self.is_closed.get()
            && self
                .state
                .borrow()
                .navigation
                .as_ref()
                .is_some_and(|nav| nav.ticket == ticket)
    }

    fn resolve(self: &Rc<Self>, ticket: Ticket, landing: &Landing) {
        if !self.is_current(ticket) {
            return;
        }
        if landing.has_arrived(&self.dom) {
            let scroller = landing.port.scroller(&self.dom);
            self.state.borrow_mut().last_landing = Some((scroller.clone(), scroll_top(scroller)));
            self.finish(ticket, Resolution::Selected);
        } else {
            self.finish(ticket, Resolution::Missed);
        }
    }

    fn finish(self: &Rc<Self>, ticket: Ticket, resolution: Resolution) {
        let mut state = self.state.borrow_mut();
        if state
            .navigation
            .as_ref()
            .is_none_or(|nav| nav.ticket != ticket)
        {
            return;
        }
        let Some(nav) = state.navigation.take() else {
            return;
        };
        let is_uncontrolled = !state.config.is_controlled;
        let is_selected = is_uncontrolled
            && matches!(resolution, Resolution::Selected)
            && state.config.ids.contains(&nav.id);
        if is_selected {
            state.active = Some(nav.id.clone());
        }
        drop(state);
        if is_selected {
            self.enqueue(Notice::Selected(nav.id.clone()));
        }
        self.enqueue(Notice::End(ticket, nav.id));
        if matches!(resolution, Resolution::Interrupted)
            && let Some(motion) = nav.motion
        {
            motion.stop(&self.dom);
        }
        if is_uncontrolled && matches!(resolution, Resolution::Missed | Resolution::Interrupted) {
            self.schedule_update();
        }
    }

    fn enqueue(self: &Rc<Self>, notice: Notice) {
        if self.is_closed.get() {
            return;
        }
        let mut notices = self.notices.borrow_mut();
        let should_schedule = notices.is_empty();
        notices.push_back(notice);
        drop(notices);
        if should_schedule {
            // Defer reports outside native event dispatch. The queued work never owns the mount.
            let weak = Rc::downgrade(self);
            let task = Closure::once_into_js(move || {
                if let Some(owner) = weak.upgrade() {
                    owner.dispatch();
                }
            });
            self.dom.view.queue_microtask(task.unchecked_ref());
        }
    }

    fn dispatch(self: &Rc<Self>) {
        let notices = take(&mut *self.notices.borrow_mut());
        for notice in notices {
            if self.is_closed.get() {
                return;
            }
            match notice {
                Notice::Start(ticket, id) => {
                    let end = self.start.call(id);
                    if self.is_closed.get() {
                        return;
                    }
                    self.pending_end.set(Some((ticket, end)));
                    // Start and controlled selection must run before history, focus, or scrolling.
                    self.enqueue(Notice::Commit(ticket));
                }
                Notice::Commit(ticket) => self.commit(ticket),
                Notice::Active(id) => self.report_active.call((id, false)),
                Notice::Selected(id) => self.report_active.call((id, true)),
                Notice::End(ticket, id) => {
                    if let Some((current, end)) = self.pending_end.get()
                        && current == ticket
                    {
                        self.pending_end.set(None);
                        if let Some(handler) = end {
                            handler.call(id);
                        }
                    }
                }
            }
        }
    }

    fn close(&self) {
        self.is_closed.set(true);
        self.stop_spy();
        self.activation_listeners.borrow_mut().clear();
        self.notices.borrow_mut().clear();
        self.pending_end.set(None);
        let nav = self.state.borrow_mut().navigation.take();
        if let Some(motion) = nav.and_then(|nav| nav.motion) {
            motion.stop(&self.dom);
        }
    }
}

fn event_key(event: &DomEvent) -> Option<String> {
    Reflect::get(event.as_ref(), &"key".into())
        .ok()?
        .as_string()
}

fn is_scroll_key(key: &str) -> bool {
    matches!(
        key,
        "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Home" | "End" | " " | "Spacebar"
    )
}
