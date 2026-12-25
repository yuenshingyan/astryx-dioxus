use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Document, Element, Event, FocusEvent as DomFocusEvent, HtmlElement,
    KeyboardEvent as DomKeyEvent, Node,
};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};
use crate::toast::browser::{Listener, Observation, elements, popover};

const LIVE_ROW: &str = ".astryx-demo-toast-row:not([data-exiting])";

#[wasm_bindgen]
extern "C" {
    type FocusTarget;

    #[wasm_bindgen(method, structural, catch, js_name = focus)]
    fn restore_focus(this: &FocusTarget) -> Result<(), JsValue>;
}

type Slot = RefCell<Option<Viewport>>;

pub(super) fn use_viewport() -> impl Fn(MountedEvent) {
    let slot = use_context_provider(|| Rc::new(Slot::default()));
    let cleanup = slot.clone();
    use_drop(move || drop(cleanup.take()));
    move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data
            .downcast::<Element>()
            .and_then(|element| element.dyn_ref::<HtmlElement>())
        else {
            return;
        };
        drop(slot.take());
        slot.replace(Viewport::new(root));
    }
}

#[derive(Clone)]
pub(super) struct ViewportLink(Weak<Slot>);

impl ViewportLink {
    pub(super) fn current() -> Self {
        Self(try_consume_context::<Rc<Slot>>().map_or_else(Weak::new, |slot| Rc::downgrade(&slot)))
    }

    pub(super) fn for_root(&self, root: &Element) -> Option<Rc<State>> {
        let slot = self.0.upgrade()?;
        let slot = slot.borrow();
        slot.as_ref()
            .and_then(|viewport| (root == &*viewport.state.root).then(|| viewport.state.clone()))
    }
}

struct Viewport {
    _children: Observation,
    _focus_in: CaptureFocus,
    _keydown: Listener,
    state: Rc<State>,
}

pub(super) struct State {
    root: HtmlElement,
    doc: Document,
    announcer: Announcer,
    announced: RefCell<HashSet<String>>,
    previous: RefCell<Option<Element>>,
    return_target: RefCell<Option<Element>>,
}

impl Viewport {
    fn new(root: &HtmlElement) -> Option<Self> {
        let doc = root.owner_document()?;
        let view = doc.default_view()?;
        let previous = doc.active_element();
        let state = Rc::new(State {
            root: root.clone(),
            doc,
            announcer: Announcer::new(),
            announced: RefCell::default(),
            previous: RefCell::new(previous.clone()),
            return_target: RefCell::new(previous),
        });
        state.announcer.prepare(root, AnnouncePoliteness::Polite);
        let weak = Rc::downgrade(&state);
        let children = Observation::new(&view, root, &[], true, false, move |_| {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        })
        .ok()?;
        let weak = Rc::downgrade(&state);
        let focus_in = CaptureFocus::new(&state.doc, move |event| {
            if let Some(state) = weak.upgrade()
                && let Some(event) = event.dyn_ref::<DomFocusEvent>()
            {
                state.record_focus(event);
            }
        })?;
        let weak = Rc::downgrade(&state);
        let keydown = Listener::new(&state.doc, "keydown", None, move |event| {
            if let Some(state) = weak.upgrade()
                && let Some(event) = event.dyn_ref::<DomKeyEvent>()
            {
                state.focus_shortcut(event);
            }
        })
        .ok()?;
        state.sync();
        Some(Self {
            _children: children,
            _focus_in: focus_in,
            _keydown: keydown,
            state,
        })
    }
}

impl Drop for State {
    fn drop(&mut self) {
        self.announcer.withdraw_pending();
        popover(&self.root, false);
    }
}

impl State {
    fn sync(&self) {
        popover(&self.root, self.root.child_element_count() != 0);
    }

    fn record_focus(&self, event: &DomFocusEvent) {
        let target = event
            .target()
            .and_then(|event| event.dyn_into::<Element>().ok());
        if !self.root.contains(target.as_deref()) {
            self.previous.replace(target);
        } else if !event
            .related_target()
            .and_then(|target| target.dyn_into::<Node>().ok())
            .is_some_and(|related| self.root.contains(Some(&related)))
        {
            self.return_target.replace(self.previous.borrow().clone());
        }
    }

    fn focus_shortcut(&self, event: &DomKeyEvent) {
        if event.key() == "F6"
            && let Some(target) = elements(&self.root, LIVE_ROW)
                .last()
                .and_then(first_control)
        {
            event.prevent_default();
            let _ = target.focus();
        }
    }

    pub(super) fn handoff(&self, row: &Element) {
        if !row.contains(self.doc.active_element().as_deref()) {
            return;
        }
        if let Some(target) = elements(&self.root, LIVE_ROW)
            .filter(|candidate| candidate != row)
            .last()
            .and_then(first_control)
        {
            let _ = target.focus();
        } else {
            // Focusing synchronously dispatches focusin back into this viewport.
            let target = self.return_target.borrow().clone();
            if let Some(target) = target.filter(|target| target.is_connected()) {
                let _ = target.unchecked_ref::<FocusTarget>().restore_focus();
            }
        }
    }

    pub(super) fn announce(&self, row: &Element, is_eligible: impl Fn() -> bool + 'static) {
        let Some(id) = row.get_attribute("data-toast-id") else {
            return;
        };
        if !self.announced.borrow_mut().insert(id) {
            return;
        }
        if let Some(text) = row
            .query_selector(".astryx-demo-toast-body")
            .ok()
            .flatten()
            .and_then(|body| body.text_content())
        {
            self.announcer
                .announce(row, text, AnnouncePoliteness::Polite, is_eligible);
        }
    }
}

fn first_control(row: Element) -> Option<HtmlElement> {
    row.query_selector("button:not(:disabled)")
        .ok()
        .flatten()?
        .dyn_into()
        .ok()
}

struct CaptureFocus {
    doc: Document,
    callback: Closure<dyn Fn(Event)>,
}

impl CaptureFocus {
    fn new(doc: &Document, handler: impl Fn(Event) + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(handler);
        doc.add_event_listener_with_callback_and_bool(
            "focusin",
            callback.as_js_value().unchecked_ref(),
            true,
        )
        .ok()?;
        Some(Self {
            doc: doc.clone(),
            callback,
        })
    }
}

impl Drop for CaptureFocus {
    fn drop(&mut self) {
        let _ = self.doc.remove_event_listener_with_callback_and_bool(
            "focusin",
            self.callback.as_js_value().unchecked_ref(),
            true,
        );
    }
}
