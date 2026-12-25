use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Object, Reflect};
use web_sys::{Document, Element, FocusOptions, HtmlElement, Window};

use super::{TableInfiniteScroll, Trigger};
use crate::table::browser::{Listener, MutationObservation, construct_observer, query};

const COMMAND: &str = ".astryx-table-infinite-scroll__command";
const SENTINEL: &str = ".astryx-table-infinite-scroll__sentinel";
const READY: &str = "data-ready-epoch";

#[wasm_bindgen]
extern "C" {
    type IntersectionObserver;

    #[wasm_bindgen(method, structural)]
    fn observe(this: &IntersectionObserver, node: &Element);

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &IntersectionObserver);

    type IntersectionEntry;

    #[wasm_bindgen(method, getter, structural)]
    fn target(this: &IntersectionEntry) -> Element;

    #[wasm_bindgen(method, getter, structural, js_name = isIntersecting)]
    fn is_intersecting(this: &IntersectionEntry) -> bool;

    #[wasm_bindgen(js_namespace = console, js_name = warn)]
    fn console_warn(message: &str);
}

pub(in crate::table) fn warn(message: &str) {
    console_warn(message);
}

pub(super) fn use_mount(
    viewport_id: String,
    plugin: TableInfiniteScroll,
) -> EventHandler<MountedEvent> {
    let request = use_callback(move |epoch| plugin.invoke(Trigger::Automatic(epoch)));
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    use_drop({
        let slot = Rc::clone(&slot);
        move || drop(slot.borrow_mut().take())
    });
    EventHandler::new(move |event: MountedEvent| {
        drop(slot.borrow_mut().take());
        if let Some(surface) = event.data().downcast::<Element>() {
            *slot.borrow_mut() = Controller::attach(surface, &viewport_id, request);
        }
    })
}

struct Controller {
    _state: Rc<State>,
    _mutations: Option<MutationObservation>,
    _listeners: [Listener; 2],
}

impl Controller {
    fn attach(surface: &Element, viewport_id: &str, request: Callback<u32>) -> Option<Self> {
        let viewport = surface.closest("[data-astryx-scroll-viewport]").ok()??;
        if viewport
            .get_attribute("data-astryx-scroll-viewport")
            .as_deref()
            != Some(viewport_id)
        {
            return None;
        }
        let document = surface.owner_document()?;
        let view = document.default_view()?;
        let state = Rc::new(State {
            document: document.clone(),
            view: view.clone(),
            viewport: viewport.clone(),
            surface: surface.clone(),
            request,
            observation: RefCell::default(),
            generation: Cell::default(),
            focused: RefCell::default(),
        });
        let weak = Rc::downgrade(&state);
        let focus_in = Listener::new(document.as_ref(), "focusin", move |event| {
            if let Some(state) = weak.upgrade() {
                state.focus_in(event.target().and_then(|target| target.dyn_into().ok()));
            }
        })?;
        let weak = Rc::downgrade(&state);
        let focus_out = Listener::new(surface.as_ref(), "focusout", move |event| {
            if let Some(state) = weak.upgrade() {
                let target = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok());
                if let Some(command) =
                    target.filter(|target| state.focused.borrow().as_ref() == Some(target))
                {
                    let weak = weak.clone();
                    // Removal can blur before detachment; keep that snapshot for viewport focus repair.
                    let task = Closure::once_into_js(move || {
                        if let Some(state) = weak.upgrade()
                            && state.focused.borrow().as_ref() == Some(&command)
                            && command.is_connected()
                            && state.document.active_element().as_ref() != Some(&command)
                            && !state.hidden()
                        {
                            state.focused.borrow_mut().take();
                        }
                    });
                    state.view.queue_microtask(task.unchecked_ref());
                }
            }
        })?;
        let weak = Rc::downgrade(&state);
        let mutations = MutationObservation::new(&view, move |_| {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        });
        if let Some(mutations) = &mutations {
            mutations.observe(surface, &["childList", "attributes"], &["hidden", READY]);
            mutations.observe(&viewport, &["attributes"], &["data-axis"]);
        }
        state.focus_in(document.active_element());
        state.sync();
        Some(Self {
            _state: state,
            _mutations: mutations,
            _listeners: [focus_in, focus_out],
        })
    }
}

#[derive(PartialEq)]
struct Target {
    epoch: u32,
    node: Element,
    root: Option<Element>,
}

struct Observation {
    target: Target,
    generation: u32,
    observer: IntersectionObserver,
    _on_intersection: Closure<dyn Fn(Array)>,
    timeout: Cell<Option<i32>>,
    on_timeout: Closure<dyn Fn()>,
    view: Window,
}

