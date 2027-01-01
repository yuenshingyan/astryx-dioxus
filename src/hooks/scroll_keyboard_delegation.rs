//! Native Tab entry shared by ScrollableArea and AppShell's main scroll region.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{
    Document, Element, Event, EventTarget, FocusEvent, HtmlElement, KeyboardEvent, Window,
};

use super::scroll_owner_registry::is_registered_scroll_owner;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const FOCUSABLE: &str = "a[href], button, input, select, textarea, summary, iframe, area[href], audio[controls], video[controls], [tabindex], [contenteditable]";
const PLAIN_ACTION: &str = "a[href], button";
const NESTED_OWNER: &str = "[contenteditable]:not([contenteditable=\"false\"]), [aria-activedescendant], [data-astryx-scroll-viewport], [data-astryx-shell]";

#[wasm_bindgen]
extern "C" {
    type RectList;

    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &RectList) -> u32;

    #[wasm_bindgen(extends = Element, js_name = Element)]
    type FocusCandidate;

    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &FocusCandidate) -> RectList;
}

/// Keep this handle with the viewport owner. Dropping it detaches native Tab tracking.
pub(crate) struct ScrollKeyboardDelegation {
    state: Rc<Delegation>,
    _listeners: Vec<InputSubscription>,
}

impl ScrollKeyboardDelegation {
    pub(crate) fn attach(viewport: &Element, content: Option<&Element>) -> Option<Self> {
        let document = viewport.owner_document()?;
        let view = document.default_view()?;
        let state = Rc::new_cyclic(|owner: &Weak<Delegation>| {
            let owner = owner.clone();
            Delegation {
                document,
                view,
                viewport: viewport.clone(),
                content: content.unwrap_or(viewport).clone(),
                state: RefCell::new(EntryState::default()),
                timer: Cell::new(None),
                reset: Closure::own_aborting(move || {
                    if let Some(owner) = owner.upgrade() {
                        owner.reset();
                    }
                }),
            }
        });
        let listeners = [
            state.listen(state.document.as_ref(), "keydown", true, |state, event| {
                if let Ok(event) = event.dyn_into() {
                    state.keydown(event);
                }
            }),
            state.listen(state.document.as_ref(), "focusin", true, |state, event| {
                if let Ok(event) = event.dyn_into() {
                    state.focusin(&event);
                }
            }),
            state.listen(state.viewport.as_ref(), "blur", false, |state, _| {
                state.clear_marker();
            }),
            state.listen(state.document.as_ref(), "keyup", true, |state, _| {
                state.reset()
            }),
            state.listen(state.document.as_ref(), "pointerdown", true, |state, _| {
                state.reset()
            }),
            state.listen(state.view.as_ref(), "blur", false, |state, _| state.reset()),
        ]
        .into_iter()
        .collect::<Option<_>>()?;
        Some(Self {
            state,
            _listeners: listeners,
        })
    }
}

impl Drop for ScrollKeyboardDelegation {
    fn drop(&mut self) {
        self.state.reset();
        self.state.clear_marker();
    }
}

#[derive(Default)]
struct EntryState {
    tab: Option<KeyboardEvent>,
    delegated: Option<HtmlElement>,
    should_restore: bool,
}

struct Delegation {
    document: Document,
    view: Window,
    viewport: Element,
    content: Element,
    state: RefCell<EntryState>,
    timer: Cell<Option<i32>>,
    reset: Closure<dyn Fn()>,
}

