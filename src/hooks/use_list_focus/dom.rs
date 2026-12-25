use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Map, Set};
use web_sys::{Element as DomElement, HtmlElement, KeyboardEvent as DomKeyEvent};

use super::{ListFocusItem, UseListFocus, UseListFocusOptions};

mod composite;
mod navigation;
mod platform;

pub(crate) use self::composite::{CompositeListFocus, CompositeListKind};
pub(crate) use self::navigation::menu_destination;

use self::navigation::{Navigation, Step, defers_to_editor, is_disabled};
use self::platform::{Observation, query_items};

// Navigation and ownership rules adapted from Astryx hooks/useListFocus.ts.
// See THIRD_PARTY_NOTICES.md.
struct Configuration {
    options: UseListFocusOptions,
    has_valid_item_selector: bool,
    has_valid_boundary: bool,
}

impl Configuration {
    fn new(root: &DomElement, options: &UseListFocusOptions) -> Self {
        Self {
            has_valid_item_selector: root.matches(&options.item_selector).is_ok(),
            has_valid_boundary: options
                .boundary_selector
                .as_deref()
                .is_none_or(|selector| root.matches(selector).is_ok()),
            options: options.clone(),
        }
    }
}

struct RovingState {
    observation: Option<Observation>,
    saved: Map<HtmlElement, JsValue>,
    tab_stop: Option<HtmlElement>,
}

impl Drop for RovingState {
    fn drop(&mut self) {
        drop(self.observation.take());
        self.saved
            .for_each(&mut |value, item| restore(&item, &value));
    }
}

fn restore(item: &HtmlElement, value: &JsValue) {
    if let Some(value) = value.as_string() {
        let _ = item.set_attribute("tabindex", &value);
    } else {
        let _ = item.remove_attribute("tabindex");
    }
}

pub(super) struct ListFocusController {
    root: DomElement,
    config: RefCell<Configuration>,
    roving: RefCell<Option<RovingState>>,
}

impl ListFocusController {
    fn new(root: &DomElement, options: &UseListFocusOptions) -> Self {
        Self {
            root: root.clone(),
            config: RefCell::new(Configuration::new(root, options)),
            roving: RefCell::new(None),
        }
    }

    fn update(self: &Rc<Self>, options: &UseListFocusOptions) {
        self.config.replace(Configuration::new(&self.root, options));
        if !options.has_roving_tab_index {
            self.disconnect();
            return;
        }
        self.enable_roving();
    }

    fn enable_roving(self: &Rc<Self>) {
        if self.roving.borrow().is_none() {
            let controller = Rc::downgrade(self);
            let observation = Observation::new(&self.root, move || {
                if let Some(controller) = controller.upgrade() {
                    controller.sync(None);
                }
            });
            self.roving.replace(Some(RovingState {
                observation,
                saved: Map::new_typed(),
                tab_stop: None,
            }));
        }
        self.sync(None);
    }

    fn disconnect(&self) {
        drop(self.roving.take());
    }

    fn owns(&self, target: Option<&DomElement>) -> bool {
        let config = self.config.borrow();
        // An invalid boundary must not silently broaden ownership to a nested level.
        config.has_valid_boundary
            && config
                .options
                .boundary_selector
                .as_deref()
                .is_none_or(|selector| {
                    target
                        .and_then(|target| target.closest(selector).ok().flatten())
                        .as_ref()
                        == Some(&self.root)
                })
    }

    fn owns_event(&self, event: &DomKeyEvent) -> bool {
        let target = event
            .target()
            .and_then(|target| target.dyn_into::<DomElement>().ok());
        self.owns(target.as_ref())
    }

    fn get_items(&self) -> Vec<HtmlElement> {
        let config = self.config.borrow();
        if !config.has_valid_item_selector {
            return Vec::new();
        }
        query_items(&self.root, &config.options.item_selector)
            .unwrap_or_default()
            .into_iter()
            .filter(|item| {
                self.owns(Some(item))
                    && item
                        .closest("[hidden],[inert]")
                        .ok()
                        .flatten()
                        .is_none_or(|hidden| {
                            hidden == self.root || !self.root.contains(Some(&hidden))
                        })
            })
            .collect()
    }

