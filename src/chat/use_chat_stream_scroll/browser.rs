use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Object;
use web_sys::{CssStyleDeclaration, Document, Element, EventTarget, FocusOptions, HtmlElement};

use super::super::browser::{Listener, after_event, call, get, set};
use super::{ChatLayoutScrollRef, ScrollButtonState};
use crate::utils::shared_resize_observer::{ResizeCallback, ResizeSubscription, observe_resize};

const LOCK_THRESHOLD: f64 = 10.0;
const BUTTON_THRESHOLD: f64 = 100.0;
const OVERFLOW_ANCHOR: &str = "overflow-anchor";
const DOCK_ROOM: &str = "--_chat-dock-room";

thread_local! {
    static OWNERS: RefCell<Vec<(Element, HtmlElement)>> = const { RefCell::new(Vec::new()) };
}

pub(super) struct StreamScroll {
    document: Document,
    root: HtmlElement,
    area: HtmlElement,
    dock: HtmlElement,
    messages: JsValue,
    last_message: RefCell<Option<JsValue>>,
    has_unread: Cell<bool>,
}

impl StreamScroll {
    pub(super) fn mount(id: &str) -> Option<Rc<Self>> {
        let document = web_sys::window()?.document()?;
        // ChatLayout supplies a numeric scope ID, not an arbitrary selector.
        let root: HtmlElement = document
            .query_selector(&format!("[data-astryx-chat-scroll=\"{id}\"]"))
            .ok()??
            .dyn_into()
            .ok()?;
        let area: HtmlElement = root
            .query_selector(":scope > .astryx-chat-layout__messages")
            .ok()??
            .dyn_into()
            .ok()?;
        let dock = root
            .query_selector(":scope > .astryx-chat-layout__dock")
            .ok()??
            .dyn_into()
            .ok()?;
        let messages = call(
            area.as_ref(),
            "getElementsByClassName",
            &["astryx-chat-message".into()],
        )
        .ok()?;
        Some(Rc::new(Self {
            document,
            root,
            area,
            dock,
            last_message: RefCell::new(latest_message(&messages)),
            messages,
            has_unread: Cell::new(false),
        }))
    }

    pub(super) fn connect(
        self: &Rc<Self>,
        reference: Option<&ChatLayoutScrollRef>,
        button_state: Signal<ScrollButtonState>,
    ) -> Option<Rc<ScrollConnection>> {
        let document_scroller = self.document.scrolling_element();
        let root: &Element = self.root.as_ref();
        let target = match reference {
            None => root.clone(),
            Some(ChatLayoutScrollRef::Document) => document_scroller.clone()?,
            Some(ChatLayoutScrollRef::ElementId(id)) => {
                let target = self.document.get_element_by_id(id)?;
                if target == *root || !target.contains(Some(root)) {
                    return None;
                }
                target
            }
        };
        let style: CssStyleDeclaration = get(target.as_ref(), "style").dyn_into().ok()?;
        let has_owner = OWNERS.with(|owners| {
            let mut owners = owners.borrow_mut();
            if owners
                .iter()
                .any(|(element, owner)| *element == target && owner.is_connected())
            {
                return true;
            }
            owners.retain(|(element, _)| *element != target);
            owners.push((target.clone(), self.root.clone()));
            false
        });
        if has_owner {
            return None;
        }
        let is_document = document_scroller.as_ref() == Some(&target);
        let connection = Rc::new(ScrollConnection {
            scroll: self.clone(),
            anchor_value: style
                .get_property_value(OVERFLOW_ANCHOR)
                .unwrap_or_default(),
            anchor_priority: style.get_property_priority(OVERFLOW_ANCHOR),
            style,
            last_top: Cell::new(scroll_top(&target)),
            target,
            is_external: reference.is_some(),
            is_pinned: Cell::new(false),
            last_reported: Cell::new(None),
            button_state,
            listeners: RefCell::default(),
            observations: RefCell::default(),
        });
        connection.set_pinned(true);
        let events: &EventTarget = if is_document {
            self.document.as_ref()
        } else {
            connection.target.as_ref()
        };
        connection
            .listen(events, "scroll", true, ScrollConnection::on_scroll)
            .ok()?;
        connection
            .listen(events, "scrollend", false, ScrollConnection::on_scroll_end)
            .ok()?;
        if is_document {
            let view = self.document.default_view()?;
            connection
                .listen(view.as_ref(), "resize", false, ScrollConnection::resize)
                .ok()?;
        }
        connection.resize();
        let mut nodes = vec![
            connection.target.clone(),
            self.root.clone().into(),
            self.area.clone().into(),
            self.dock.clone().into(),
        ];
        if is_document && let Some(body) = self.document.body() {
            nodes.push(body.into());
        }
        let weak = Rc::downgrade(&connection);
        let resized: ResizeCallback = Rc::new(move |_| {
            if let Some(connection) = weak.upgrade() {
                connection.resize();
            }
        });
        for (index, node) in nodes.iter().enumerate() {
            if !nodes[..index].contains(node) {
                connection.observations.borrow_mut().extend(observe_resize(
                    node,
                    resized.clone(),
                    true,
                ));
            }
        }
        Some(connection)
    }
}

