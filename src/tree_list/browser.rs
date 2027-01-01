use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Document, Element as DomElement, Event, EventTarget, FocusEvent as DomFocusEvent, FocusOptions,
    HtmlElement, KeyboardEvent as DomKeyEvent, Node, Window,
};

use super::touch_motion::TouchMotion;
use crate::hooks::use_tree_focus::TreeTypeahead;

const ITEM: &str = "[role=treeitem]";
const ROW: &str = ".astryx-tree-list__row";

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

    type LayoutElement;
    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn client_rects(this: &LayoutElement) -> RectList;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &LayoutElement) -> Rect;
    type RectList;
    #[wasm_bindgen(method, structural, getter)]
    fn length(this: &RectList) -> u32;
    type Rect;
    #[wasm_bindgen(method, structural, getter)]
    fn top(this: &Rect) -> f64;
}

pub(super) fn has_rects(element: &DomElement) -> bool {
    element
        .unchecked_ref::<LayoutElement>()
        .client_rects()
        .length()
        != 0
}

pub(super) fn top(element: &DomElement) -> f64 {
    element.unchecked_ref::<LayoutElement>().bounds().top()
}

pub(super) fn elements(root: &DomElement, selector: &str) -> impl Iterator<Item = DomElement> {
    let nodes = root.query_selector_all(selector).ok();
    (0..nodes.as_ref().map_or(0, |nodes| nodes.length()))
        .filter_map(move |index| nodes.as_ref()?.item(index).map(JsCast::unchecked_into))
}

pub(super) fn owns(root: &DomElement, item: &DomElement) -> bool {
    item.closest("[role=tree]").ok().flatten().as_ref() == Some(root)
}

pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    pub(super) fn new(
        target: &EventTarget,
        name: &'static str,
        handler: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback = Closure::own_aborting(handler);
        target
            .add_event_listener_with_callback(name, callback.as_js_value().unchecked_ref())
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
        );
    }
}