    fn sync(&self, preferred: Option<&HtmlElement>) {
        // A custom element reacting to an attribute write can dispatch focus synchronously.
        let Ok(mut roving) = self.roving.try_borrow_mut() else {
            return;
        };
        let Some(state) = roving.as_mut() else {
            return;
        };
        let items = self.get_items();
        let owned = Set::new_typed();
        for item in &items {
            owned.add(item);
        }
        state.saved.for_each(&mut |value, item| {
            if !owned.has(&item) {
                restore(&item, &value);
                state.saved.delete(&item);
            }
        });
        let enabled = || items.iter().filter(|item| !is_disabled(item));
        state.tab_stop = preferred
            .filter(|item| items.contains(item) && !is_disabled(item))
            .or_else(|| {
                state
                    .tab_stop
                    .as_ref()
                    .filter(|item| items.contains(item) && !is_disabled(item))
            })
            .or_else(|| {
                enabled().find(|item| item.get_attribute("tabindex").as_deref() == Some("0"))
            })
            .or_else(|| enabled().next())
            .cloned();
        for item in &items {
            let original = item.get_attribute("tabindex");
            if !state.saved.has(item) {
                state.saved.set(
                    item,
                    &original.as_deref().map_or(JsValue::NULL, JsValue::from_str),
                );
            }
            let value = if state.tab_stop.as_ref() == Some(item) {
                "0"
            } else {
                "-1"
            };
            if original.as_deref() != Some(value) {
                let _ = item.set_attribute("tabindex", value);
            }
        }
        if let Some(observation) = &state.observation {
            // Don't observe our own writes, even if a selector tests tabindex.
            observation.discard_records();
        }
    }

    fn active(&self) -> Option<DomElement> {
        self.root.owner_document()?.active_element()
    }

    fn current(&self, items: &[HtmlElement], active: Option<&DomElement>) -> Option<usize> {
        let active = active.filter(|active| self.owns(Some(active)))?;
        items
            .iter()
            .position(|item| item.unchecked_ref::<DomElement>() == active)
            .or_else(|| items.iter().position(|item| item.contains(Some(active))))
    }

    fn handle_focus(&self) {
        if !self.config.borrow().options.has_roving_tab_index {
            return;
        }
        let active = self.active();
        if self.owns(active.as_ref()) {
            let items = self.get_items();
            self.sync(
                self.current(&items, active.as_ref())
                    .map(|index| &items[index]),
            );
        }
    }

    fn focus(&self, item: &HtmlElement) -> bool {
        self.sync(None); // A freshly mounted generic target may need a tabindex before focus.
        let _ = item.focus();
        let is_focused = self.active().as_ref() == Some(item.unchecked_ref::<DomElement>());
        if is_focused {
            self.sync(Some(item));
        }
        is_focused
    }

    pub(super) fn focus_item(&self, index: i32) {
        let items = self.get_items();
        if !items.is_empty() {
            let index = (index.max(0) as usize).min(items.len() - 1);
            self.focus(&items[index]);
        }
    }

    fn focus_edge(&self, step: Step) -> bool {
        step.edge_items(&self.get_items())
            .any(|item| !is_disabled(item) && self.focus(item))
    }

    pub(super) fn focus_first(&self) -> bool {
        self.focus_edge(Step::Forward)
    }

    pub(super) fn focus_last(&self) -> bool {
        self.focus_edge(Step::Backward)
    }