impl Delegation {
    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
        handler: impl Fn(&Self, Event) + 'static,
    ) -> Option<InputSubscription> {
        let owner = Rc::downgrade(self);
        listen_input(
            target,
            name,
            move |event| {
                if let Some(owner) = owner.upgrade() {
                    handler(&owner, event);
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture,
                ..InputListenerOptions::default()
            },
        )
        .ok()
    }

    fn reset(&self) {
        if let Some(timer) = self.timer.take() {
            self.view.clear_timeout_with_handle(timer);
        }
        let should_restore = {
            let mut state = self.state.borrow_mut();
            state.tab = None;
            std::mem::take(&mut state.should_restore)
        };
        if should_restore
            && self.viewport.get_attribute("tabindex").as_deref() == Some("-1")
            && (self.content != self.viewport
                || matches(&self.viewport, ".astryx-layout-content--scrollable"))
        {
            let _ = self.viewport.set_attribute("tabindex", "0");
        }
    }

    fn clear_marker(&self) {
        let _ = self.viewport.remove_attribute("data-tab-focus");
    }

    fn keydown(&self, event: KeyboardEvent) {
        self.reset();
        if tab_index(&self.viewport) != 0.0
            || event.key() != "Tab"
            || event.ctrl_key()
            || event.meta_key()
            || event.alt_key()
        {
            return;
        }
        let mut state = self.state.borrow_mut();
        if event.shift_key()
            && let Some(action) = &state.delegated
            && self.document.active_element().as_ref() == Some(action.as_ref())
            && self.viewport.contains(Some(action))
        {
            let _ = self.viewport.set_attribute("tabindex", "-1");
            state.should_restore = true;
        }
        state.tab = Some(event);
        self.timer.set(
            self.view
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.reset.as_js_value().unchecked_ref(),
                    0,
                )
                .ok(),
        );
    }

    fn focusin(&self, event: &FocusEvent) {
        let target = event.target();
        if target.as_ref() != Some(self.viewport.as_ref()) {
            let inside = target
                .as_ref()
                .and_then(|target| target.dyn_ref())
                .is_some_and(|node| self.viewport.contains(Some(node)));
            if !inside {
                self.state.borrow_mut().delegated = None;
            }
            return;
        }
        let tab = self.state.borrow_mut().tab.take();
        self.reset();
        self.state.borrow_mut().delegated = None;
        let Some(tab) = tab else { return };
        // A focus call during keydown is not native sequential focus navigation.
        if tab.default_prevented()
            || tab.event_phase() != 0
            || event
                .related_target()
                .is_some_and(|related| Some(related) != tab.target())
        {
            return;
        }
        if !tab.shift_key()
            && let Some(action) = self.first_action()
        {
            let _ = action.focus();
            if self.document.active_element().as_ref() == Some(action.as_ref()) {
                self.state.borrow_mut().delegated = Some(action);
                return;
            }
        }
        let _ = self.viewport.set_attribute("data-tab-focus", "");
    }

    fn first_action(&self) -> Option<HtmlElement> {
        let descendants = self.content.query_selector_all(FOCUSABLE).ok()?;
        let mut first = None;
        let root = (self.content != self.viewport && matches(&self.content, FOCUSABLE))
            .then(|| self.content.clone());
        for node in root.into_iter().chain(
            (0..descendants.length())
                .filter_map(|index| descendants.item(index))
                .map(JsCast::unchecked_into::<Element>),
        ) {
            let index = tab_index(&node);
            if (first.is_some() && index <= 0.0) || !self.is_sequential(&node, index) {
                continue;
            }
            // Positive tabindex can reorder even an action later in DOM order.
            if index > 0.0 {
                return None;
            }
            first = Some(node);
        }
        let first = first?;
        if !matches(&first, PLAIN_ACTION)
            || has_ancestor(&first, "[aria-hidden=\"true\"]")
            || matches(
                &first,
                "[aria-disabled=\"true\"], [aria-haspopup]:not([aria-haspopup=\"false\"])",
            )
        {
            return None;
        }
        let expected_role = if first.local_name() == "a" {
            "link"
        } else {
            "button"
        };
        for node in std::iter::successors(Some(first.clone()), |node| node.parent_element())
            .take_while(|node| node != &self.viewport)
        {
            if let Some(role) = node.get_attribute("role") {
                let role = role.trim().to_ascii_lowercase();
                if !role.is_empty()
                    && if node == first {
                        role != expected_role
                    } else {
                        !is_passive_role(&role)
                    }
                {
                    return None;
                }
            }
            let is_editable = Reflect::get(node.as_ref(), &"isContentEditable".into())
                .is_ok_and(|value| value == JsValue::TRUE);
            if is_editable || matches(&node, NESTED_OWNER) || is_registered_scroll_owner(&node) {
                return None;
            }
            let style = self.view.get_computed_style(&node).ok()??;
            let axis_scrolls = |size: i32, client: i32, property| {
                size - client > 1
                    && style
                        .get_property_value(property)
                        .is_ok_and(|value| matches!(value.as_str(), "auto" | "scroll" | "overlay"))
            };
            if axis_scrolls(node.scroll_width(), node.client_width(), "overflow-x")
                || axis_scrolls(node.scroll_height(), node.client_height(), "overflow-y")
            {
                return None;
            }
        }
        // Do not use this WASM instance's HTMLElement prototype for a child realm.
        (first.namespace_uri().as_deref() == Some("http://www.w3.org/1999/xhtml"))
            .then(|| first.unchecked_into())
    }

    fn is_sequential(&self, node: &Element, index: f64) -> bool {
        index >= 0.0
            && !matches(node, ":disabled")
            && !has_ancestor(node, "[inert], [hidden]")
            && node
                .unchecked_ref::<FocusCandidate>()
                .client_rects()
                .length()
                != 0
            && self
                .view
                .get_computed_style(node)
                .ok()
                .flatten()
                .is_some_and(|style| {
                    !style
                        .get_property_value("visibility")
                        .is_ok_and(|value| matches!(value.as_str(), "hidden" | "collapse"))
                })
    }
}

fn tab_index(element: &Element) -> f64 {
    Reflect::get(element.as_ref(), &"tabIndex".into())
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(-1.0)
}

fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

fn has_ancestor(element: &Element, selector: &str) -> bool {
    element.closest(selector).is_ok_and(|node| node.is_some())
}

fn is_passive_role(role: &str) -> bool {
    matches!(
        role,
        "article"
            | "banner"
            | "complementary"
            | "contentinfo"
            | "definition"
            | "directory"
            | "document"
            | "figure"
            | "form"
            | "generic"
            | "group"
            | "heading"
            | "list"
            | "listitem"
            | "main"
            | "navigation"
            | "none"
            | "note"
            | "paragraph"
            | "presentation"
            | "region"
            | "section"
            | "status"
            | "table"
            | "term"
    )
}
