// Adapted from Astryx hooks/useTreeFocus.ts. See THIRD_PARTY_NOTICES.md.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Number, Object, Reflect};
use web_sys::{
    Element as DomElement, EventTarget, HtmlElement, KeyboardEvent as DomKeyEvent, Node,
};

use super::{TreeFocusItem, TreeTypeahead, UseTreeFocus, UseTreeFocusOptions};

const TREE_SELECTOR: &str = "[role=tree]";
const TAB_INDEX: &str = "tabindex";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &MutationObserver,
        target: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
    #[wasm_bindgen(method, structural, js_name = takeRecords)]
    fn take_records(this: &MutationObserver) -> Array;

    type LayoutElement;
    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &LayoutElement) -> RectList;
    type RectList;
    #[wasm_bindgen(method, structural, getter)]
    fn length(this: &RectList) -> u32;
}

struct Observation {
    native: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observation {
    fn new(root: &DomElement, sync: impl Fn() + 'static) -> Option<Self> {
        let view = root.owner_document()?.default_view()?;
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let options = Object::new();
        for key in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &key.into(), &JsValue::TRUE).ok()?;
        }
        let callback = Closure::own_aborting(sync);
        let native: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
                .ok()?
                .unchecked_into();
        native.observe(root, &options).ok()?;
        Some(Self {
            native,
            _callback: callback,
        })
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

struct Configuration {
    selector: Option<String>,
    has_roving_tab_index: bool,
    has_typeahead: bool,
}

struct Controller {
    root: DomElement,
    options: Rc<RefCell<UseTreeFocusOptions>>,
    config: RefCell<Configuration>,
    is_connected: Cell<bool>,
    is_syncing: Cell<bool>,
    observer: RefCell<Option<Observation>>,
    tab_stop: RefCell<Option<HtmlElement>>,
    original_tabs: RefCell<Vec<(HtmlElement, Option<String>)>>,
    typeahead: RefCell<TreeTypeahead>,
}

impl Controller {
    fn new(root: &DomElement, options: Rc<RefCell<UseTreeFocusOptions>>) -> Self {
        Self {
            root: root.clone(),
            options,
            config: RefCell::new(Configuration {
                selector: None,
                has_roving_tab_index: false,
                has_typeahead: true,
            }),
            is_connected: Cell::new(true),
            is_syncing: Cell::new(false),
            observer: RefCell::default(),
            tab_stop: RefCell::default(),
            original_tabs: RefCell::default(),
            typeahead: RefCell::default(),
        }
    }

    fn configure(self: &Rc<Self>) {
        let has_roving_tab_index = {
            let options = self.options.borrow();
            let mut config = self.config.borrow_mut();
            if config.selector.as_deref() != Some(options.item_selector.as_str())
                || config.has_typeahead != options.typeahead
            {
                self.typeahead.take();
            }
            config.selector = self
                .root
                .matches(&options.item_selector)
                .is_ok()
                .then(|| options.item_selector.clone());
            config.has_typeahead = options.typeahead;
            config.has_roving_tab_index = options.has_roving_tab_index;
            config.has_roving_tab_index
        };
        if !has_roving_tab_index {
            self.release_roving();
            return;
        }
        if self.observer.borrow().is_none() {
            let owner = Rc::downgrade(self);
            self.observer.replace(Observation::new(&self.root, move || {
                if let Some(controller) = owner.upgrade() {
                    controller.sync(None);
                }
            }));
        }
        self.sync(None);
    }

    fn release_roving(&self) {
        self.observer.take();
        self.tab_stop.take();
        for (item, original) in self.original_tabs.take() {
            set_tab_index(&item, original.as_deref());
        }
    }

    fn owns(&self, item: &DomElement) -> bool {
        item.closest(TREE_SELECTOR).ok().flatten().as_ref() == Some(&self.root)
    }

