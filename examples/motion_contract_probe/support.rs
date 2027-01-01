use dioxus::core::AttributeValue;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen, throw_val};
use web_sys::js_sys::{Array, Function, Object, Symbol, WeakMap, WeakSet};

use crate::motion::role_value::browser::record;
use crate::private_attributes::reduced_motion;
use crate::utils::{dev_warning, flat_tree, node_type, shared_realm};

#[wasm_bindgen]
pub fn debug_assertions() -> bool {
    cfg!(debug_assertions)
}
#[wasm_bindgen]
pub fn format_dev_message(component: &str, message: &str) -> String {
    dev_warning::format_dev_message(component, message)
}
#[wasm_bindgen]
pub fn dev_warn(component: &str, message: &str, args: &Array) {
    dev_warning::dev_warn_with_args(component, message, &args.iter().collect::<Vec<_>>());
}
#[wasm_bindgen]
pub fn warn_once(key: &str, component: &str, message: &str, args: &Array) {
    dev_warning::warn_once_with_args(key, component, message, &args.iter().collect::<Vec<_>>());
}
#[wasm_bindgen]
pub fn dev_error(component: &str, message: &str, args: &Array) {
    dev_warning::dev_error(component, message, &args.iter().collect::<Vec<_>>());
}

#[wasm_bindgen]
pub struct ProbeWarnings(dev_warning::DevWarnings);

#[wasm_bindgen]
impl ProbeWarnings {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self(dev_warning::DevWarnings::default())
    }
    pub fn warn(&self, component: &str, message: &str, key: Option<String>) {
        self.0.warn(component, message, key.as_deref());
    }
}

#[wasm_bindgen]
pub fn shared_key(name: &str, version: u32) -> Symbol {
    shared_realm::shared_key(name, version)
}

#[wasm_bindgen]
pub fn realm_value(key: &Symbol, create: &Function, accept: &Function) -> Result<JsValue, JsValue> {
    // A failed creator must exit before the owner writes a realm property.
    let mut failure = None;
    let result = shared_realm::realm_value(
        key,
        || {
            create
                .call0(&JsValue::UNDEFINED)
                .unwrap_or_else(|error| throw_val(error))
        },
        |value| match accept.call1(&JsValue::UNDEFINED, &value) {
            Ok(accepted) => accepted.is_truthy().then_some(value),
            Err(error) => {
                failure = Some(error);
                Some(value)
            }
        },
    );
    failure.map_or(Ok(result), Err)
}

#[wasm_bindgen]
pub fn shared_weak_map(name: &str, version: u32) -> WeakMap {
    shared_realm::realm_value(
        &shared_realm::shared_key(name, version),
        WeakMap::new,
        |value| value.dyn_into().ok(),
    )
}

#[wasm_bindgen]
pub fn shared_weak_set(name: &str, version: u32) -> WeakSet {
    shared_realm::realm_value(
        &shared_realm::shared_key(name, version),
        WeakSet::new,
        |value| value.dyn_into().ok(),
    )
}

#[wasm_bindgen]
pub fn is_node(value: &JsValue) -> bool {
    node_type::is_node(value)
}
#[wasm_bindgen]
pub fn is_element(value: &JsValue) -> bool {
    node_type::is_element(value)
}
#[wasm_bindgen]
pub fn is_document(value: &JsValue) -> bool {
    node_type::is_document(value)
}
#[wasm_bindgen]
pub fn is_html_element(value: &JsValue) -> bool {
    node_type::is_html_element(value)
}
#[wasm_bindgen]
pub fn is_shadow_root(value: &JsValue) -> bool {
    node_type::is_shadow_root(value)
}
#[wasm_bindgen]
pub fn is_shown_as_popover(value: &JsValue) -> bool {
    node_type::is_shown_as_popover(value.unchecked_ref())
}
#[wasm_bindgen]
pub fn is_dialog_shown(value: &JsValue) -> bool {
    node_type::is_dialog_shown(value.unchecked_ref())
}
#[wasm_bindgen]
pub fn is_displayed_while_closed(value: &JsValue) -> bool {
    node_type::is_displayed_while_closed(value.unchecked_ref())
}

#[wasm_bindgen]
pub fn parent_across_shadow(node: &JsValue) -> JsValue {
    flat_tree::parent_across_shadow(node.unchecked_ref())
        .map(JsValue::from)
        .unwrap_or(JsValue::NULL)
}
#[wasm_bindgen]
pub fn contains_along_flat_tree(ancestor: &JsValue, node: &JsValue) -> bool {
    flat_tree::contains_along_flat_tree(ancestor.unchecked_ref(), node.unchecked_ref())
}
#[wasm_bindgen]
pub fn deep_active_element(document: &JsValue) -> JsValue {
    flat_tree::deep_active_element(document.is_object().then(|| document.unchecked_ref()))
        .map(JsValue::from)
        .unwrap_or(JsValue::NULL)
}
#[wasm_bindgen]
pub fn shadow_host_of(node: &JsValue) -> JsValue {
    flat_tree::shadow_host_of(node.unchecked_ref())
        .map(JsValue::from)
        .unwrap_or(JsValue::NULL)
}
#[wasm_bindgen]
pub fn shadow_roots_outward(node: &JsValue) -> Result<Array, JsValue> {
    flat_tree::shadow_roots_outward(node.unchecked_ref())
        .into_iter()
        .map(|boundary| {
            record([
                ("root", boundary.root.into()),
                ("host", boundary.host.into()),
            ])
            .map(JsValue::from)
        })
        .collect()
}

#[wasm_bindgen]
pub fn reduced_motion_mark_props(marked: bool) -> Result<Object, JsValue> {
    record(
        reduced_motion::reduced_motion_mark_props(marked)
            .into_iter()
            .filter_map(|attribute| match attribute.value {
                AttributeValue::Text(value) => Some((attribute.name, value.into())),
                _ => None,
            }),
    )
}
#[wasm_bindgen]
pub fn set_root_reduced_motion_mark(root: &JsValue, marked: bool) -> Result<(), JsValue> {
    reduced_motion::set_root_reduced_motion_mark(root.unchecked_ref(), marked)
}
#[wasm_bindgen]
pub fn theme_reduces_motion(element: &JsValue) -> bool {
    reduced_motion::theme_reduces_motion(element.is_object().then(|| element.unchecked_ref()))
}