pub(super) struct ScrollConnection {
    scroll: Rc<StreamScroll>,
    target: Element,
    style: CssStyleDeclaration,
    anchor_value: String,
    anchor_priority: String,
    is_external: bool,
    is_pinned: Cell<bool>,
    last_top: Cell<f64>,
    last_reported: Cell<Option<ScrollButtonState>>,
    button_state: Signal<ScrollButtonState>,
    listeners: RefCell<Vec<Listener>>,
    observations: RefCell<Vec<ResizeSubscription>>,
}

impl ScrollConnection {
    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &'static str,
        is_passive: bool,
        handler: fn(&Self),
    ) -> Result<(), JsValue> {
        let weak = Rc::downgrade(self);
        self.listeners
            .borrow_mut()
            .push(Listener::new(target, name, is_passive, move |_| {
                if let Some(connection) = weak.upgrade() {
                    handler(&connection);
                }
            })?);
        Ok(())
    }

    fn distance_from_end(&self) -> f64 {
        f64::from(self.target.scroll_height())
            - f64::from(self.target.client_height())
            - scroll_top(&self.target)
    }

    fn set_pinned(&self, is_pinned: bool) {
        if self.is_pinned.replace(is_pinned) == is_pinned {
            return;
        }
        if is_pinned {
            let _ = self.style.set_property(OVERFLOW_ANCHOR, "none");
        } else {
            let _ = self.style.set_property_with_priority(
                OVERFLOW_ANCHOR,
                &self.anchor_value,
                &self.anchor_priority,
            );
        }
    }

    fn report(&self) {
        let state = if self.scroll.has_unread.get() {
            ScrollButtonState::Unread
        } else if self.distance_from_end() > BUTTON_THRESHOLD {
            ScrollButtonState::ScrolledUp
        } else {
            ScrollButtonState::Hidden
        };
        if self.last_reported.replace(Some(state)) != Some(state) {
            let mut button_state = self.button_state;
            button_state.set(state);
        }
    }

    fn on_scroll(&self) {
        let top = scroll_top(&self.target);
        if self.distance_from_end() <= 1.0 {
            self.set_pinned(true);
        } else if top < self.last_top.get() {
            self.set_pinned(false);
        }
        self.last_top.set(top);
        self.report();
    }

    fn on_scroll_end(&self) {
        if self.distance_from_end() <= LOCK_THRESHOLD {
            self.set_pinned(true);
        }
    }

    fn jump(&self) {
        let options = Object::new();
        let _ = set(options.as_ref(), "top", &self.target.scroll_height().into());
        let _ = set(options.as_ref(), "behavior", &"instant".into());
        let _ = call(self.target.as_ref(), "scrollTo", &[options.into()]);
        self.last_top.set(scroll_top(&self.target));
        self.report();
    }

    fn resize(&self) {
        let latest = latest_message(&self.scroll.messages);
        let mut last = self.scroll.last_message.borrow_mut();
        if latest.is_some() && latest != *last && !self.is_pinned.get() {
            self.scroll.has_unread.set(true);
        }
        *last = latest;
        drop(last);
        if self.is_external {
            let _ = self.scroll.area.style().set_property(
                DOCK_ROOM,
                &format!("{}px", self.scroll.dock.offset_height()),
            );
        }
        if self.is_pinned.get() {
            self.jump();
        } else {
            self.report();
        }
    }

    pub(super) fn enqueue_activate(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        after_event(move || {
            if let Some(connection) = weak
                .upgrade()
                .filter(|connection| connection.scroll.root.is_connected())
            {
                connection.activate();
            }
        });
    }

    fn activate(&self) {
        if self
            .scroll
            .dock
            .query_selector(".astryx-chat-layout-scroll-button")
            .ok()
            .flatten()
            .is_some_and(|button| button.contains(self.scroll.document.active_element().as_deref()))
        {
            let target = self
                .scroll
                .area
                .query_selector("[role=\"log\"]")
                .ok()
                .flatten()
                .map(|target| target.unchecked_into::<HtmlElement>())
                .unwrap_or_else(|| self.scroll.root.clone());
            let options = FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = target.focus_with_options(&options);
        }
        self.scroll.has_unread.set(false);
        self.set_pinned(true);
        self.jump();
    }
}

impl Drop for ScrollConnection {
    fn drop(&mut self) {
        self.listeners.get_mut().clear();
        self.set_pinned(false);
        self.observations.get_mut().clear();
        let _ = self.scroll.area.style().remove_property(DOCK_ROOM);
        let _ = OWNERS.try_with(|owners| {
            owners
                .borrow_mut()
                .retain(|(target, owner)| *target != self.target || *owner != self.scroll.root)
        });
    }
}

fn latest_message(messages: &JsValue) -> Option<JsValue> {
    // Identity, rather than height, distinguishes arrivals from streaming updates.
    let length = get(messages, "length").as_f64()? as u32;
    let last = call(messages, "item", &[length.checked_sub(1)?.into()]).ok()?;
    (!last.is_null() && !last.is_undefined()).then_some(last)
}

fn scroll_top(target: &Element) -> f64 {
    get(target.as_ref(), "scrollTop")
        .as_f64()
        .unwrap_or_default()
}