    fn items(&self) -> Vec<HtmlElement> {
        let collect = || {
            if !self.is_connected.get() {
                return None;
            }
            let config = self.config.borrow();
            let selector = config.selector.as_deref()?;
            let view = self.root.owner_document()?.default_view()?;
            let constructor = Reflect::get(view.as_ref(), &"HTMLElement".into()).ok()?;
            let prototype: Object = Reflect::get(&constructor, &"prototype".into())
                .ok()?
                .dyn_into()
                .ok()?;
            let nodes = self.root.query_selector_all(selector).ok()?;
            Some(
                (0..nodes.length())
                    .filter_map(|index| nodes.item(index))
                    .filter(|node| {
                        prototype.is_prototype_of(node.as_ref()) && self.owns(node.unchecked_ref())
                    })
                    .map(JsCast::unchecked_into)
                    .collect(),
            )
        };
        collect().unwrap_or_default()
    }

    fn visible(&self, items: impl IntoIterator<Item = HtmlElement>) -> Vec<HtmlElement> {
        let Some(view) = self
            .root
            .owner_document()
            .and_then(|doc| doc.default_view())
        else {
            return Vec::new();
        };
        items
            .into_iter()
            .filter(|item| {
                item.closest("[hidden],[inert]").ok().flatten().is_none()
                    && item
                        .unchecked_ref::<LayoutElement>()
                        .client_rects()
                        .length()
                        > 0
                    && view
                        .get_computed_style(item)
                        .ok()
                        .flatten()
                        .and_then(|style| style.get_property_value("visibility").ok())
                        .as_deref()
                        == Some("visible")
            })
            .collect()
    }

    fn is_disabled(&self, item: &HtmlElement) -> bool {
        let callback = self.options.borrow().is_item_disabled;
        callback.map_or_else(
            || {
                item.has_attribute("data-tree-disabled")
                    || item.get_attribute("aria-disabled").as_deref() == Some("true")
            },
            |callback| {
                callback.call(TreeFocusItem {
                    element: item.clone(),
                })
            },
        )
    }

    fn level(&self, item: &HtmlElement) -> f64 {
        let callback = self.options.borrow().get_level;
        let level = callback.map_or_else(
            || {
                item.get_attribute("aria-level")
                    .and_then(|value| value.parse::<Number>().ok())
                    .map_or(1.0, |value| value.value_of())
            },
            |callback| {
                f64::from(callback.call(TreeFocusItem {
                    element: item.clone(),
                }))
            },
        );
        if level > 0.0 && level.fract() == 0.0 {
            level
        } else {
            1.0
        }
    }

    fn current(&self, items: &[HtmlElement]) -> Option<usize> {
        let active = self.root.owner_document()?.active_element()?;
        if !self.owns(&active) {
            return None;
        }
        let config = self.config.borrow();
        let item = active.closest(config.selector.as_deref()?).ok()??;
        items.iter().position(|candidate| **candidate == item)
    }

    fn sync(&self, preferred: Option<&HtmlElement>) {
        if !self.is_connected.get()
            || !self.config.borrow().has_roving_tab_index
            || self.is_syncing.replace(true)
        {
            return;
        }
        let items = self.items();
        let mut originals = self.original_tabs.take();
        originals.retain(|(item, old)| {
            if items.contains(item) {
                return true;
            }
            set_tab_index(item, old.as_deref());
            false
        });
        let enabled = self
            .visible(items.iter().cloned())
            .into_iter()
            .filter(|item| !self.is_disabled(item))
            .collect::<Vec<_>>();
        let previous = self.tab_stop.take();
        let tab_stop = preferred
            .into_iter()
            .chain(previous.as_ref())
            .find(|item| enabled.contains(item))
            .or_else(|| {
                enabled
                    .iter()
                    .find(|item| item.get_attribute(TAB_INDEX).as_deref() == Some("0"))
            })
            .or_else(|| enabled.first());
        self.tab_stop.replace(tab_stop.cloned());
        for item in items {
            if !originals.iter().any(|(target, _)| *target == item) {
                let original = item.get_attribute(TAB_INDEX);
                originals.push((item.clone(), original));
            }
            set_tab_index(
                &item,
                Some(if tab_stop == Some(&item) { "0" } else { "-1" }),
            );
        }
        self.original_tabs.replace(originals);
        if let Some(observer) = self.observer.borrow().as_ref() {
            observer.native.take_records();
        }
        self.is_syncing.set(false);
    }

