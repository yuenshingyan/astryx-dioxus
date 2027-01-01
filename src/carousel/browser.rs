use std::cell::RefCell;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Number, Object, Reflect};
use web_sys::{
    Element as DomElement, Event as DomEvent, EventTarget, FocusOptions, HtmlElement, MouseEvent,
    Window,
};

use super::handle::CarouselHandle;
use crate::use_snap_paging_hook::browser::SnapPagingController;
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

const EDGE_TOLERANCE: f64 = 1.0;
const SCROLLER: &str = ":scope > .astryx-carousel__scroller";
const BUTTONS: &str = ":scope > [data-carousel-step]";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &MutationObserver,
        target: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = DomElement, js_name = Element)]
    type ScrollElement;

    #[wasm_bindgen(method, getter, structural, js_name = scrollLeft)]
    fn scroll_left(this: &ScrollElement) -> f64;

    #[wasm_bindgen(method, structural, js_name = scrollBy)]
    fn scroll_by(this: &ScrollElement, options: &Object);

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &ScrollElement) -> Bounds;

    type Bounds;

    #[wasm_bindgen(method, getter, structural)]
    fn left(this: &Bounds) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn right(this: &Bounds) -> f64;

    #[wasm_bindgen(extends = MouseEvent, js_name = WheelEvent)]
    type WheelEvent;

    #[wasm_bindgen(method, getter, structural, js_name = deltaX)]
    fn delta_x(this: &WheelEvent) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = deltaY)]
    fn delta_y(this: &WheelEvent) -> f64;

    #[wasm_bindgen(extends = EventTarget, js_name = EventTarget)]
    type ListeningTarget;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn listen(
        this: &ListeningTarget,
        event: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

pub(super) fn use_mount(
    has_paging: bool,
    on_ready: Option<Callback<CarouselHandle>>,
) -> impl Fn(MountedEvent) {
    let owner = use_hook(|| Rc::new(RefCell::new(None::<Rc<Controller>>)));
    let cleanup = Rc::clone(&owner);
    use_drop(move || {
        let old = cleanup.borrow_mut().take();
        drop(old);
    });
    move |event| {
        let old = owner.borrow_mut().take();
        drop(old);
        let Some(controller) = event
            .data()
            .downcast::<DomElement>()
            .cloned()
            .and_then(|root| Controller::attach(root, has_paging))
        else {
            return;
        };
        *owner.borrow_mut() = Some(Rc::clone(&controller));
        if let Some(on_ready) = on_ready {
            on_ready.call(CarouselHandle::new(&controller));
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Direction {
    Previous,
    Next,
}

impl Direction {
    fn sign(self) -> f64 {
        match self {
            Self::Previous => -1.0,
            Self::Next => 1.0,
        }
    }

    fn button(button: &DomElement) -> Self {
        if button.get_attribute("data-carousel-step").as_deref() == Some("previous") {
            Self::Previous
        } else {
            Self::Next
        }
    }
}

struct Edges {
    has_overflow: bool,
    can_start: bool,
    can_end: bool,
    can_wrap: bool,
}

impl Edges {
    fn can_move(&self, direction: Direction) -> bool {
        match direction {
            Direction::Previous => self.can_start,
            Direction::Next => self.can_end,
        }
    }

    fn can_navigate(&self, direction: Direction) -> bool {
        self.can_wrap || self.can_move(direction)
    }
}

pub(super) struct Controller {
    root: DomElement,
    scroller: HtmlElement,
    view: Window,
    resize: Option<ResizeObservation>,
    _mutations: Option<MutationObservation>,
    _scroll: Option<Listener>,
    _click: Option<Listener>,
    wheel: RefCell<Option<Listener>>,
    _paging: Option<SnapPagingController>,
}

impl Controller {
    fn attach(root: DomElement, has_paging: bool) -> Option<Rc<Self>> {
        let scroller: HtmlElement = root.query_selector(SCROLLER).ok()??.dyn_into().ok()?;
        let view = root.owner_document()?.default_view()?;
        let controller = Rc::new_cyclic(|owner: &Weak<Self>| {
            let weak = owner.clone();
            let resize = ResizeObservation::new(&view, move |_| {
                if let Some(owner) = weak.upgrade() {
                    owner.update();
                }
            });
            let weak = owner.clone();
            let mutations = MutationObservation::new(&view, &root, &scroller, move || {
                if let Some(owner) = weak.upgrade() {
                    owner.observe_sizes();
                }
            });
            let weak = owner.clone();
            let scroll = Listener::new(scroller.as_ref(), "scroll", true, move |_| {
                if let Some(owner) = weak.upgrade() {
                    owner.update();
                }
            });
            let weak = owner.clone();
            let click = Listener::new(root.as_ref(), "click", false, move |event| {
                if let Some(owner) = weak.upgrade() {
                    owner.click(&event);
                }
            });
            let paging = has_paging
                .then(|| SnapPagingController::attach(scroller.clone()))
                .flatten();
            Self {
                root,
                scroller,
                view,
                resize,
                _mutations: mutations,
                _scroll: scroll,
                _click: click,
                wheel: RefCell::new(None),
                _paging: paging,
            }
        });
        controller.observe_sizes();
        Some(controller)
    }

    pub(super) fn is_connected(&self) -> bool {
        self.root.is_connected()
    }

    fn writing_sign(&self) -> f64 {
        if self.style_property("direction").as_deref() == Some("rtl") {
            -1.0
        } else {
            1.0
        }
    }

    fn style_property(&self, name: &str) -> Option<String> {
        self.view
            .get_computed_style(&self.scroller)
            .ok()??
            .get_property_value(name)
            .ok()
    }

    fn edges(&self, sign: f64) -> Edges {
        let max = f64::from(self.scroller.scroll_width() - self.scroller.client_width());
        let position =
            (sign * self.scroller.unchecked_ref::<ScrollElement>().scroll_left()).max(0.0);
        let has_overflow = max > EDGE_TOLERANCE;
        Edges {
            has_overflow,
            can_start: has_overflow && position > EDGE_TOLERANCE,
            can_end: has_overflow && position < max - EDGE_TOLERANCE,
            can_wrap: has_overflow && self.scroller.has_attribute("data-loop"),
        }
    }

    fn observe_sizes(self: &Rc<Self>) {
        if let Some(resize) = &self.resize {
            resize.disconnect();
            resize.observe(&self.scroller, ResizeBox::Content);
            for slide in children(&self.scroller) {
                resize.observe(&slide, ResizeBox::Content);
            }
        }
        self.update();
    }

    fn update(self: &Rc<Self>) {
        let edges = self.edges(self.writing_sign());
        self.sync_wheel(edges.has_overflow);
        let tab_index = if edges.has_overflow { 0 } else { -1 };
        if self.scroller.tab_index() != tab_index {
            self.scroller.set_tab_index(tab_index);
        }
        for (attribute, direction) in [
            ("data-overflow-start", Direction::Previous),
            ("data-overflow-end", Direction::Next),
        ] {
            let can_scroll = edges.can_navigate(direction);
            if self.scroller.has_attribute(attribute) != can_scroll {
                let _ = self
                    .scroller
                    .toggle_attribute_with_force(attribute, can_scroll);
            }
        }
        let Ok(buttons) = self.root.query_selector_all(BUTTONS) else {
            return;
        };
        for index in 0..buttons.length() {
            let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<HtmlElement>().ok())
            else {
                continue;
            };
            let should_hide = !edges.can_navigate(Direction::button(&button));
            if should_hide
                && button
                    .owner_document()
                    .and_then(|document| document.active_element())
                    .is_some_and(|active| active.is_same_node(Some(&button)))
            {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = self.scroller.focus_with_options(&options);
            }
            if button.hidden() != should_hide {
                button.set_hidden(should_hide);
            }
        }
    }

    fn sync_wheel(self: &Rc<Self>, has_overflow: bool) {
        let mut wheel = self.wheel.borrow_mut();
        if !has_overflow {
            *wheel = None;
        } else if wheel.is_none() {
            let weak = Rc::downgrade(self);
            *wheel = Listener::new(self.scroller.as_ref(), "wheel", false, move |event| {
                let Some(owner) = weak.upgrade() else { return };
                let wheel: &WheelEvent = event.unchecked_ref();
                if event.default_prevented() || !wheel.shift_key() {
                    return;
                }
                let dy = wheel.delta_y();
                if dy == 0.0 || wheel.delta_x() != 0.0 {
                    return;
                }
                // The delta is physical in either writing direction, even at the edge.
                event.prevent_default();
                owner.scroll_by(dy, "auto");
            });
        }
    }

    fn click(&self, event: &DomEvent) {
        let Some(button) = event
            .target()
            .and_then(|target| target.dyn_into::<DomElement>().ok())
            .and_then(|target| target.closest("[data-carousel-step]").ok().flatten())
            .and_then(|button| button.dyn_into::<HtmlElement>().ok())
        else {
            return;
        };
        if button.parent_element().as_ref() == Some(&self.root) && !button.hidden() {
            self.step(Direction::button(&button));
        }
    }

    pub(super) fn can_scroll(&self, direction: Direction) -> bool {
        self.edges(self.writing_sign()).can_navigate(direction)
    }

    pub(super) fn step(&self, direction: Direction) {
        let writing_sign = self.writing_sign();
        let edges = self.edges(writing_sign);
        if !edges.has_overflow {
            return;
        }
        let sign = direction.sign() * writing_sign;
        let left = if edges.can_wrap && !edges.can_move(direction) {
            // Overshoot the other edge and let the browser clamp in either direction.
            -sign * f64::from(self.scroller.scroll_width())
        } else {
            let width = self
                .scroller
                .first_element_child()
                .and_then(|slide| slide.dyn_into::<HtmlElement>().ok())
                .map_or(0.0, |slide| f64::from(slide.offset_width()));
            let viewport = f64::from(self.scroller.client_width());
            sign * (viewport - width * 0.5).max(width)
        };
        self.scroll_by(left, self.motion());
    }

    pub(super) fn scroll_to(&self, index: usize) {
        let Some(slide) = children(&self.scroller)
            .take(index.saturating_add(1))
            .last()
        else {
            return;
        };
        let padding = self
            .style_property("padding-inline-start")
            .map_or(0.0, |value| parsed_px(&value));
        let viewport = self.scroller.unchecked_ref::<ScrollElement>().bounds();
        let item = slide.unchecked_ref::<ScrollElement>().bounds();
        let left = if self.writing_sign() < 0.0 {
            item.right() - viewport.right() + padding
        } else {
            item.left() - viewport.left() - padding
        };
        // Unlike scrollIntoView, this leaves ancestors at their current positions.
        self.scroll_by(left, self.motion());
    }

    fn motion(&self) -> &'static str {
        if self
            .view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|query| query.matches())
        {
            "instant"
        } else {
            "smooth"
        }
    }

    fn scroll_by(&self, left: f64, behavior: &str) {
        let options = Object::new();
        let _ = Reflect::set(&options, &"left".into(), &left.into());
        let _ = Reflect::set(&options, &"behavior".into(), &behavior.into());
        self.scroller
            .unchecked_ref::<ScrollElement>()
            .scroll_by(&options);
    }
}

fn parsed_px(value: &str) -> f64 {
    let number = Number::parse_float(value);
    if number.is_finite() { number } else { 0.0 }
}

fn children(parent: &DomElement) -> impl Iterator<Item = DomElement> + use<> {
    std::iter::successors(
        parent.first_element_child(),
        DomElement::next_element_sibling,
    )
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(DomEvent)>,
}

impl Listener {
    fn new(
        target: &EventTarget,
        name: &'static str,
        is_passive: bool,
        handler: impl Fn(DomEvent) + 'static,
    ) -> Option<Self> {
        let callback = Closure::<dyn Fn(DomEvent)>::own_aborting(handler);
        let options = Object::new();
        Reflect::set(&options, &"passive".into(), &is_passive.into()).ok()?;
        target
            .unchecked_ref::<ListeningTarget>()
            .listen(name, callback.as_js_value().unchecked_ref(), &options)
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
        );
    }
}

struct MutationObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl MutationObservation {
    fn new(
        view: &Window,
        root: &DomElement,
        scroller: &DomElement,
        on_mutation: impl Fn() + 'static,
    ) -> Option<Self> {
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::<dyn Fn()>::own_aborting(on_mutation);
        let observation = Self {
            observer: Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
                .ok()?
                .unchecked_into(),
            _callback: callback,
        };
        for (element, name) in [(scroller, "data-loop"), (root, "style")] {
            let options = Object::new();
            let filter = Array::of1(&name.into());
            Reflect::set(&options, &"childList".into(), &JsValue::TRUE).ok()?;
            Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
            observation.observer.observe(element, &options).ok()?;
        }
        Some(observation)
    }
}

impl Drop for MutationObservation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
