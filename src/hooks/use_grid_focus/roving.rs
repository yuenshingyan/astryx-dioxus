use std::cell::{Cell, RefCell};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Map, Object, Reflect};
use web_sys::{Element, HtmlElement};

#[wasm_bindgen]
extern "C" {
    pub(super) type MutationObserver;

    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(method, js_name = takeRecords)]
    fn take_records(this: &MutationObserver) -> Array;
}

pub(super) const DEFAULT_SELECTOR: &str =
    r#"button:not([disabled]), [tabindex]:not([tabindex="-1"])"#;
pub(super) const MANAGED_SELECTOR: &str = "button:not([disabled]), [tabindex]";
const TAB_INDEX: &str = "tabindex";

pub(super) struct Targets<T> {
    indices: Map<Element, JsValue>,
    entries: Vec<(HtmlElement, T)>,
}

impl<T> Default for Targets<T> {
    fn default() -> Self {
        Self {
            indices: Map::new_typed(),
            entries: Vec::new(),
        }
    }
}

impl<T> Targets<T> {
    pub(super) fn get(&self, target: &Element) -> Option<&T> {
        let index = self.indices.get_checked(target)?.as_f64()? as usize;
        self.entries.get(index).map(|(_, value)| value)
    }

    pub(super) fn set(&mut self, target: HtmlElement, value: T) {
        if let Some(index) = self
            .indices
            .get_checked(&target)
            .and_then(|index| index.as_f64())
        {
            self.entries[index as usize].1 = value;
        } else {
            self.indices
                .set(&target, &JsValue::from_f64(self.entries.len() as f64));
            self.entries.push((target, value));
        }
    }
}

struct TabIndex {
    original: Option<String>,
    written: &'static str,
}

impl TabIndex {
    fn restore(&self, target: &HtmlElement) {
        if target.get_attribute(TAB_INDEX).as_deref() != Some(self.written)
            || self.original.as_deref() == Some(self.written)
        {
            return;
        }
        if let Some(original) = &self.original {
            let _ = target.set_attribute(TAB_INDEX, original);
        } else {
            let _ = target.remove_attribute(TAB_INDEX);
        }
    }
}

pub(super) struct Roving {
    observer: MutationObserver,
    managed: RefCell<Targets<TabIndex>>,
    is_syncing: Cell<bool>,
    is_active: Cell<bool>,
}

impl Roving {
    pub(super) fn new(
        root: &Element,
        callback: impl Fn(Array, MutationObserver) + 'static,
    ) -> Option<Self> {
        let options = Object::new();
        for key in ["childList", "subtree", "attributes"] {
            if !Reflect::set(&options, &JsValue::from_str(key), &JsValue::TRUE).ok()? {
                return None;
            }
        }
        let callback = Closure::<dyn Fn(Array, MutationObserver)>::own_aborting(callback);
        let observer = MutationObserver::new(callback.as_js_value().unchecked_ref()).ok()?;
        observer.observe(root, &options).ok()?;
        // Hand the closure to the observer's host lifetime. A retained old delivery
        // remains callable after disconnect but cannot reach the former grid owner.
        let _ = callback.into_js_value();
        Some(Self {
            observer,
            managed: RefCell::default(),
            is_syncing: Cell::new(false),
            is_active: Cell::new(true),
        })
    }

    pub(super) fn observes_with(&self, observer: &MutationObserver) -> bool {
        let current: &JsValue = self.observer.as_ref();
        let delivered: &JsValue = observer.as_ref();
        current == delivered
    }

    pub(super) fn stop(&self) {
        self.is_active.set(false);
        self.observer.disconnect();
        let managed = self.managed.take();
        for (target, state) in managed.entries {
            state.restore(&target);
        }
    }

    pub(super) fn owns(&self, target: &HtmlElement) -> bool {
        self.managed.borrow().get(target).is_some()
    }

    pub(super) fn includes_generic_cell(&self, cell: &HtmlElement) -> bool {
        let actual = cell.get_attribute(TAB_INDEX);
        let managed = self.managed.borrow();
        let index = managed
            .get(cell)
            .filter(|state| Some(state.written) == actual.as_deref())
            .map_or(actual.as_deref(), |state| state.original.as_deref());
        index.is_some_and(|index| index != "-1")
    }

    pub(super) fn sync(
        &self,
        preferred: Option<&Element>,
        collect_targets: impl FnOnce() -> Targets<bool>,
    ) {
        if !self.is_active.get() || self.is_syncing.replace(true) {
            return;
        }
        let targets = collect_targets();
        self.reconcile(preferred, &targets);
        self.is_syncing.set(false);
    }

    fn reconcile(&self, preferred: Option<&Element>, targets: &Targets<bool>) {
        if !self.is_active.get() {
            return;
        }
        let old = self.managed.take();
        for (target, state) in &old.entries {
            if targets.get(target).is_none() {
                state.restore(target);
            }
        }
        let enabled = || targets.entries.iter().filter(|(_, is_enabled)| *is_enabled);
        let stop = preferred
            .filter(|target| targets.get(target) == Some(&true))
            .or_else(|| {
                enabled()
                    .find(|(target, _)| target.get_attribute(TAB_INDEX).as_deref() == Some("0"))
                    .or_else(|| enabled().next())
                    .map(|(target, _)| target.as_ref())
            });
        for (target, _) in &targets.entries {
            if !self.is_active.get() {
                return;
            }
            let actual = target.get_attribute(TAB_INDEX);
            let written = if stop == Some(target.as_ref()) {
                "0"
            } else {
                "-1"
            };
            let original = match old.get(target) {
                Some(state) if actual.as_deref() == Some(state.written) => state.original.clone(),
                _ => actual.clone(),
            };
            self.managed
                .borrow_mut()
                .set(target.clone(), TabIndex { original, written });
            if actual.as_deref() != Some(written) {
                let _ = target.set_attribute(TAB_INDEX, written);
            }
        }
        self.observer.take_records();
    }
}
