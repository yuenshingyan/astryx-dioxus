use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::Element;
use web_sys::js_sys::{Array, Function, Object, Reflect};

use crate::utils::shared_resize_observer::{ResizeCallback, ResizeSubscription, observe_resize};

const WRAPPED: &str = "data-astryx-toolbar-wrapped";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type LaneElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &LaneElement) -> LaneRect;

    type LaneRect;

    #[wasm_bindgen(method, getter, structural)]
    fn height(this: &LaneRect) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn top(this: &LaneRect) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn bottom(this: &LaneRect) -> f64;
}

/// The toolbar owns the shared rail only when its lanes occupy one line.
pub(super) struct TabRail {
    state: Rc<RailState>,
    _changes: Closure<dyn Fn()>,
}

impl TabRail {
    pub(super) fn attach(row: &Element) -> Option<Self> {
        let section = row.parent_element()?;
        let view = row.owner_document()?.default_view()?;
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let state = Rc::new(RailState {
            row: row.clone(),
            section,
            observer: RefCell::new(None),
            sizes: RefCell::new(Vec::new()),
        });
        let changed = Rc::downgrade(&state);
        let changes = Closure::own_aborting(move || {
            if let Some(state) = changed.upgrade() {
                state.refresh();
            }
        });
        let observer = Reflect::construct(&constructor, &Array::of1(changes.as_js_value()))
            .ok()?
            .unchecked_into();
        state.observer.replace(Some(observer));
        state.refresh();
        Some(Self {
            state,
            _changes: changes,
        })
    }
}

impl Drop for TabRail {
    fn drop(&mut self) {
        if let Some(observer) = self.state.observer.borrow_mut().take() {
            observer.disconnect();
        }
        self.state.sizes.borrow_mut().clear();
        let _ = self.state.row.remove_attribute(WRAPPED);
    }
}

struct RailState {
    row: Element,
    section: Element,
    observer: RefCell<Option<MutationObserver>>,
    sizes: RefCell<Vec<ResizeSubscription>>,
}

impl RailState {
    fn refresh(self: &Rc<Self>) {
        self.sizes.borrow_mut().clear();
        let observer = self.observer.borrow();
        let Some(observer) = observer.as_ref() else {
            return;
        };
        observer.disconnect();
        watch(observer, &self.section, false, Some("class"));
        watch(observer, &self.row, true, Some("data-center"));
        if !self.row.has_attribute("data-center")
            || !self
                .section
                .matches(".astryx-section--divider-bottom")
                .unwrap_or(false)
        {
            let _ = self.row.remove_attribute(WRAPPED);
            return;
        }
        let lanes: Vec<_> = lanes(&self.row).collect();
        for lane in &lanes {
            watch(observer, lane, true, None);
        }
        if !self
            .row
            .query_selector(":scope > div > .astryx-tab-list")
            .is_ok_and(|tab_list| tab_list.is_some())
        {
            let _ = self.row.remove_attribute(WRAPPED);
            return;
        }
        self.update();
        let owner = Rc::downgrade(self);
        let callback: ResizeCallback = Rc::new(move |_| {
            if let Some(state) = owner.upgrade() {
                state.update();
            }
        });
        *self.sizes.borrow_mut() = std::iter::once(self.row.clone())
            .chain(lanes)
            .filter_map(|element| observe_resize(&element, callback.clone(), true))
            .collect();
    }

    fn update(&self) {
        let boxes = lanes(&self.row)
            .map(|element| element.unchecked_ref::<LaneElement>().rect())
            .filter(|rect| rect.height() > 0.0);
        let (count, top, bottom) = boxes.fold(
            (0, f64::NEG_INFINITY, f64::INFINITY),
            |(count, top, bottom), rect| {
                (count + 1, top.max(rect.top()), bottom.min(rect.bottom()))
            },
        );
        let _ = self
            .row
            .toggle_attribute_with_force(WRAPPED, count > 1 && top >= bottom);
    }
}

fn lanes(row: &Element) -> impl Iterator<Item = Element> {
    std::iter::successors(row.first_element_child(), Element::next_element_sibling)
}

fn watch(
    observer: &MutationObserver,
    element: &Element,
    has_children: bool,
    attribute: Option<&str>,
) {
    let options = Object::new();
    if has_children {
        let _ = Reflect::set(&options, &"childList".into(), &JsValue::TRUE);
    }
    if let Some(attribute) = attribute {
        let _ = Reflect::set(
            &options,
            &"attributeFilter".into(),
            Array::of1(&attribute.into()).as_ref(),
        );
    }
    let _ = observer.observe(element, &options);
}
