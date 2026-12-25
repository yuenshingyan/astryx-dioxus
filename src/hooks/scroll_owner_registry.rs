//! Private DOM-realm registry shared by Astryx scroll owners and keyboard delegation.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::Element;
use web_sys::js_sys::{Object, Reflect, Symbol, WeakMap};

use super::use_scrollable_area::{ScrollAxisState, ScrollableAreaState};

const REGISTRY_KEY: &str = "astryx.scroll-owners.v1";
type Owners = WeakMap<Element, Object>;

fn registry(viewport: &Element, should_create: bool) -> Option<Owners> {
    let view = viewport.owner_document()?.default_view()?;
    let key = Symbol::for_(REGISTRY_KEY);
    let value = Reflect::get(view.as_ref(), key.as_ref()).ok()?;
    if value.is_null_or_undefined() && should_create {
        let owners = Owners::new_typed();
        return Reflect::set(view.as_ref(), key.as_ref(), owners.as_ref())
            .ok()?
            .then_some(owners);
    }
    // A viewport in another window need not share this instance's WeakMap prototype.
    ["get", "set", "has", "delete"]
        .into_iter()
        .all(|name| Reflect::get(&value, &name.into()).is_ok_and(|method| method.is_function()))
        .then(|| value.unchecked_into())
}

pub(crate) fn is_registered_scroll_owner(viewport: &Element) -> bool {
    registry(viewport, false).is_some_and(|owners| owners.has(viewport))
}

pub(crate) struct ScrollOwnerRegistration {
    viewport: Element,
    owners: Owners,
    current: Option<Object>,
}

impl ScrollOwnerRegistration {
    pub(crate) fn new(viewport: &Element) -> Option<Self> {
        Some(Self {
            viewport: viewport.clone(),
            owners: registry(viewport, true)?,
            current: None,
        })
    }

    pub(crate) fn publish(&mut self, state: ScrollableAreaState) {
        let record = Object::new();
        let _ = Reflect::set(&record, &"inline".into(), &axis_record(state.inline));
        let _ = Reflect::set(&record, &"block".into(), &axis_record(state.block));
        self.owners.set(&self.viewport, &record);
        self.current = Some(record);
    }
}

impl Drop for ScrollOwnerRegistration {
    fn drop(&mut self) {
        if let Some(current) = &self.current
            && self.owners.get_checked(&self.viewport).as_ref() == Some(current)
        {
            self.owners.delete(&self.viewport);
        }
    }
}

fn axis_record(state: ScrollAxisState) -> Object {
    let record = Object::new();
    for (name, value) in [
        ("isScrollable", state.is_scrollable),
        ("atStart", state.at_start),
        ("atEnd", state.at_end),
    ] {
        let _ = Reflect::set(&record, &name.into(), &JsValue::from_bool(value));
    }
    record
}