struct Observation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observation {
    fn new(root: &DomElement, view: &Window, callback: impl Fn() + 'static) -> Option<Self> {
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
                .ok()?
                .unchecked_into();
        let options = Object::new();
        for name in ["childList", "subtree", "attributes"] {
            Reflect::set(&options, &name.into(), &JsValue::TRUE).ok()?;
        }
        let filter: Array = ["hidden", "tabindex", "aria-disabled"]
            .into_iter()
            .map(JsValue::from_str)
            .collect();
        Reflect::set(&options, &"attributeFilter".into(), filter.as_ref()).ok()?;
        observer.observe(root, &options).ok()?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

struct Branch {
    group: DomElement,
    row: DomElement,
}

struct Focused {
    item: DomElement,
    branches: Vec<Branch>,
}

impl Focused {
    fn new(item: DomElement) -> Rc<Self> {
        // Preserve DOM identities while the browser drops focus from a hidden group.
        let mut branches = Vec::new();
        let mut group = item.parent_element();
        while let Some(current) =
            group.filter(|group| group.matches("[role=group]").unwrap_or(false))
        {
            let Some(row) = current.parent_element() else {
                break;
            };
            group = row.parent_element();
            branches.push(Branch {
                group: current,
                row,
            });
        }
        branches.reverse();
        Rc::new(Self { item, branches })
    }
}

struct Controller {
    root: DomElement,
    document: Document,
    view: Window,
    current: RefCell<Option<DomElement>>,
    focused: RefCell<Option<Rc<Focused>>>,
    typeahead: RefCell<TreeTypeahead>,
}

fn visible_items(root: &DomElement) -> Vec<DomElement> {
    elements(root, ITEM)
        .filter(|item| {
            owns(root, item)
                && item.closest("[hidden],[inert]").ok().flatten().is_none()
                && has_rects(item)
        })
        .collect()
}

fn is_disabled(item: &DomElement) -> bool {
    item.get_attribute("aria-disabled").as_deref() == Some("true")
}

fn focus_without_scroll(item: &DomElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = item
        .unchecked_ref::<HtmlElement>()
        .focus_with_options(&options);
}

fn event_element(event: &Event) -> Option<DomElement> {
    let target = event.target()?;
    (target.unchecked_ref::<Node>().node_type() == Node::ELEMENT_NODE)
        .then(|| target.unchecked_into())
}

impl Controller {
    fn new(root: &DomElement, document: Document, view: Window) -> Self {
        let items = visible_items(root);
        let active = document.active_element();
        // Selection seeds Tab entry only once; it does not drive subsequent focus.
        let current = active
            .as_ref()
            .filter(|item| items.contains(item) && !is_disabled(item))
            .or_else(|| {
                items.iter().find(|item| {
                    !is_disabled(item)
                        && item.get_attribute("aria-selected").as_deref() == Some("true")
                })
            })
            .or_else(|| items.iter().find(|item| !is_disabled(item)))
            .or_else(|| items.first())
            .cloned();
        let focused = active.filter(|item| items.contains(item)).map(Focused::new);
        Self {
            root: root.clone(),
            document,
            view,
            current: RefCell::new(current),
            focused: RefCell::new(focused),
            typeahead: RefCell::default(),
        }
    }

    fn sync(&self) {
        let items = visible_items(&self.root);
        let active = self.document.active_element();
        let focused = self.focused.borrow().clone();
        if let Some(focused) = focused {
            let is_active = active.as_ref() == Some(&focused.item);
            let is_body = self
                .document
                .body()
                .is_some_and(|body| active.as_ref() == Some(body.as_ref()));
            let collapsed_branch = (is_active || is_body)
                .then(|| {
                    focused.branches.iter().find(|branch| {
                        items.contains(&branch.row)
                            && (branch.group.has_attribute("hidden")
                                || branch.group.parent_element().as_ref() != Some(&branch.row))
                    })
                })
                .flatten();
            if let Some(branch) = collapsed_branch {
                self.focused.take();
                if !is_disabled(&branch.row) {
                    self.current.replace(Some(branch.row.clone()));
                }
                focus_without_scroll(&branch.row);
            } else if !is_active {
                self.focused.take();
            }
        }
        let first_enabled = items.iter().find(|item| !is_disabled(item));
        let mut current = self.current.borrow_mut();
        if current.as_ref().is_none_or(|item| {
            !items.contains(item) || (first_enabled.is_some() && is_disabled(item))
        }) {
            *current = first_enabled.or_else(|| items.first()).cloned();
        }
        for item in elements(&self.root, ITEM).filter(|item| owns(&self.root, item)) {
            let index = if current.as_ref() == Some(&item) {
                0
            } else {
                -1
            };
            let item = item.unchecked_ref::<HtmlElement>();
            if item.tab_index() != index {
                item.set_tab_index(index);
            }
        }
    }

    fn focus_in(&self, event: &Event) {
        let Some(item) = event_element(event)
            .filter(|item| item.matches(ITEM).unwrap_or(false) && owns(&self.root, item))
        else {
            return;
        };
        self.focused.replace(Some(Focused::new(item.clone())));
        if !is_disabled(&item) {
            self.current.replace(Some(item));
        }
        self.sync();
    }

    fn focus_out(self: &Rc<Self>, event: &Event) {
        let previous = self.focused.borrow().clone();
        let Some(previous) =
            previous.filter(|previous| event_element(event).as_ref() == Some(&previous.item))
        else {
            return;
        };
        if event
            .unchecked_ref::<DomFocusEvent>()
            .related_target()
            .is_some()
        {
            self.focused.take();
            return;
        }
        // A commit can blur to the body before it finishes hiding the old branch.
        let owner = Rc::downgrade(self);
        let pending_focus = Rc::downgrade(&previous);
        let callback = Closure::once_into_js(move || {
            let (Some(owner), Some(previous)) = (owner.upgrade(), pending_focus.upgrade()) else {
                return;
            };
            let is_same = owner
                .focused
                .borrow()
                .as_ref()
                .is_some_and(|current| Rc::ptr_eq(current, &previous));
            if is_same && owner.root.is_connected() {
                owner.sync();
            }
        });
        self.view.queue_microtask(callback.unchecked_ref());
    }

    fn click(&self, event: &Event) {
        if let Some(item) = event_element(event)
            .and_then(|target| target.closest(ROW).ok().flatten())
            .and_then(|row| row.parent_element())
            .filter(|item| owns(&self.root, item))
        {
            focus_without_scroll(&item);
        }
    }

    fn key_down(&self, event: &DomKeyEvent) {
        if event.default_prevented()
            || event.is_composing()
            || event.ctrl_key()
            || event.alt_key()
            || event.meta_key()
        {
            return;
        }
        let Some(item) = event_element(event)
            .filter(|item| item.matches(ITEM).unwrap_or(false) && owns(&self.root, item))
        else {
            return;
        };
        let items = visible_items(&self.root);
        let current = items.iter().position(|candidate| *candidate == item);
        let is_rtl = self
            .view
            .get_computed_style(&self.root)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("direction").ok())
            .as_deref()
            == Some("rtl");
        let inward = if is_rtl { "ArrowLeft" } else { "ArrowRight" };
        let outward = if is_rtl { "ArrowRight" } else { "ArrowLeft" };
        let activate = || {
            if let Ok(Some(row)) = item.query_selector(":scope > .astryx-tree-list__row") {
                row.unchecked_ref::<HtmlElement>().click();
            }
        };
        let key = event.key();
        let next = match key.as_str() {
            "ArrowDown" => items.get(current.map_or(0, |index| index + 1)).cloned(),
            "ArrowUp" => current
                .and_then(|index| index.checked_sub(1))
                .and_then(|index| items.get(index))
                .cloned(),
            "Home" => items.first().cloned(),
            "End" => items.last().cloned(),
            "Enter" | " " => {
                activate();
                None
            }
            key if key == inward => match item.get_attribute("aria-expanded").as_deref() {
                Some("false") => {
                    activate();
                    None
                }
                Some("true") => item
                    .query_selector(":scope > [role=group] > [role=treeitem]")
                    .ok()
                    .flatten(),
                _ => None,
            },
            key if key == outward => {
                if item.get_attribute("aria-expanded").as_deref() == Some("true") {
                    activate();
                    None
                } else {
                    item.parent_element()
                        .and_then(|parent| parent.closest(ITEM).ok().flatten())
                }
            }
            _ => {
                let Some(query) = self.typeahead.borrow_mut().query(&self.view, &key) else {
                    return;
                };
                let Some(next) =
                    TreeTypeahead::find(&items, &query, current, is_disabled, |item| {
                        item.get_attribute("aria-label").unwrap_or_default()
                    })
                else {
                    return;
                };
                Some(next.clone())
            }
        };
        event.prevent_default();
        if let Some(next) = next.filter(|next| owns(&self.root, next)) {
            let _ = next.unchecked_ref::<HtmlElement>().focus();
        }
    }
}

struct Binding {
    _observer: Option<Observation>,
    _listeners: Vec<Listener>,
    _motion: Rc<TouchMotion>,
    _controller: Rc<Controller>,
}

impl Binding {
    fn new(root: &DomElement) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let controller = Rc::new(Controller::new(root, document.clone(), view.clone()));
        let motion = TouchMotion::new(root, &view);
        let weak_controller = Rc::downgrade(&controller);
        let weak_motion = Rc::downgrade(&motion);
        let observer = Observation::new(root, &view, move || {
            if let Some(motion) = weak_motion.upgrade() {
                motion.update();
            }
            if let Some(controller) = weak_controller.upgrade() {
                controller.sync();
            }
        });
        let mut listeners = Vec::new();
        let owner = Rc::downgrade(&controller);
        listeners.extend(Listener::new(root, "focusin", move |event| {
            if let Some(owner) = owner.upgrade() {
                owner.focus_in(&event);
            }
        }));
        let owner = Rc::downgrade(&controller);
        listeners.extend(Listener::new(root, "focusout", move |event| {
            if let Some(owner) = owner.upgrade() {
                owner.focus_out(&event);
            }
        }));
        let owner = Rc::downgrade(&controller);
        listeners.extend(Listener::new(root, "click", move |event| {
            if let Some(owner) = owner.upgrade() {
                owner.click(&event);
            }
        }));
        let owner = Rc::downgrade(&controller);
        listeners.extend(Listener::new(&document, "keydown", move |event| {
            if let Some(owner) = owner.upgrade() {
                owner.key_down(event.unchecked_ref());
            }
        }));
        controller.sync();
        Some(Self {
            _observer: observer,
            _listeners: listeners,
            _motion: motion,
            _controller: controller,
        })
    }
}

pub(super) fn use_tree_list_mount() -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Binding>)));
    let cleanup = binding.clone();
    use_drop(move || {
        cleanup.take();
    });
    use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        binding.take();
        binding.replace(Binding::new(root));
    })
}
