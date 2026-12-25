use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element, Node};

const HIDDEN: &str = "[inert],[aria-hidden=\"true\"],[hidden]";
const OPEN_MODAL: &str = "dialog[open]:modal";
const DISMISSING: &str =
    "dialog:is([data-astryx-dialog-owner],[data-astryx-sheet])[data-open=\"false\"]";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Document, js_name = Document)]
    type QueryDocument;

    #[wasm_bindgen(method, structural, catch, js_name = querySelectorAll)]
    fn all(this: &QueryDocument, selector: &str) -> Result<MatchedElements, JsValue>;

    #[wasm_bindgen(js_name = NodeList)]
    type MatchedElements;

    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &MatchedElements) -> u32;

    #[wasm_bindgen(method, structural)]
    fn item(this: &MatchedElements, index: u32) -> Option<Element>;

    type MutationObserver;

    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method)]
    fn disconnect(this: &MutationObserver);
}

pub(crate) fn unique_match(document: &Document, selector: &str) -> Option<Element> {
    let document: &QueryDocument = document.unchecked_ref();
    let nodes = document.all(selector).ok()?;
    if nodes.length() == 1 {
        nodes.item(0)
    } else {
        None
    }
}

fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

fn closest(element: &Element, selector: &str) -> Option<Element> {
    element.closest(selector).ok().flatten()
}

fn enclosing_modal(element: &Element) -> Option<Element> {
    element
        .is_connected()
        .then(|| closest(element, OPEN_MODAL))
        .flatten()
}

fn focused_modal(document: &Document) -> Option<Element> {
    document.active_element().as_ref().and_then(enclosing_modal)
}

fn is_dismissed(modal: &Element) -> bool {
    !modal.is_connected()
        || !matches(modal, OPEN_MODAL)
        || closest(modal, HIDDEN).is_some()
        || matches(modal, DISMISSING)
}

#[derive(PartialEq)]
pub(super) enum Destination {
    Channel(Element),
    Held,
}

/// Transient DOM writers never forward text when the original route changes.
pub(super) fn transient_destination(element: &Element) -> Option<Destination> {
    if !element.is_connected() {
        return None;
    }
    let document = element.owner_document()?;
    if document.query_selector(OPEN_MODAL).ok().flatten().is_none() {
        return document
            .body()
            .map(|body| Destination::Channel(body.into()));
    }
    let modal = enclosing_modal(element)?;
    if closest(&modal, HIDDEN).is_some() {
        return None;
    }
    let exposed = focused_modal(&document).or_else(|| unique_match(&document, OPEN_MODAL));
    (exposed.as_ref() == Some(&modal)).then_some(Destination::Channel(modal))
}

pub(super) struct Delivery {
    pub(super) origin: Option<Element>,
}

impl Delivery {
    pub(super) fn resolve(&mut self, element: &Element) -> Option<Destination> {
        if self.origin.is_none() {
            self.origin = enclosing_modal(element);
        }
        let document = element.owner_document()?;
        let Some(origin) = &self.origin else {
            return if element.is_connected() {
                document
                    .body()
                    .map(|body| Destination::Channel(body.into()))
            } else {
                None
            };
        };
        let exposed = focused_modal(&document).or_else(|| unique_match(&document, OPEN_MODAL));
        if !is_dismissed(origin) {
            return (element.is_connected() && exposed.as_ref() == Some(origin))
                .then(|| Destination::Channel(origin.clone()));
        }
        if let Some(exposed) = exposed.filter(|modal| !is_dismissed(modal)) {
            return Some(Destination::Channel(exposed));
        }
        if document.query_selector(OPEN_MODAL).ok().flatten().is_some() {
            Some(Destination::Held)
        } else {
            document
                .body()
                .map(|body| Destination::Channel(body.into()))
        }
    }

    pub(super) fn clear_channel(&mut self, element: &Element) -> Option<Element> {
        if let Some(origin) = &self.origin
            && matches(origin, OPEN_MODAL)
        {
            return Some(origin.clone());
        }
        match self.resolve(element) {
            Some(Destination::Channel(container)) => Some(container),
            _ => None,
        }
    }
}

pub(super) struct ExplicitAnchor {
    pub(super) element: Element,
    last_modal: Rc<RefCell<Option<Element>>>,
    _observer: Option<Observation>,
}

impl ExplicitAnchor {
    pub(super) fn new(element: Element) -> Self {
        let last_modal = Rc::new(RefCell::new(enclosing_modal(&element)));
        let observed_anchor = element.clone();
        let last = Rc::downgrade(&last_modal);
        let observer = closest(&element, "dialog").and_then(|first| {
            let observer = Observation::new(move || remember(&last, &observed_anchor))?;
            let options = observer_options(&["open"], false)?;
            let mut dialog = Some(first);
            while let Some(target) = dialog {
                observer.observe(&target, &options);
                dialog = target
                    .parent_element()
                    .and_then(|parent| closest(&parent, "dialog"));
            }
            Some(observer)
        });
        Self {
            element,
            last_modal,
            _observer: observer,
        }
    }

    pub(super) fn delivery(&self) -> Delivery {
        if let Some(modal) = enclosing_modal(&self.element) {
            self.last_modal.replace(Some(modal));
        }
        let origin = self.last_modal.borrow();
        Delivery {
            origin: origin
                .as_ref()
                .filter(|modal| modal.contains(Some(&self.element)) || !self.element.is_connected())
                .cloned(),
        }
    }
}

fn remember(last: &Weak<RefCell<Option<Element>>>, anchor: &Element) {
    if let (Some(last), Some(modal)) = (last.upgrade(), enclosing_modal(anchor)) {
        last.replace(Some(modal));
    }
}

pub(super) struct Observation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl Observation {
    pub(super) fn new(action: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::own_aborting(action);
        let observer = MutationObserver::new(callback.as_js_value().unchecked_ref()).ok()?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }

    pub(super) fn observe(&self, target: &Node, options: &Object) {
        let _ = self.observer.observe(target, options);
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

pub(super) fn observer_options(attributes: &[&str], is_subtree: bool) -> Option<Object> {
    let options = Object::new();
    let filter = attributes
        .iter()
        .map(|name| JsValue::from_str(name))
        .collect::<Array>();
    for (name, value) in [
        ("attributeFilter", filter.into()),
        ("attributes", JsValue::TRUE),
        ("subtree", JsValue::from_bool(is_subtree)),
        ("childList", JsValue::from_bool(is_subtree)),
    ] {
        Reflect::set(&options, &JsValue::from_str(name), &value).ok()?;
    }
    Some(options)
}
