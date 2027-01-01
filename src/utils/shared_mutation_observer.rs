//! Content-only subscriptions owned by Astryx `utils/sharedMutationObserver.ts`.
//! Source pin: 476a3153417dbf75c565f7df05b0784e94ddd59e.

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen, throw_val};
use web_sys::js_sys::{Array, Function, Map, Object, Reflect, Set, Symbol, try_iter};
use web_sys::{Document, Node};

const REGISTRY_KEY: &str = "astryx.dioxus.sharedContentObserver";

#[wasm_bindgen]
extern "C" {
    type ContentObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &ContentObserver, target: &Node, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &ContentObserver);

    type ContentMutation;

    #[wasm_bindgen(method, getter, structural)]
    fn target(this: &ContentMutation) -> Node;
}

/// Clone to retain the same callback identity across independent subscriptions.
#[derive(Clone)]
pub(crate) struct ContentCallback(Function);

impl ContentCallback {
    pub(crate) fn new(callback: impl Fn() + 'static) -> Self {
        // A delivery snapshot can retain a callback after another callback has
        // unsubscribed it. Let that native snapshot retain the Rust closure too.
        Self(
            Closure::<dyn Fn()>::own_aborting(callback)
                .into_js_value()
                .unchecked_into(),
        )
    }
}

struct ObserverState {
    object: Object,
    callbacks: Map,
    observer: ContentObserver,
}

impl ObserverState {
    fn parse(value: JsValue) -> Option<Self> {
        if !value.is_object() {
            return None;
        }
        let callbacks = Reflect::get(&value, &"callbacks".into()).ok()?;
        let observer = Reflect::get(&value, &"observer".into()).ok()?;
        // Do not use current-realm instanceof: an owner document can be shared
        // by independently loaded Rust/WASM instances in different frames.
        for (object, methods) in [
            (&callbacks, &["get", "set", "has", "delete"][..]),
            (&observer, &["observe", "disconnect"][..]),
        ] {
            if !object.is_object()
                || methods.iter().any(|name| {
                    !Reflect::get(object, &JsValue::from_str(name))
                        .is_ok_and(|method| method.is_function())
                })
            {
                return None;
            }
        }
        Some(Self {
            object: value.unchecked_into(),
            callbacks: callbacks.unchecked_into(),
            observer: observer.unchecked_into(),
        })
    }

    fn for_document(document: &Document) -> Option<Self> {
        let key = Symbol::for_(REGISTRY_KEY);
        let existing = Reflect::get(document.as_ref(), key.as_ref()).ok()?;
        if !existing.is_null_or_undefined() {
            return Self::parse(existing);
        }
        let view = document.default_view()?;
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into()).ok()?;
        if !constructor.is_function() {
            return None;
        }
        let callbacks = Map::new();
        let registrations = callbacks.clone();
        let delivery = Closure::<dyn Fn(Array)>::own_aborting(move |records| {
            // Return out of the delivery helper before forwarding native errors
            // so temporary record and callback handles are released first.
            if let Err(error) = deliver_content(&registrations, records) {
                throw_val(error);
            }
        })
        .into_js_value();
        let observer = Reflect::construct(
            constructor.unchecked_ref::<Function>(),
            &Array::of1(&delivery),
        )
        .ok()?;
        let object = Object::new();
        if !Reflect::set(&object, &"callbacks".into(), callbacks.as_ref()).ok()?
            || !Reflect::set(&object, &"observer".into(), &observer).ok()?
            || !Reflect::set(document.as_ref(), key.as_ref(), object.as_ref()).ok()?
        {
            return None;
        }
        Some(Self {
            object,
            callbacks,
            observer: observer.unchecked_into(),
        })
    }
}

fn deliver_content(callbacks: &Map, records: Array) -> Result<(), JsValue> {
    let pending = Set::new(&JsValue::UNDEFINED);
    for record in records.iter() {
        let mutation: ContentMutation = record.unchecked_into();
        let mut current = Some(mutation.target());
        while let Some(node) = current {
            let registered = callbacks.get(node.as_ref());
            if !registered.is_null_or_undefined()
                && let Some(values) = try_iter(&registered)?
            {
                for callback in values {
                    pending.add(&callback?);
                }
            }
            current = node.parent_node();
        }
    }
    if let Some(values) = try_iter(pending.as_ref())? {
        for callback in values {
            let callback = callback?;
            if callback.is_function() {
                callback
                    .unchecked_ref::<Function>()
                    .call0(&JsValue::UNDEFINED)?;
            }
        }
    }
    Ok(())
}

/// Independent content observation; dropping it disconnects the final subscriber.
#[must_use = "retain the subscription while observing content"]
pub(crate) struct ContentObservation {
    document: Document,
    target: Node,
    callback: ContentCallback,
    registered: Set,
    state: Option<ObserverState>,
}

impl ContentObservation {
    pub(crate) fn unsubscribe(&mut self) {
        let Some(state) = self.state.take() else {
            return;
        };
        self.registered.delete(self.callback.0.as_ref());
        let registered: &JsValue = self.registered.as_ref();
        if self.registered.size() == 0 && state.callbacks.get(self.target.as_ref()).eq(registered) {
            state.callbacks.delete(self.target.as_ref());
        }
        if state.callbacks.size() == 0 {
            state.observer.disconnect();
            let key = Symbol::for_(REGISTRY_KEY);
            if Reflect::get(self.document.as_ref(), key.as_ref())
                .ok()
                .as_ref()
                == Some(state.object.as_ref())
            {
                let _ =
                    Reflect::delete_property(self.document.unchecked_ref::<Object>(), key.as_ref());
            }
        }
    }
}

impl Drop for ContentObservation {
    fn drop(&mut self) {
        self.unsubscribe();
    }
}

/// Shares one native content observer per owner document, without observing attributes.
pub(crate) fn observe_content(
    target: &Node,
    callback: ContentCallback,
) -> Option<ContentObservation> {
    let document = target.owner_document().or_else(|| {
        (target.node_type() == Node::DOCUMENT_NODE)
            .then(|| target.unchecked_ref::<Document>().clone())
    })?;
    let state = ObserverState::for_document(&document)?;
    let registered = if state.callbacks.has(target.as_ref()) {
        state.callbacks.get(target.as_ref()).unchecked_into::<Set>()
    } else {
        let registered = Set::new(&JsValue::UNDEFINED);
        let options = Object::new();
        for name in ["childList", "subtree", "characterData"] {
            Reflect::set(&options, &JsValue::from_str(name), &JsValue::TRUE).ok()?;
        }
        state.observer.observe(target, &options).ok()?;
        state.callbacks.set(target.as_ref(), registered.as_ref());
        registered
    };
    registered.add(callback.0.as_ref());
    Some(ContentObservation {
        document,
        target: target.clone(),
        callback,
        registered,
        state: Some(state),
    })
}
