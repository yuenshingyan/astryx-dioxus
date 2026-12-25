//! Presentation-only adaptation of Meta Astryx `Layer/inputHold.ts`,
//! pin 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

mod document;
mod policy;
mod shield;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsError, JsValue};
use web_sys::js_sys::{Array, Function, Object, Promise, Reflect, WeakMap};
use web_sys::{Document, Element, Node};

use crate::utils::input_stream::get_last_pointer_type;
use crate::utils::node_type::is_document;
use crate::utils::shared_realm::{realm_value, shared_key};

use self::document::DocumentHold;

/// A viewport hold owns new touch/pen presses anywhere in its document; a
/// surface hold owns only presses inside its layer, along the flat tree.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputHoldScope {
    Viewport,
    Surface,
}

/// One stack entry in a layer's entrance hold. Drop on close or owner/target
/// replacement even when its original completion is still pending.
#[must_use = "dropping the guard releases the input hold"]
pub(crate) struct InputHold(Rc<Release>);

#[derive(Default)]
struct Release {
    entry: RefCell<Option<Function>>,
}

impl Release {
    fn run(&self) {
        let release = self.entry.borrow_mut().take();
        if let Some(release) = release {
            let _ = release.call0(&JsValue::UNDEFINED);
        }
    }
}

impl Drop for InputHold {
    fn drop(&mut self) {
        self.0.run();
    }
}

#[wasm_bindgen]
extern "C" {
    type Completion;

    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(this: &Completion, fulfilled: &JsValue, rejected: &JsValue)
    -> Result<(), JsValue>;
}

/// Observe settlement in either direction. The handler must not keep a
/// mounted owner alive after it has dropped its guard.
pub(super) fn on_completion(
    completion: &Promise,
    settle: impl FnOnce() + 'static,
) -> Result<(), JsValue> {
    let finish: Closure<dyn FnMut()> = Closure::once_aborting(settle);
    let finish = finish.into_js_value();
    completion
        .unchecked_ref::<Completion>()
        .on_settle(&finish, &finish)
}

/// Hold input until a promise fulfills or rejects, or the guard is dropped.
/// Pass the native `finished` promise when the caller owns an animation.
pub(crate) fn hold_input(
    layer: &Element,
    scope: InputHoldScope,
    until: &Promise,
) -> Result<InputHold, JsValue> {
    let doc = layer
        .owner_document()
        .ok_or_else(|| JsError::new("An entrance input hold requires a layer owner document"))?;
    let release = Rc::new(Release::default());
    let hold = InputHold(release.clone());
    let current = Rc::downgrade(&release);
    on_completion(until, move || {
        if let Some(current) = current.upgrade() {
            current.run();
        }
    })?;
    let entry = document_entry(&doc).unwrap_or_else(|| {
        let entry = DocumentHold::register(&doc);
        REGISTRY.with(|registry| registry.documents.set(&doc, &entry));
        entry
    });
    // The endpoint is callable by another compatible WASM copy in this realm.
    let begin: Function = entry.get(0).unchecked_into();
    let release_entry = begin.call2(
        &JsValue::UNDEFINED,
        layer.as_ref(),
        &(scope == InputHoldScope::Viewport).into(),
    )?;
    *release.entry.borrow_mut() = Some(release_entry.unchecked_into());
    Ok(hold)
}

/// Whether `node` is a live shield; hit testing may skip it to see underneath.
pub(crate) fn is_input_shield(node: &Node) -> bool {
    REGISTRY.with(|registry| {
        registry
            .shields
            .get_checked(node)
            .is_some_and(|doc| node.is_connected() && node.owner_document().as_ref() == Some(&doc))
    })
}

/// Whether the node has a held layer in its slot/shadow-host ancestry.
pub(crate) fn is_in_held_layer(target: &Node) -> bool {
    let Some(entry) = target_document(target).as_ref().and_then(document_entry) else {
        return false;
    };
    let contains: Function = entry.get(1).unchecked_into();
    contains
        .call1(&JsValue::UNDEFINED, target.as_ref())
        .is_ok_and(|value| value.as_bool() == Some(true))
}

/// The gesture host's fast held-layer query. This is not the viewport press
/// policy: outside the held layer it is false even for a viewport hold.
pub(crate) fn holds_touch(target: &Node) -> bool {
    is_input_shield(target)
        || (is_in_held_layer(target)
            && target_document(target).is_some_and(|doc| !is_mouse_last(&doc)))
}

fn target_document(target: &Node) -> Option<Document> {
    if is_document(target.as_ref()) {
        Some(target.clone().unchecked_into())
    } else {
        target.owner_document()
    }
}

fn is_mouse_last(doc: &Document) -> bool {
    doc.default_view()
        .and_then(|view| get_last_pointer_type(&view))
        .as_deref()
        == Some("mouse")
}

fn document_entry(doc: &Document) -> Option<Array> {
    REGISTRY.with(|registry| registry.documents.get_checked(doc))
}

struct Registry {
    record: Object,
    documents: WeakMap<Document, Array>,
    shields: WeakMap<Node, Document>,
}

impl Registry {
    fn new() -> Self {
        let record = Object::new();
        let documents = WeakMap::new_typed();
        let shields = WeakMap::new_typed();
        let _ = Reflect::set(record.as_ref(), &"documents".into(), documents.as_ref());
        let _ = Reflect::set(record.as_ref(), &"shields".into(), shields.as_ref());
        Self {
            record,
            documents,
            shields,
        }
    }

    fn parse(value: JsValue) -> Option<Self> {
        Some(Self {
            documents: Reflect::get(&value, &"documents".into())
                .ok()?
                .dyn_into()
                .ok()?,
            shields: Reflect::get(&value, &"shields".into())
                .ok()?
                .dyn_into()
                .ok()?,
            record: value.dyn_into().ok()?,
        })
    }
}

impl AsRef<JsValue> for Registry {
    fn as_ref(&self) -> &JsValue {
        self.record.as_ref()
    }
}

thread_local! {
    static REGISTRY: Registry = realm_value(
        &shared_key("layer/input-hold-entrance", 2), Registry::new, Registry::parse,
    );
}
