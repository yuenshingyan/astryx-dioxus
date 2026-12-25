use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::Element;
use web_sys::js_sys::{Array, Function, Object};

use super::super::browser::{after_event, call, construct, get, set};
use super::super::chat_layout::ChatLayoutScrollRef;

pub(super) struct HistoryObserver {
    observer: JsValue,
    is_active: Rc<Cell<bool>>,
    _callback: Closure<dyn Fn(Array)>,
}

impl HistoryObserver {
    pub(super) fn observe(
        id: &str,
        target: Option<&(String, Option<ChatLayoutScrollRef>)>,
        load: Callback<()>,
    ) -> Option<Self> {
        let view = web_sys::window()?;
        let doc = view.document()?;
        let sentinel = doc.get_element_by_id(id)?;
        let root = match target {
            Some((id, None)) => Some(layout_ancestor(&sentinel, id)?),
            Some((_, Some(ChatLayoutScrollRef::ElementId(id)))) => Some(doc.get_element_by_id(id)?),
            _ => None,
        };
        if root
            .as_ref()
            .is_some_and(|root| !root.contains(Some(&sentinel)))
        {
            return None;
        }
        let constructor: Function = get(view.as_ref(), "IntersectionObserver").dyn_into().ok()?;
        let options = Object::new();
        set(
            options.as_ref(),
            "root",
            &root.map_or(JsValue::NULL, Into::into),
        )
        .ok()?;
        set(options.as_ref(), "threshold", &0.into()).ok()?;
        let is_active = Rc::new(Cell::new(true));
        let current = is_active.clone();
        let element = sentinel.clone();
        let callback: Closure<dyn Fn(Array)> = Closure::own_aborting(move |entries: Array| {
            if current.get()
                && element.is_connected()
                && entries
                    .iter()
                    .any(|entry| get(&entry, "isIntersecting").as_bool() == Some(true))
            {
                let current = Rc::downgrade(&current);
                let element = element.clone();
                after_event(move || {
                    if current.upgrade().is_some_and(|current| current.get())
                        && element.is_connected()
                    {
                        load.call(());
                    }
                });
            }
        });
        let observer = construct(
            &constructor,
            &[callback.as_js_value().clone(), options.into()],
        )
        .ok()?;
        let result = Self {
            observer,
            is_active,
            _callback: callback,
        };
        call(&result.observer, "observe", &[sentinel.into()]).ok()?;
        Some(result)
    }
}

impl Drop for HistoryObserver {
    fn drop(&mut self) {
        self.is_active.set(false);
        let _ = call(&self.observer, "disconnect", &[]);
        let _ = call(&self.observer, "takeRecords", &[]);
    }
}

fn layout_ancestor(sentinel: &Element, id: &str) -> Option<Element> {
    let mut ancestor = Some(sentinel.clone());
    while let Some(element) = ancestor {
        if element.get_attribute("data-astryx-chat-scroll").as_deref() == Some(id) {
            return Some(element);
        }
        ancestor = element.parent_element();
    }
    None
}
