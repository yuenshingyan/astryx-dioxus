//! Anchor-clear placement and scroll-stop observation from useLayer.tsx.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Event, HtmlElement, Node, Window};

use super::platform::{self, Frame};
use crate::layer::preserve_animations::preserve_animations;
use crate::layer::settled_box::{LayerBox, bounding_box, settled_box};
use crate::utils::flat_tree::{contains_along_flat_tree, parent_across_shadow};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::node_type::{is_node, is_shadow_root};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

pub(super) fn keep_anchor_clear(
    layer: &HtmlElement,
    anchor: &Element,
) -> Result<Option<(LayerBox, LayerBox)>, JsValue> {
    let anchor_box = bounding_box(anchor)?;
    let viewport = layer
        .owner_document()
        .and_then(|doc| doc.document_element())
        .map_or(0.0, |root| f64::from(root.client_height()));
    let layer_box = settled_box(layer)?;
    let covers = layer_box.width > 0.0
        && layer_box.height > 0.0
        && layer_box.left < anchor_box.right()
        && anchor_box.left < layer_box.right()
        && layer_box.top < anchor_box.bottom()
        && anchor_box.top < layer_box.bottom();
    let anchor_in_view = anchor_box.bottom() > 0.0 && anchor_box.top < viewport;
    let outside = layer_box.width > 0.0
        && layer_box.height > 0.0
        && anchor_in_view
        && (layer_box.top < 0.0 || layer_box.bottom() > viewport);
    if covers || outside {
        preserve_animations(layer.as_ref(), || {
            let style = layer.style();
            let display = style.get_property_value("display")?;
            let priority = style.get_property_priority("display");
            style.set_property("display", "none")?;
            let read = bounding_box(layer.as_ref());
            let restore = if display.is_empty() {
                style.remove_property("display").map(|_| ())
            } else {
                style.set_property_with_priority("display", &display, &priority)
            };
            read.map(|_| ()).and(restore)
        })?;
        return Ok(None);
    }
    Ok(Some((layer_box, anchor_box)))
}

pub(super) struct ClearanceObservation {
    _resize: Option<ResizeObservation>,
    _scroll: Rc<ScrollStop>,
    _listeners: Vec<InputSubscription>,
}

impl ClearanceObservation {
    pub fn new(
        layer: &Element,
        anchor: &Element,
        reread: impl Fn() + 'static,
    ) -> Result<Self, JsValue> {
        let view = layer
            .owner_document()
            .and_then(|doc| doc.default_view())
            .ok_or_else(|| JsValue::from_str("layer has no viewport"))?;
        let reread: Rc<dyn Fn()> = Rc::new(reread);
        let resized = reread.clone();
        let resize = ResizeObservation::new(&view, move |_| resized());
        if let Some(observer) = &resize {
            observer.observe(layer, ResizeBox::Content);
            observer.observe(anchor, ResizeBox::Content);
            let mut child = layer.first_element_child();
            while let Some(element) = child {
                observer.observe(&element, ResizeBox::Content);
                child = element.next_element_sibling();
            }
        }
        let scroll = Rc::new(ScrollStop {
            view: view.clone(),
            anchor: anchor.clone(),
            epoch: Cell::new(0),
            frame: RefCell::new(None),
            timer: RefCell::new(None),
            callback: reread.clone(),
        });
        let mut listeners = Vec::new();
        listeners.push(listen_input(
            view.as_ref(),
            "resize",
            move |_| {
                reread();
                Ok(())
            },
            InputListenerOptions::default(),
        )?);
        let fires_scroll_end = !platform::field(view.as_ref(), "onscrollend").is_undefined();
        let mut targets = vec![view.unchecked_into::<web_sys::EventTarget>()];
        let mut roots: Vec<Node> = Vec::new();
        for node in std::iter::successors(
            Some(anchor.clone().unchecked_into::<Node>()),
            parent_across_shadow,
        ) {
            let root = node.get_root_node();
            if is_shadow_root(root.as_ref()) && !roots.contains(&root) {
                roots.push(root);
            }
        }
        targets.extend(roots.into_iter().map(JsCast::unchecked_into));
        for target in targets {
            let weak = Rc::downgrade(&scroll);
            listeners.push(listen_input(
                &target,
                "scroll",
                move |event| {
                    if let Some(state) = weak.upgrade().filter(|state| state.owns(&event)) {
                        state.cancel();
                        if !fires_scroll_end {
                            state.wait_still()?;
                        }
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: true,
                    is_passive: true,
                    ..InputListenerOptions::default()
                },
            )?);
            if fires_scroll_end {
                let weak = Rc::downgrade(&scroll);
                listeners.push(listen_input(
                    &target,
                    "scrollend",
                    move |event| {
                        if let Some(state) = weak.upgrade().filter(|state| state.owns(&event)) {
                            state.after_paint()?;
                        }
                        Ok(())
                    },
                    InputListenerOptions {
                        is_capture: true,
                        is_passive: true,
                        ..InputListenerOptions::default()
                    },
                )?);
            }
        }
        Ok(Self {
            _resize: resize,
            _scroll: scroll,
            _listeners: listeners,
        })
    }
}

struct Timer {
    view: Window,
    id: i32,
    _callback: Closure<dyn FnMut()>,
}
impl Timer {
    fn new(view: &Window, ms: i32, callback: impl FnOnce() + 'static) -> Result<Self, JsValue> {
        let callback = Closure::<dyn FnMut()>::once_aborting(callback);
        let id = view.set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            ms,
        )?;
        Ok(Self {
            view: view.clone(),
            id,
            _callback: callback,
        })
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.id);
    }
}