    fn handle_key_down(&self, event: &DomKeyEvent, has_escape: bool) -> bool {
        if event.default_prevented()
            || event.is_composing()
            || event.ctrl_key()
            || event.alt_key()
            || event.meta_key()
            || !self.owns_event(event)
        {
            return false;
        }
        let key = event.key();
        if key == "Escape" {
            if has_escape {
                event.prevent_default();
            }
            return has_escape;
        }
        let (navigation, has_caret_guard, should_wrap) = {
            let config = self.config.borrow();
            let options = &config.options;
            let Some(navigation) = Navigation::for_key(
                &self.root,
                options.orientation,
                options.has_home_end,
                options.has_paging,
                &key,
            ) else {
                return false;
            };
            (navigation, options.has_caret_guard, options.wrap)
        };
        let active = self.active();
        if has_caret_guard {
            let target = event
                .target()
                .and_then(|target| target.dyn_into::<DomElement>().ok());
            if defers_to_editor(target.as_ref(), event, &key)
                || defers_to_editor(active.as_ref(), event, &key)
            {
                return false;
            }
        }
        event.prevent_default();
        let items = self.get_items();
        let current = self.current(&items, active.as_ref());
        match navigation {
            Navigation::Adjacent(step) => {
                if let Some(item) = step.adjacent(&items, current, should_wrap) {
                    self.focus(item);
                }
            }
            Navigation::Page(step) => {
                if let Some(index) = step
                    .page(&self.root, &items, current)
                    .filter(|&index| Some(index) != current)
                {
                    self.focus(&items[index]);
                }
            }
            Navigation::Edge(step) => {
                self.focus_edge(step);
            }
        }
        true
    }
}

struct ControllerState {
    dom: Option<Rc<ListFocusController>>,
    has_boundary: bool,
}

#[derive(Clone)]
pub(super) struct Controller(Rc<RefCell<ControllerState>>);

impl Controller {
    pub(super) fn current(&self) -> Option<Rc<ListFocusController>> {
        self.0.borrow().dom.clone()
    }

    fn clear(&self) {
        let dom = self.0.borrow_mut().dom.take();
        if let Some(dom) = dom {
            dom.disconnect();
        }
    }

    pub(super) fn owns_event(&self, event: &KeyboardEvent) -> bool {
        if !self.0.borrow().has_boundary {
            return true;
        }
        self.current().is_some_and(|dom| {
            event
                .data()
                .downcast::<DomKeyEvent>()
                .is_some_and(|event| dom.owns_event(event))
        })
    }

    pub(super) fn get_items(&self) -> Vec<ListFocusItem> {
        self.current().map_or_else(Vec::new, |dom| {
            dom.get_items()
                .into_iter()
                .map(|element| ListFocusItem { element })
                .collect()
        })
    }
}

pub(super) fn use_controller(options: UseListFocusOptions) -> UseListFocus {
    let controller = use_hook(|| {
        Controller(Rc::new(RefCell::new(ControllerState {
            dom: None,
            has_boundary: options.boundary_selector.is_some(),
        })))
    });

    let cleanup = controller.clone();
    use_drop(move || cleanup.clear());

    let mounted = controller.clone();
    let mount_options = options.clone();
    let list_ref = use_callback(move |event: MountedEvent| {
        if let Some(root) = event.data().downcast::<DomElement>() {
            mounted.clear();
            let dom = Rc::new(ListFocusController::new(root, &mount_options));
            if mount_options.has_roving_tab_index {
                dom.enable_roving();
            }
            *mounted.0.borrow_mut() = ControllerState {
                dom: Some(dom),
                has_boundary: mount_options.boundary_selector.is_some(),
            };
        }
    });

    let configured = controller.clone();
    use_effect(use_reactive(&options, move |options| {
        configured.0.borrow_mut().has_boundary = options.boundary_selector.is_some();
        if let Some(dom) = configured.current() {
            dom.update(&options);
        }
    }));

    let keyboard = controller.clone();
    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() {
            return;
        }
        let Some(dom) = keyboard.current() else {
            return;
        };
        let data = event.data();
        let Some(native) = data.downcast::<DomKeyEvent>() else {
            return;
        };
        if dom.handle_key_down(native, options.on_escape.is_some()) {
            event.prevent_default();
            if native.key() == "Escape"
                && let Some(callback) = options.on_escape
            {
                callback.call(());
            }
        }
    });

    let focus = controller.clone();
    let handle_focus = use_callback(move |_| {
        if let Some(dom) = focus.current() {
            dom.handle_focus();
        }
    });

    UseListFocus {
        list_ref,
        handle_key_down,
        handle_focus,
        controller,
    }
}