    fn handle_focus(&self) {
        if self.config.borrow().has_roving_tab_index {
            let items = self.visible(self.items());
            if let Some(index) = self.current(&items) {
                self.sync(items.get(index));
            }
        }
    }

    fn focus(&self, item: &HtmlElement) -> bool {
        if !self.is_connected.get() || self.is_disabled(item) {
            return false;
        }
        self.sync(None);
        let Some(document) = self.root.owner_document() else {
            return false;
        };
        let previous = document.active_element();
        if item.focus().is_err() || document.active_element().as_ref() != Some(item.as_ref()) {
            return false;
        }
        self.sync(Some(item));
        let callback = self.options.borrow().on_active_change;
        if previous.as_ref() != Some(item.as_ref())
            && let Some(callback) = callback
        {
            callback.call(item.get_attribute("data-tree-id"));
        }
        true
    }

    fn toggle(&self, id: Option<String>) {
        let callback = self.options.borrow().on_toggle_expand;
        if let (Some(id), Some(toggle)) = (id, callback) {
            toggle.call(id);
        }
    }

    fn handle_key_down(&self, event: &DomKeyEvent) -> bool {
        if event.default_prevented()
            || event.is_composing()
            || event.ctrl_key()
            || event.alt_key()
            || event.meta_key()
            || !event
                .target()
                .as_ref()
                .and_then(target_element)
                .is_some_and(|target| self.owns(target))
        {
            return false;
        }
        let items = self.visible(self.items());
        if items.is_empty() {
            return false;
        }
        let current = self.current(&items);
        let key = event.key();
        let Some(navigation) = Navigation::from_key(&key) else {
            if !self.config.borrow().has_typeahead {
                return false;
            }
            let Some(view) = self
                .root
                .owner_document()
                .and_then(|doc| doc.default_view())
            else {
                return false;
            };
            let query = self.typeahead.borrow_mut().query(&view, &key);
            let Some(query) = query else { return false };
            let Some(item) = TreeTypeahead::find(
                &items,
                &query,
                current,
                |item| self.is_disabled(item),
                |item| item.text_content().unwrap_or_default(),
            ) else {
                return false;
            };
            event.prevent_default();
            self.focus(item);
            return true;
        };
        match navigation {
            Navigation::Up | Navigation::Down | Navigation::First | Navigation::Last => {
                event.prevent_default();
                match navigation {
                    Navigation::Up => items[..current.unwrap_or(items.len())]
                        .iter()
                        .rev()
                        .any(|item| self.focus(item)),
                    Navigation::Down => items[current.map_or(0, |index| index + 1)..]
                        .iter()
                        .any(|item| self.focus(item)),
                    Navigation::First => items.iter().any(|item| self.focus(item)),
                    _ => items.iter().rev().any(|item| self.focus(item)),
                };
            }
            Navigation::Left | Navigation::Right | Navigation::Activate => {
                let Some(index) = current else { return false };
                let item = &items[index];
                if self.is_disabled(item) {
                    return false;
                }
                event.prevent_default();
                let expanded = item.get_attribute("aria-expanded");
                let id = item.get_attribute("data-tree-id");
                if navigation == Navigation::Activate {
                    let callback = self.options.borrow().on_activate;
                    let handled = callback.and_then(|callback| {
                        callback.call((
                            TreeFocusItem {
                                element: item.clone(),
                            },
                            id.clone(),
                        ))
                    });
                    if handled != Some(true) && expanded.is_some() {
                        self.toggle(id);
                    }
                } else {
                    let is_rtl = self
                        .root
                        .owner_document()
                        .and_then(|doc| doc.default_view())
                        .and_then(|view| view.get_computed_style(&self.root).ok().flatten())
                        .and_then(|style| style.get_property_value("direction").ok())
                        .as_deref()
                        == Some("rtl");
                    let goes_inward = (navigation == Navigation::Right) != is_rtl;
                    match (goes_inward, expanded.as_deref()) {
                        (true, Some("false")) | (false, Some("true")) => self.toggle(id),
                        (true, Some("true")) => {
                            let level = self.level(item);
                            for candidate in &items[index + 1..] {
                                let depth = self.level(candidate);
                                if depth <= level || (depth == level + 1.0 && self.focus(candidate))
                                {
                                    break;
                                }
                            }
                        }
                        (false, _) => {
                            let level = self.level(item);
                            if let Some(parent) = items[..index]
                                .iter()
                                .rev()
                                .find(|candidate| self.level(candidate) < level)
                            {
                                self.focus(parent);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        true
    }
}

fn target_element(target: &EventTarget) -> Option<&DomElement> {
    (target.unchecked_ref::<Node>().node_type() == Node::ELEMENT_NODE)
        .then(|| target.unchecked_ref())
}

fn set_tab_index(item: &HtmlElement, value: Option<&str>) {
    if item.get_attribute(TAB_INDEX).as_deref() == value {
        return;
    }
    if let Some(value) = value {
        let _ = item.set_attribute(TAB_INDEX, value);
    } else {
        let _ = item.remove_attribute(TAB_INDEX);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Navigation {
    Up,
    Down,
    Left,
    Right,
    First,
    Last,
    Activate,
}

impl Navigation {
    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "ArrowUp" => Self::Up,
            "ArrowDown" => Self::Down,
            "ArrowLeft" => Self::Left,
            "ArrowRight" => Self::Right,
            "Home" => Self::First,
            "End" => Self::Last,
            "Enter" | " " => Self::Activate,
            _ => return None,
        })
    }
}

fn clear(binding: &RefCell<Option<Rc<Controller>>>) {
    let old = binding.take();
    if let Some(old) = old {
        old.is_connected.set(false);
        old.release_roving();
    }
}

pub(super) fn use_controller(options: UseTreeFocusOptions) -> UseTreeFocus {
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Rc<Controller>>)));
    let live_options = use_hook(|| Rc::new(RefCell::new(UseTreeFocusOptions::default())));
    live_options.replace(options);
    let binding = mounted.clone();
    let tree_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        clear(&binding);
        let controller = Rc::new(Controller::new(root, live_options.clone()));
        controller.configure();
        binding.replace(Some(controller));
    });
    let configured = mounted.clone();
    // A custom disabled predicate can change without any DOM attribute changing.
    queue_effect(move || {
        let controller = configured.borrow().clone();
        if let Some(controller) = controller {
            controller.configure();
        }
    });
    let cleanup = mounted.clone();
    use_drop(move || clear(&cleanup));

    let keyboard = mounted.clone();
    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() {
            return;
        }
        let controller = keyboard.borrow().clone();
        if let (Some(controller), Some(native)) =
            (controller, event.data().downcast::<DomKeyEvent>())
            && controller.handle_key_down(native)
        {
            event.prevent_default();
        }
    });
    let focus = mounted.clone();
    let handle_focus = use_callback(move |_| {
        let controller = focus.borrow().clone();
        if let Some(controller) = controller {
            controller.handle_focus();
        }
    });
    let first = mounted.clone();
    let focus_first = use_callback(move |()| {
        let controller = first.borrow().clone();
        controller.is_some_and(|controller| {
            controller
                .visible(controller.items())
                .iter()
                .any(|item| controller.focus(item))
        })
    });
    let focus_last = use_callback(move |()| {
        let controller = mounted.borrow().clone();
        controller.is_some_and(|controller| {
            controller
                .visible(controller.items())
                .iter()
                .rev()
                .any(|item| controller.focus(item))
        })
    });
    UseTreeFocus {
        tree_ref,
        handle_key_down,
        handle_focus,
        focus_first,
        focus_last,
    }
}