struct ScrollStop {
    view: Window,
    anchor: Element,
    epoch: Cell<u64>,
    frame: RefCell<Option<Frame>>,
    timer: RefCell<Option<Timer>>,
    callback: Rc<dyn Fn()>,
}
impl ScrollStop {
    fn owns(&self, event: &Event) -> bool {
        event.target().is_some_and(|target| {
            is_node(target.as_ref())
                && contains_along_flat_tree(target.unchecked_ref(), self.anchor.as_ref())
        })
    }
    fn cancel(&self) {
        self.epoch.set(self.epoch.get().saturating_add(1));
        self.frame.borrow_mut().take();
        self.timer.borrow_mut().take();
    }
    fn wait_still(self: &Rc<Self>) -> Result<(), JsValue> {
        let weak = Rc::downgrade(self);
        let epoch = self.epoch.get();
        let timer = Timer::new(&self.view, 150, move || {
            if let Some(state) = weak.upgrade().filter(|state| state.epoch.get() == epoch) {
                state.timer.borrow_mut().take();
                let _ = state.after_paint();
            }
        })?;
        self.timer.replace(Some(timer));
        Ok(())
    }
    fn after_paint(self: &Rc<Self>) -> Result<(), JsValue> {
        self.cancel();
        let epoch = self.epoch.get();
        let weak = Rc::downgrade(self);
        let frame = Frame::new(&self.view, move || {
            if let Some(state) = weak.upgrade().filter(|state| state.epoch.get() == epoch) {
                state.frame.borrow_mut().take();
                let weak = Rc::downgrade(&state);
                let timer = Timer::new(&state.view, 0, move || {
                    if let Some(state) = weak.upgrade().filter(|state| state.epoch.get() == epoch) {
                        state.timer.borrow_mut().take();
                        let weak = Rc::downgrade(&state);
                        if let Ok(frame) = Frame::new(&state.view, move || {
                            if let Some(state) =
                                weak.upgrade().filter(|state| state.epoch.get() == epoch)
                            {
                                state.frame.borrow_mut().take();
                                (state.callback)();
                            }
                        }) {
                            state.frame.replace(Some(frame));
                        }
                    }
                });
                if let Ok(timer) = timer {
                    state.timer.replace(Some(timer));
                }
            }
        })?;
        self.frame.replace(Some(frame));
        Ok(())
    }
}
