use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::iter::successors;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element as DomElement, HtmlElement, Window, window};

use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

const BLOCK_SELECTOR: &str = "[data-richtext-code]";

#[wasm_bindgen]
extern "C" {
    type HeaderMutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &HeaderMutationObserver,
        element: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &HeaderMutationObserver);
}

pub(super) fn use_position_headers(id: String) -> EventHandler<MountedEvent> {
    let owner = use_hook(|| Rc::new(RefCell::new(None::<Rc<PositionHeaders>>)));
    let cleanup = Rc::clone(&owner);
    use_drop(move || {
        cleanup.take();
    });
    use_callback(move |event: MountedEvent| {
        let layer = event
            .data()
            .downcast::<DomElement>()
            .cloned()
            .or_else(|| window()?.document()?.get_element_by_id(&id));
        owner.replace(layer.and_then(PositionHeaders::mount));
    })
}

struct PositionHeaders {
    view: Window,
    layer: DomElement,
    content: DomElement,
    frame: Cell<Option<i32>>,
    on_frame: Closure<dyn Fn()>,
    on_window_resize: Closure<dyn Fn()>,
    resize: Option<ResizeObservation>,
    mutation: Option<MutationObservation>,
}

impl PositionHeaders {
    fn mount(layer: DomElement) -> Option<Rc<Self>> {
        let content = layer.previous_element_sibling()?;
        let view = layer.owner_document()?.default_view()?;
        let headers = Rc::new_cyclic(|weak: &Weak<Self>| {
            let on_frame = closure(weak, Self::measure);
            let on_window_resize = closure(weak, Self::schedule);
            let for_resize = weak.clone();
            let resize = ResizeObservation::new(&view, move |_| {
                if let Some(headers) = for_resize.upgrade() {
                    headers.schedule();
                }
            });
            let mutation = MutationObservation::new(
                &view,
                &content,
                &layer,
                closure(weak, Self::observe_blocks),
            );
            Self {
                view,
                layer,
                content,
                frame: Cell::new(None),
                on_frame,
                on_window_resize,
                resize,
                mutation,
            }
        });
        let _ = headers.view.add_event_listener_with_callback(
            "resize",
            headers.on_window_resize.as_ref().unchecked_ref(),
        );
        headers.observe_blocks();
        Some(headers)
    }

    fn blocks(&self) -> impl Iterator<Item = DomElement> {
        self.content
            .query_selector_all(BLOCK_SELECTOR)
            .ok()
            .into_iter()
            .flat_map(|nodes| {
                (0..nodes.length()).filter_map(move |index| nodes.get(index)?.dyn_into().ok())
            })
    }

    fn observe_blocks(&self) {
        if let Some(resize) = &self.resize {
            resize.disconnect();
            resize.observe(&self.content, ResizeBox::Content);
            for block in self.blocks() {
                resize.observe(&block, ResizeBox::Content);
            }
        }
        self.schedule();
    }

    fn schedule(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.on_frame.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn measure(&self) {
        self.frame.set(None);
        let blocks: HashMap<_, _> = self
            .blocks()
            .filter_map(|block| {
                let index = block.get_attribute("data-richtext-code")?;
                Some((index, block.dyn_into::<HtmlElement>().ok()?))
            })
            .collect();
        // Match the document and overlay in their shared offset space. Using
        // viewport rects instead would move the copy target on inner scrolling.
        for header in successors(
            self.layer.first_element_child(),
            DomElement::next_element_sibling,
        ) {
            let Some(block) = header
                .get_attribute("data-richtext-code-header")
                .and_then(|index| blocks.get(&index))
            else {
                continue;
            };
            let Ok(header) = header.dyn_into::<HtmlElement>() else {
                continue;
            };
            let style = header.style();
            let _ = style.set_property(
                "left",
                &format!("{}px", block.offset_left() + block.client_left()),
            );
            let _ = style.set_property(
                "top",
                &format!("{}px", block.offset_top() + block.client_top()),
            );
            let _ = style.set_property("width", &format!("{}px", block.client_width()));
            let _ = header.set_attribute("data-positioned", "");
        }
    }
}

impl Drop for PositionHeaders {
    fn drop(&mut self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        self.mutation.take();
        let _ = self.view.remove_event_listener_with_callback(
            "resize",
            self.on_window_resize.as_ref().unchecked_ref(),
        );
    }
}

fn closure(weak: &Weak<PositionHeaders>, callback: fn(&PositionHeaders)) -> Closure<dyn Fn()> {
    let weak = weak.clone();
    Closure::own_aborting(move || {
        if let Some(headers) = weak.upgrade() {
            callback(&headers);
        }
    })
}

struct MutationObservation {
    observer: HeaderMutationObserver,
    _on_mutation: Closure<dyn Fn()>,
}

impl MutationObservation {
    fn new(
        view: &Window,
        content: &DomElement,
        layer: &DomElement,
        on_mutation: Closure<dyn Fn()>,
    ) -> Option<Self> {
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let observation = Self {
            observer: Reflect::construct(&constructor, &Array::of1(on_mutation.as_js_value()))
                .ok()?
                .unchecked_into(),
            _on_mutation: on_mutation,
        };
        let child_list = Object::new();
        Reflect::set(&child_list, &"childList".into(), &JsValue::TRUE).ok()?;
        observation.observer.observe(layer, &child_list).ok()?;
        for flag in ["subtree", "characterData", "attributes"] {
            Reflect::set(&child_list, &flag.into(), &JsValue::TRUE).ok()?;
        }
        observation.observer.observe(content, &child_list).ok()?;
        Some(observation)
    }
}

impl Drop for MutationObservation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
