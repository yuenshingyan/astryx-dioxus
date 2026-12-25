use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Map, Object, Reflect, Symbol, try_iter};
use web_sys::{Document, Element, Event, EventTarget, KeyboardEvent, MediaQueryList, Window};

use crate::utils::touch_queries::TOUCH_QUERY;

use super::platform::{closest, has_attribute};
use super::{BUTTON, GroupRecord, event_element, owner};

const RUNTIME_KEY: &str = "astryx.dioxus.button-group.runtime";

enum GroupCallback {
    Repair,
    Navigate,
}

#[wasm_bindgen]
extern "C" {
    type AbortController;

    #[wasm_bindgen(method, structural)]
    fn abort(this: &AbortController);

    #[wasm_bindgen(method, getter, structural)]
    fn signal(this: &AbortController) -> JsValue;

    #[wasm_bindgen(extends = EventTarget, js_name = EventTarget)]
    type ListeningTarget;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn listen(
        this: &ListeningTarget,
        name: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

pub(super) struct GroupRuntime {
    doc: Document,
    state: Object,
    groups: Map,
    abort: AbortController,
    pub(super) coarse: Option<MediaQueryList>,
}

impl GroupRuntime {
    pub(super) fn for_document(doc: Document, view: &Window) -> Option<Self> {
        let key = Symbol::for_(RUNTIME_KEY);
        let existing = Reflect::get(doc.as_ref(), key.as_ref()).ok()?;
        if !existing.is_null_or_undefined() {
            let groups = Reflect::get(&existing, &"groups".into()).ok()?;
            let abort = Reflect::get(&existing, &"abort".into()).ok()?;
            let coarse = Reflect::get(&existing, &"coarse".into()).ok()?;
            // DOM objects can have been installed by a different WASM module
            // or frame. Check capabilities, not current-window prototypes.
            return (method_exists(&groups, "get") && method_exists(&abort, "abort")).then(|| {
                Self {
                    doc,
                    state: existing.unchecked_into(),
                    groups: groups.unchecked_into(),
                    abort: abort.unchecked_into(),
                    coarse: (!coarse.is_null_or_undefined()).then(|| coarse.unchecked_into()),
                }
            });
        }
        let abort: AbortController = Reflect::construct(
            &Reflect::get(view.as_ref(), &"AbortController".into())
                .ok()?
                .dyn_into::<Function>()
                .ok()?,
            &Array::new(),
        )
        .ok()?
        .unchecked_into();
        let runtime = Self {
            doc,
            state: Object::new(),
            groups: Map::new(),
            abort,
            coarse: view.match_media(TOUCH_QUERY).ok().flatten(),
        };
        if runtime.install(&key).is_err() {
            runtime.abort.abort();
            return None;
        }
        Some(runtime)
    }

    fn install(&self, key: &Symbol) -> Result<(), JsValue> {
        let target: &EventTarget = self.doc.unchecked_ref();
        let groups = self.groups.clone();
        self.listen(target, "click", true, move |event| {
            let Some(target) = event_element(&event) else {
                return;
            };
            if owner(&target).is_some_and(|root| {
                groups.has(root.as_ref()) && has_attribute(&root, "aria-disabled", "true")
            }) && closest(&target, BUTTON).is_some()
            {
                // Block activation during the commit gap, before descendants
                // have picked up inherited disabled state from their context.
                event.prevent_default();
                event.stop_immediate_propagation();
            }
        })?;
        let groups = self.groups.clone();
        // Bubble at document so delegated caller prevent_default() wins.
        self.listen(target, "keydown", false, move |event| {
            let event: &KeyboardEvent = event.unchecked_ref();
            if event.default_prevented() || event.alt_key() || event.ctrl_key() || event.meta_key()
            {
                return;
            }
            if let Some(target) = event_element(event)
                && let Some(group) = owner(&target)
                && let Some(navigate) = callback(&groups, &group, GroupCallback::Navigate)
            {
                let _ = navigate.call2(&JsValue::UNDEFINED, target.as_ref(), event.as_ref());
            }
        })?;
        let groups = self.groups.clone();
        let doc = self.doc.clone();
        self.listen(target, "focusin", false, move |event| {
            let Some(target) = event_element(&event) else {
                return;
            };
            if doc.active_element().as_ref() == Some(&target)
                && let Some(group) = owner(&target)
                && let Some(repair) = callback(&groups, &group, GroupCallback::Repair)
            {
                let _ = repair.call0(&JsValue::UNDEFINED);
            }
        })?;
        let groups = self.groups.clone();
        self.listen(target, "toggle", true, move |event| {
            if let Some(target) = event_element(&event) {
                repair_matching(&groups, |root| target.contains(Some(root)));
            }
        })?;
        if let Some(coarse) = &self.coarse {
            let groups = self.groups.clone();
            self.listen(coarse.unchecked_ref(), "change", false, move |_| {
                repair_matching(&groups, |_| true);
            })?;
        }
        set(self.state.as_ref(), &"groups".into(), self.groups.as_ref())?;
        set(self.state.as_ref(), &"abort".into(), self.abort.as_ref())?;
        set(
            self.state.as_ref(),
            &"coarse".into(),
            self.coarse.as_ref().map_or(&JsValue::NULL, AsRef::as_ref),
        )?;
        set(self.doc.as_ref(), key.as_ref(), self.state.as_ref())
    }

    fn listen(
        &self,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
        handler: impl Fn(Event) + 'static,
    ) -> Result<(), JsValue> {
        let options = Object::new();
        set(options.as_ref(), &"capture".into(), &is_capture.into())?;
        set(options.as_ref(), &"signal".into(), &self.abort.signal())?;
        let callback = Closure::<dyn Fn(Event)>::own_aborting(handler);
        target.unchecked_ref::<ListeningTarget>().listen(
            name,
            callback.as_js_value().unchecked_ref(),
            &options,
        )?;
        let _ = callback.into_js_value();
        Ok(())
    }

    pub(super) fn register(&self, record: &Rc<GroupRecord>) {
        let weak = Rc::downgrade(record);
        let repair = Closure::<dyn Fn()>::own_aborting(move || {
            if let Some(record) = weak.upgrade() {
                record.repair();
            }
        })
        .into_js_value();
        let weak = Rc::downgrade(record);
        let navigate =
            Closure::<dyn Fn(Element, KeyboardEvent)>::own_aborting(move |target, event| {
                if let Some(record) = weak.upgrade() {
                    record.navigate(&target, &event);
                }
            })
            .into_js_value();
        self.groups.set(
            record.root.as_ref(),
            Array::of2(&repair, &navigate).as_ref(),
        );
    }

    pub(super) fn unregister(&self, root: &Element) {
        self.groups.delete(root.as_ref());
        if self.groups.size() == 0 {
            self.abort.abort();
            let key = Symbol::for_(RUNTIME_KEY);
            if Reflect::get(self.doc.as_ref(), key.as_ref()).ok().as_ref()
                == Some(self.state.as_ref())
            {
                let _ = Reflect::delete_property(self.doc.unchecked_ref::<Object>(), key.as_ref());
            }
        }
    }
}

fn callback(groups: &Map, root: &Element, kind: GroupCallback) -> Option<Function> {
    let entry = groups.get(root.as_ref());
    if !Array::is_array(&entry) {
        return None;
    }
    let index = match kind {
        GroupCallback::Repair => 0,
        GroupCallback::Navigate => 1,
    };
    let callback = entry.unchecked_ref::<Array>().get(index);
    callback.is_function().then(|| callback.unchecked_into())
}

fn repair_matching(groups: &Map, includes: impl Fn(&Element) -> bool) {
    if let Ok(Some(entries)) = try_iter(groups.as_ref()) {
        for entry in entries.filter_map(Result::ok) {
            let root: Element = entry.unchecked_ref::<Array>().get(0).unchecked_into();
            if includes(&root)
                && let Some(repair) = callback(groups, &root, GroupCallback::Repair)
            {
                let _ = repair.call0(&JsValue::UNDEFINED);
            }
        }
    }
}

fn method_exists(object: &JsValue, method: &str) -> bool {
    Reflect::get(object, &method.into()).is_ok_and(|value| value.is_function())
}

fn set(object: &JsValue, key: &JsValue, value: &JsValue) -> Result<(), JsValue> {
    if Reflect::set(object, key, value)? {
        Ok(())
    } else {
        Err(JsValue::from_str(
            "Cannot install the native ButtonGroup document runtime",
        ))
    }
}
