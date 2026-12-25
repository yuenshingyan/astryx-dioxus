// SelectableCard's released before-layer policy. Neutral transport is shared;
// isolation and delayed native default cancellation stay with their source owner.
use std::rc::Rc;

use dioxus::prelude::{EventHandler, MouseEvent, PointerEvent};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen, throw_val};
use web_sys::js_sys::{Reflect, TypeError};
use web_sys::{
    Document, Element, Event as DomEvent, HtmlInputElement, MouseEvent as DomMouseEvent, Node,
    NodeList, PointerEvent as DomPointerEvent,
};

use crate::hooks::use_clickable_container::native::with_current_target;
use crate::layer::layer_surface_press::layer_surface_owner;
use crate::private_attributes::layer_root::closest_layer_root;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Node, js_name = Node)]
    type RadioTree;

    // A non-composed tree root may be a Document, ShadowRoot, or Element.
    #[wasm_bindgen(method, catch, structural, js_name = querySelectorAll)]
    fn radio_peers(this: &RadioTree, selector: &str) -> Result<NodeList, JsValue>;
}

fn property(object: &JsValue, name: &str) -> JsValue {
    Reflect::get(object, &JsValue::from_str(name)).unwrap_or_else(|error| throw_val(error))
}

fn restore_radio_peers(input: &HtmlInputElement) {
    if input.name().is_empty() {
        return;
    }
    let peers = input
        .get_root_node()
        .unchecked_ref::<RadioTree>()
        .radio_peers(r#".astryx-selectable-card__input[type="radio"]"#)
        .unwrap_or_else(|error| throw_val(error));
    // Native activation also changes the selected sibling. Restore only peers
    // on this controlled channel in the same tree, with the same name and form.
    for index in 0..peers.length() {
        let Some(peer) = peers.item(index) else {
            continue;
        };
        if property(&peer, "name") != JsValue::from_str(&input.name())
            || property(&peer, "form") != property(input, "form")
        {
            continue;
        }
        let parent = peer.parent_element().unwrap_or_else(|| {
            throw_val(TypeError::new("The selectable radio has no parent element").into())
        });
        let is_selected =
            property(&property(&parent, "dataset"), "selected") == JsValue::from_str("true");
        let changed = Reflect::set(
            &peer,
            &JsValue::from_str("checked"),
            &JsValue::from_bool(is_selected),
        )
        .unwrap_or_else(|error| throw_val(error));
        if !changed {
            throw_val(
                TypeError::new("The selectable radio checked property is not writable").into(),
            );
        }
    }
}

pub(super) fn call_mouse_owner(
    handler: EventHandler<MouseEvent>,
    event: MouseEvent,
    root: &Element,
) {
    let data = event.data();
    if let Some(native) = data.downcast::<DomMouseEvent>() {
        if let Err(err) = with_current_target(native.as_ref(), root, move || handler.call(event)) {
            throw_val(err);
        }
    } else {
        handler.call(event);
    }
}

pub(super) fn call_pointer_owner(
    handler: EventHandler<PointerEvent>,
    event: PointerEvent,
    root: &Element,
) {
    let data = event.data();
    if let Some(native) = data.downcast::<DomPointerEvent>() {
        if let Err(err) = with_current_target(native.as_ref(), root, move || handler.call(event)) {
            throw_val(err);
        }
    } else {
        handler.call(event);
    }
}

pub(super) fn owns_portaled_layer(root: &Element, layer: &Element) -> bool {
    let mut current = Some(layer.clone());
    let mut visited = Vec::new();
    while let Some(layer) = current {
        if visited.contains(&layer) {
            return false;
        }
        visited.push(layer.clone());
        let Some(anchor) = layer_surface_owner(&layer) else {
            return false;
        };
        if root.contains(Some(&anchor)) {
            return true;
        }
        // A trigger may itself live in a parent portal. Follow only actual
        // Layer-owned metadata; arbitrary popover/dialog attributes never count.
        current = closest_layer_root(&anchor);
    }
    false
}

pub(super) fn restore_checked(input: &HtmlInputElement, is_selected: bool) {
    if input.type_() == "radio" {
        restore_radio_peers(input);
    }
    input.set_checked(is_selected);
}

type BubbleCallback = Closure<dyn Fn(DomEvent)>;

pub(super) struct DeferredDefault {
    document: Document,
    name: String,
    callback: Rc<BubbleCallback>,
}

impl DeferredDefault {
    pub fn new(event: &DomMouseEvent, root: &Element) -> Self {
        let document = root.owner_document().unwrap_or_else(|| {
            throw_val(TypeError::new("The selectable card has no owner document").into())
        });
        let name = event.type_();
        let original: DomEvent = event.clone().into();
        let callback = Rc::<BubbleCallback>::new_cyclic(|weak| {
            let weak = weak.clone();
            let document = document.clone();
            let name = name.clone();
            Closure::new(move |bubbled: DomEvent| {
                if let Some(callback) = weak.upgrade() {
                    // Disarm even if a different event reaches document first.
                    Self::unlisten(&document, &name, &callback);
                    if bubbled == original {
                        original.prevent_default();
                    }
                }
            })
        });
        document
            .add_event_listener_with_callback(&name, callback.as_ref().as_ref().unchecked_ref())
            .unwrap_or_else(|error| throw_val(error));
        Self {
            document,
            name,
            callback,
        }
    }

    fn unlisten(document: &Document, name: &str, callback: &BubbleCallback) {
        document
            .remove_event_listener_with_callback(name, callback.as_ref().unchecked_ref())
            .unwrap_or_else(|error| throw_val(error));
    }
}

impl Drop for DeferredDefault {
    fn drop(&mut self) {
        Self::unlisten(&self.document, &self.name, &self.callback);
    }
}
