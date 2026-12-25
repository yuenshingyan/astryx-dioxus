use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Number, Object, Reflect};
use web_sys::{
    Document, Element as DomElement, Event as DomEvent, EventTarget, FocusOptions, Window,
};

use crate::utils::scrolling_ancestor::scrolling_ancestor;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = DomElement, js_name = Element)]
    type PositionedElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &PositionedElement) -> Bounds;

    #[wasm_bindgen(method, getter, structural, js_name = scrollTop)]
    fn scroll_top(this: &PositionedElement) -> f64;

    #[wasm_bindgen(method, structural, catch)]
    fn focus(this: &PositionedElement, options: &FocusOptions) -> Result<(), JsValue>;

    type Bounds;

    #[wasm_bindgen(method, getter, structural)]
    fn top(this: &Bounds) -> f64;

    #[wasm_bindgen(extends = EventTarget, js_name = EventTarget)]
    type NativeTarget;

    #[wasm_bindgen(method, structural, js_name = scrollTo)]
    fn scroll_to(this: &NativeTarget, options: &Object);

    #[wasm_bindgen(method, structural, catch)]
    fn closest(this: &NativeTarget, selector: &str) -> Result<Option<DomElement>, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = addEventListener)]
    fn listen(
        this: &NativeTarget,
        name: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(extends = Window, js_name = Window)]
    type HistoryWindow;

    #[wasm_bindgen(method, getter, structural)]
    fn history(this: &HistoryWindow) -> History;

    type History;

    #[wasm_bindgen(method, structural, catch, js_name = pushState)]
    fn push_state(this: &History, data: &JsValue, title: &str, url: &str) -> Result<(), JsValue>;
}

pub(super) struct Dom {
    pub outline: DomElement,
    pub document: Document,
    pub view: Window,
    viewport_scroller: DomElement,
}

impl Dom {
    pub fn new(outline: DomElement) -> Option<Self> {
        let document = outline.owner_document()?;
        let view = document.default_view()?;
        let viewport_scroller = document
            .scrolling_element()
            .or_else(|| document.document_element())?;
        Some(Self {
            outline,
            document,
            view,
            viewport_scroller,
        })
    }

    pub fn scroll_port(&self, explicit: Option<&DomElement>) -> ScrollPort {
        let Some(explicit) = explicit.filter(|element| element.is_connected()) else {
            return scrolling_ancestor(&self.outline, &self.viewport_scroller)
                .map_or(ScrollPort::Viewport, ScrollPort::Pane);
        };
        if explicit == &self.viewport_scroller {
            ScrollPort::Viewport
        } else {
            ScrollPort::Pane(explicit.clone())
        }
    }

    pub fn focus_heading(&self, heading: &DomElement) {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let focusable = heading.unchecked_ref::<PositionedElement>();
        let _ = focusable.focus(&options);
        if self.document.active_element().as_ref() != Some(heading)
            && !heading.has_attribute("tabindex")
        {
            let _ = heading.set_attribute("tabindex", "-1");
            let _ = focusable.focus(&options);
        }
    }

    pub fn push_fragment(&self, hash: &str) {
        let _ = self
            .view
            .unchecked_ref::<HistoryWindow>()
            .history()
            .push_state(&JsValue::NULL, "", hash);
    }

    pub fn prefers_reduced_motion(&self) -> bool {
        self.view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|query| query.matches())
    }
}

pub(super) enum ScrollPort {
    Viewport,
    Pane(DomElement),
}

impl ScrollPort {
    pub fn scroller<'a>(&'a self, dom: &'a Dom) -> &'a DomElement {
        match self {
            Self::Viewport => &dom.viewport_scroller,
            Self::Pane(pane) => pane,
        }
    }

    pub fn target<'a>(&'a self, dom: &'a Dom) -> &'a EventTarget {
        match self {
            Self::Viewport => dom.view.as_ref(),
            Self::Pane(pane) => pane.as_ref(),
        }
    }

    pub fn end_target<'a>(&'a self, dom: &'a Dom) -> &'a EventTarget {
        match self {
            Self::Viewport => dom.document.as_ref(),
            Self::Pane(pane) => pane.as_ref(),
        }
    }

    pub fn contains(&self, heading: &DomElement) -> bool {
        match self {
            Self::Viewport => true,
            Self::Pane(pane) => pane.contains(Some(heading.as_ref())),
        }
    }

    pub fn range(&self, dom: &Dom) -> f64 {
        let height = match self {
            Self::Viewport => dom
                .view
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or_default(),
            Self::Pane(pane) => f64::from(pane.client_height()),
        };
        (f64::from(self.scroller(dom).scroll_height()) - height).max(0.0)
    }

    pub fn landing_line(&self, dom: &Dom, heading: &DomElement, offset: f64) -> f64 {
        let root_top = match self {
            Self::Viewport => 0.0,
            Self::Pane(pane) => bounds_top(pane) + f64::from(pane.client_top()),
        };
        let margin = dom
            .view
            .get_computed_style(heading)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("scroll-margin-top").ok())
            .map_or(0.0, |value| Number::parse_float(&value));
        root_top + offset + if margin.is_finite() { margin } else { 0.0 }
    }

    pub fn scroll_to(&self, dom: &Dom, top: f64, behavior: ScrollBehavior) {
        let options = Object::new();
        let _ = Reflect::set(&options, &"top".into(), &JsValue::from_f64(top));
        let _ = Reflect::set(&options, &"behavior".into(), &behavior.as_str().into());
        self.target(dom)
            .unchecked_ref::<NativeTarget>()
            .scroll_to(&options);
    }
}

pub(super) enum ScrollBehavior {
    Instant,
    Smooth,
}

impl ScrollBehavior {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Instant => "instant",
            Self::Smooth => "smooth",
        }
    }
}

pub(super) fn bounds_top(element: &DomElement) -> f64 {
    element.unchecked_ref::<PositionedElement>().bounds().top()
}

pub(super) fn scroll_top(element: &DomElement) -> f64 {
    element.unchecked_ref::<PositionedElement>().scroll_top()
}

pub(super) fn closest_link(event: &DomEvent) -> Option<DomElement> {
    event
        .target()?
        .unchecked_ref::<NativeTarget>()
        .closest("a[data-astryx-outline-id]")
        .ok()?
}

pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(DomEvent)>,
}

impl Listener {
    pub fn new(
        target: &EventTarget,
        name: &'static str,
        is_passive: bool,
        callback: impl Fn(DomEvent) + 'static,
    ) -> Option<Self> {
        let options = Object::new();
        let _ = Reflect::set(&options, &"passive".into(), &JsValue::from_bool(is_passive));
        let callback = Closure::<dyn Fn(DomEvent)>::new(callback);
        target
            .unchecked_ref::<NativeTarget>()
            .listen(name, callback.as_ref().unchecked_ref(), &options)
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
        let _ = self
            .target
            .remove_event_listener_with_callback(self.name, self.callback.as_ref().unchecked_ref());
    }
}

pub(super) struct Timeout {
    view: Window,
    handle: i32,
    _callback: Closure<dyn Fn()>,
}

impl Timeout {
    pub fn new(view: &Window, delay: i32, callback: impl Fn() + 'static) -> Option<Self> {
        let callback = Closure::<dyn Fn()>::new(callback);
        let handle = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay,
            )
            .ok()?;
        Some(Self {
            view: view.clone(),
            handle,
            _callback: callback,
        })
    }
}

impl Drop for Timeout {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.handle);
    }
}