impl Observation {
    fn clear_timeout(&self) {
        if let Some(id) = self.timeout.take() {
            self.view.clear_timeout_with_handle(id);
        }
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
        self.clear_timeout();
    }
}

struct State {
    document: Document,
    view: Window,
    viewport: Element,
    surface: Element,
    request: Callback<u32>,
    observation: RefCell<Option<Observation>>,
    generation: Cell<u32>,
    focused: RefCell<Option<Element>>,
}

impl State {
    fn hidden(&self) -> bool {
        self.surface.unchecked_ref::<HtmlElement>().hidden()
    }

    fn epoch(&self) -> Option<u32> {
        self.surface.get_attribute(READY)?.parse().ok()
    }

    fn focus_in(&self, target: Option<Element>) {
        *self.focused.borrow_mut() =
            target.filter(|target| query(&self.surface, COMMAND).as_ref() == Some(target));
    }

    fn repair_focus(&self) {
        if !self.hidden() {
            return;
        }
        let command = self.focused.borrow_mut().take();
        let Some(command) = command else { return };
        let active = self.document.active_element();
        let body = self.document.body().map(JsCast::unchecked_into::<Element>);
        if !command.is_connected()
            && (active == body || active.as_ref() == Some(&command))
            && self.viewport.is_connected()
        {
            let viewport = self.viewport.unchecked_ref::<HtmlElement>();
            // The scroll owner restores its usual tab-stop policy on blur.
            if !viewport.has_attribute("tabindex") {
                viewport.set_tab_index(-1);
            }
            let options = FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = viewport.focus_with_options(&options);
        }
    }

    fn target(&self) -> Option<Target> {
        if self.hidden() {
            return None;
        }
        // Native intersection already accounts for clipping by other ancestors.
        let root = matches!(
            self.viewport.get_attribute("data-axis").as_deref(),
            Some("block" | "both")
        )
        .then(|| self.viewport.clone());
        Some(Target {
            epoch: self.epoch()?,
            node: query(&self.surface, SENTINEL)?,
            root,
        })
    }

    fn sync(self: &Rc<Self>) {
        self.repair_focus();
        let target = self.target();
        let mut observation = self.observation.borrow_mut();
        if observation.as_ref().map(|current| &current.target) == target.as_ref() {
            return;
        }
        drop(observation.take());
        if let Some(target) = target {
            *observation = self.observe(target);
        }
    }

    fn observe(self: &Rc<Self>, target: Target) -> Option<Observation> {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let weak = Rc::downgrade(self);
        let on_intersection = Closure::own_aborting(move |entries: Array| {
            let Some(state) = weak.upgrade() else { return };
            let observation = state.observation.borrow();
            let Some(current) = observation
                .as_ref()
                .filter(|current| current.generation == generation)
            else {
                return;
            };
            let latest = entries
                .iter()
                .map(JsCast::unchecked_into::<IntersectionEntry>)
                .rfind(|entry| entry.target() == current.target.node);
            if let Some(latest) = latest {
                current.clear_timeout();
                if latest.is_intersecting() {
                    // Each ready epoch gets a new native entry after rows commit, never a request on the settlement stack.
                    current.timeout.set(
                        state
                            .view
                            .set_timeout_with_callback_and_timeout_and_arguments_0(
                                current.on_timeout.as_ref().unchecked_ref(),
                                0,
                            )
                            .ok(),
                    );
                }
            }
        });
        let weak = Rc::downgrade(self);
        let on_timeout = Closure::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                let epoch = state.take_intersection(generation);
                if let Some(epoch) = epoch {
                    state.request.call(epoch);
                }
            }
        });
        let options = Object::new();
        let null = JsValue::NULL;
        let root = target.root.as_ref().map_or(&null, |root| root.as_ref());
        Reflect::set(&options, &"root".into(), root).ok()?;
        Reflect::set(&options, &"rootMargin".into(), &"0px".into()).ok()?;
        Reflect::set(&options, &"threshold".into(), &0.into()).ok()?;
        let observer: IntersectionObserver = construct_observer(
            &self.view,
            "IntersectionObserver",
            &Array::of2(on_intersection.as_ref(), options.as_ref()),
        )?;
        observer.observe(&target.node);
        Some(Observation {
            target,
            generation,
            observer,
            _on_intersection: on_intersection,
            timeout: Cell::default(),
            on_timeout,
            view: self.view.clone(),
        })
    }

    fn take_intersection(&self, generation: u32) -> Option<u32> {
        let observation = self.observation.borrow();
        let current = observation
            .as_ref()
            .filter(|current| current.generation == generation)?;
        current.timeout.take()?;
        let target = &current.target;
        (target.node.is_connected() && !self.hidden() && self.epoch() == Some(target.epoch))
            .then_some(target.epoch)
    }
}
