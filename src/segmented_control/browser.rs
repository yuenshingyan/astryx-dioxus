use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element as DomElement, HtmlElement, KeyboardEvent as DomKeyEvent, Window};

use super::use_segmented_selection_motion::SelectionMotion;
use crate::hooks::use_list_focus::menu_destination;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

pub(super) const ITEM: &str = ".astryx-segmented-control__item";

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
}

pub(super) fn use_segmented_mount() -> EventHandler<MountedEvent> {
    let slot = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = slot.clone();
    use_drop(move || drop(cleanup.take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(slot.take());
        if let Some(root) = event.data().downcast::<DomElement>() {
            slot.replace(Some((
                Navigation::attach(root),
                SelectionMotion::attach(root),
            )));
        }
    })
}

pub(super) fn owns(root: &DomElement, item: &HtmlElement) -> bool {
    item.closest("[role=radiogroup]").ok().flatten().as_ref() == Some(root)
        && matches!(item.closest("[hidden],[inert]"), Ok(None))
}

pub(super) fn items(root: &DomElement) -> Vec<HtmlElement> {
    let Ok(nodes) = root.query_selector_all(ITEM) else {
        return Vec::new();
    };
    (0..nodes.length())
        .filter_map(|index| nodes.item(index)?.dyn_into().ok())
        .filter(|item| owns(root, item))
        .collect()
}

pub(super) fn is_enabled(item: &HtmlElement) -> bool {
    !item
        .matches("[aria-disabled=true],:disabled")
        .unwrap_or(true)
}

pub(super) fn is_selected(item: &HtmlElement) -> bool {
    item.get_attribute("aria-checked").as_deref() == Some("true")
}

pub(super) struct Observation {
    observer: MutationObserver,
    _delivery: Closure<dyn Fn()>,
}

impl Observation {
    pub(super) fn new(
        root: &DomElement,
        view: &Window,
        attributes: &[&str],
        delivery: impl Fn() + 'static,
    ) -> Option<Self> {
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let delivery = Closure::own_aborting(delivery);
        let observer = Reflect::construct(&constructor, &Array::of1(delivery.as_js_value()))
            .ok()?
            .unchecked_into();
        let observation = Self {
            observer,
            _delivery: delivery,
        };
        let options = Object::new();
        for name in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &name.into(), &JsValue::TRUE).ok()?;
        }
        let filter: Array = attributes
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect();
        Reflect::set(&options, &"attributeFilter".into(), filter.as_ref()).ok()?;
        observation.observer.observe(root, &options).ok()?;
        Some(observation)
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

struct Navigation {
    _keys: InputSubscription,
    _mutation: Observation,
}

impl Navigation {
    fn attach(root: &DomElement) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let boundary = root.clone();
        let mutation = Observation::new(
            root,
            &view,
            &[
                "aria-checked",
                "aria-disabled",
                "data-own-disabled",
                "hidden",
                "inert",
                "tabindex",
            ],
            move || sync_tab_stop(&boundary),
        )?;
        let boundary = root.clone();
        let keys = listen_input(
            &document,
            "keydown",
            move |event| {
                if let Some(event) = event.dyn_ref::<DomKeyEvent>() {
                    navigate(&boundary, &view, event);
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        sync_tab_stop(root);
        Some(Self {
            _keys: keys,
            _mutation: mutation,
        })
    }
}

fn sync_tab_stop(root: &DomElement) {
    let options = items(root);
    // A selected disabled item (or the first own-enabled item while the whole
    // group is disabled) remains reachable so its explanation can be read.
    let stop = options
        .iter()
        .find(|item| is_selected(item))
        .or_else(|| {
            options.iter().find(|item| {
                !item
                    .matches("[data-own-disabled],:disabled")
                    .unwrap_or(true)
            })
        })
        .or_else(|| options.first());
    for item in &options {
        let index = if Some(item) == stop { 0 } else { -1 };
        if item.tab_index() != index {
            item.set_tab_index(index);
        }
    }
}

fn navigate(root: &DomElement, view: &Window, event: &DomKeyEvent) {
    if event.default_prevented()
        || event.is_composing()
        || event.alt_key()
        || event.ctrl_key()
        || event.meta_key()
        || event.shift_key()
    {
        return;
    }
    let key = event.key();
    if !matches!(key.as_str(), "Home" | "End" | "ArrowLeft" | "ArrowRight") {
        return;
    }
    let Some(target) = event
        .target()
        .and_then(|target| target.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let options = items(root);
    if !options.contains(&target) {
        return;
    }
    let available: Vec<_> = options.into_iter().filter(is_enabled).collect();
    let current = available.iter().position(|item| *item == target);
    let is_rtl = view
        .get_computed_style(root)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value("direction").ok())
        .as_deref()
        == Some("rtl");
    // Reuse ListFocus's wrapped traversal without enabling its menu typeahead
    // or letting it change the controlled group's tab stop on focus alone.
    let traversal_key = match key.as_str() {
        "ArrowLeft" if is_rtl => "ArrowDown",
        "ArrowRight" if is_rtl => "ArrowUp",
        "ArrowRight" => "ArrowDown",
        "ArrowLeft" => "ArrowUp",
        other => other,
    };
    if let Some(next) =
        menu_destination(root, &available, current, traversal_key, |_| String::new())
    {
        event.prevent_default();
        let _ = next.focus();
        next.click();
    }
}
