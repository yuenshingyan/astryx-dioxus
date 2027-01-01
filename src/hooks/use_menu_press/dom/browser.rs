use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Array, Date, Function, Object, Reflect};
use web_sys::{
    Document, Element, Event, EventTarget, FocusOptions, HtmlElement, MouseEventInit, Node,
    PointerEvent, Window,
};

pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    is_capture: bool,
    callback: Closure<dyn Fn(Event)>,
}

impl Listener {
    pub(super) fn bind(
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        callback: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback: Closure<dyn Fn(Event)> = Closure::own_assert_unwind_safe(callback);
        let function = callback.as_js_value().unchecked_ref();
        target
            .add_event_listener_with_callback_and_bool(name, function, is_capture)
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            is_capture,
            callback,
        })
    }

    pub(super) fn bind_passive(
        target: &EventTarget,
        name: &'static str,
        is_passive: bool,
        is_once: bool,
        callback: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback: Closure<dyn Fn(Event)> = Closure::own_assert_unwind_safe(callback);
        // Use the native options dictionary: browsers default document-level touch
        // listeners to passive when a boolean capture argument is supplied instead.
        let options = Object::new();
        for (name, value) in [
            ("capture", true),
            ("passive", is_passive),
            ("once", is_once),
        ] {
            Reflect::set(
                &options,
                &JsValue::from_str(name),
                &JsValue::from_bool(value),
            )
            .ok()?;
        }
        method(target.as_ref(), "addEventListener")?
            .call3(
                target.as_ref(),
                &JsValue::from_str(name),
                callback.as_js_value(),
                &options,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            is_capture: true,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_js_value().unchecked_ref(),
            self.is_capture,
        );
    }
}

pub(super) struct Timer {
    view: Window,
    id: i32,
    is_repeating: bool,
    _callback: Closure<dyn Fn()>,
}

impl Timer {
    pub(super) fn start(
        view: &Window,
        delay_ms: i32,
        is_repeating: bool,
        callback: impl Fn() + 'static,
    ) -> Option<Self> {
        let callback: Closure<dyn Fn()> = Closure::own_assert_unwind_safe(callback);
        let function = callback.as_js_value().unchecked_ref();
        let id = if is_repeating {
            view.set_interval_with_callback_and_timeout_and_arguments_0(function, delay_ms)
        } else {
            view.set_timeout_with_callback_and_timeout_and_arguments_0(function, delay_ms)
        }
        .ok()?;
        Some(Self {
            view: view.clone(),
            id,
            is_repeating,
            _callback: callback,
        })
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if self.is_repeating {
            self.view.clear_interval_with_handle(self.id);
        } else {
            self.view.clear_timeout_with_handle(self.id);
        }
    }
}

fn property(object: &JsValue, name: &str) -> Option<JsValue> {
    let value = Reflect::get(object, &JsValue::from_str(name)).ok()?;
    (!value.is_null_or_undefined()).then_some(value)
}

fn method(object: &JsValue, name: &str) -> Option<Function> {
    property(object, name)?.dyn_into().ok()
}

pub(super) fn clock(view: &Window) -> f64 {
    property(view.as_ref(), "performance")
        .and_then(|performance| {
            method(&performance, "now")?
                .call0(&performance)
                .ok()?
                .as_f64()
        })
        .unwrap_or_else(Date::now)
}

pub(super) struct Touches(JsValue);

impl Touches {
    pub(super) fn changed(event: &Event) -> Option<Self> {
        property(event.as_ref(), "changedTouches").map(Self)
    }

    pub(super) fn active(event: &Event) -> Option<Self> {
        property(event.as_ref(), "touches").map(Self)
    }

    pub(super) fn len(&self) -> u32 {
        property(&self.0, "length")
            .and_then(|value| value.as_f64())
            .unwrap_or_default() as u32
    }

    pub(super) fn id(&self, index: u32) -> Option<i32> {
        let touch = Reflect::get(&self.0, &JsValue::from(index)).ok()?;
        property(&touch, "identifier")?.as_f64().map(|id| id as i32)
    }

    pub(super) fn has_id(&self, id: i32) -> bool {
        (0..self.len()).any(|index| self.id(index) == Some(id))
    }
}

pub(super) fn is_in_scroll_view(source: &Element, doc: &Document, view: &Window) -> bool {
    let mut ancestor = Some(source.clone());
    let mut pans_x = true;
    let mut pans_y = true;
    let root = doc.document_element();
    let scrolling = doc.scrolling_element();
    while let Some(node) = ancestor {
        let Some(style) = view.get_computed_style(&node).ok().flatten() else {
            return false;
        };
        let read = |name| style.get_property_value(name).unwrap_or_default();
        let action = read("touch-action");
        let pans_both =
            action.is_empty() || action.contains("auto") || action.contains("manipulation");
        pans_x &= pans_both
            || ["pan-x", "pan-left", "pan-right"]
                .iter()
                .any(|pan| action.contains(pan));
        pans_y &= pans_both
            || ["pan-y", "pan-up", "pan-down"]
                .iter()
                .any(|pan| action.contains(pan));
        let overflows_x = |el: &Element| el.scroll_width() - el.client_width() > 1;
        let overflows_y = |el: &Element| el.scroll_height() - el.client_height() > 1;
        if root.as_ref() == Some(&node) || scrolling.as_ref() == Some(&node) {
            let scroll = scrolling.as_ref().unwrap_or(&node);
            let body = doc
                .body()
                .and_then(|body| view.get_computed_style(&body).ok().flatten());
            let allows = |axis| {
                !matches!(read(axis).as_str(), "hidden" | "clip")
                    && !matches!(
                        body.as_ref()
                            .and_then(|style| style.get_property_value(axis).ok())
                            .as_deref(),
                        Some("hidden" | "clip")
                    )
            };
            return (pans_x && allows("overflow-x") && overflows_x(scroll))
                || (pans_y && allows("overflow-y") && overflows_y(scroll));
        }
        let is_scrollable = |axis| matches!(read(axis).as_str(), "auto" | "scroll" | "overlay");
        if (pans_x && is_scrollable("overflow-x") && overflows_x(&node))
            || (pans_y && is_scrollable("overflow-y") && overflows_y(&node))
        {
            return true;
        }
        if read("position") == "fixed" {
            return false;
        }
        ancestor = property(node.as_ref(), "assignedSlot")
            .map(JsCast::unchecked_into)
            .or_else(|| node.parent_element())
            .or_else(|| {
                property(node.get_root_node().as_ref(), "host").map(JsCast::unchecked_into)
            });
    }
    false
}

pub(super) fn click_detail(event: &Event) -> Option<i32> {
    property(event.as_ref(), "detail")?
        .as_f64()
        .map(|detail| detail as i32)
}

pub(super) fn pointer_event(event: Event) -> Option<PointerEvent> {
    // Native events can arrive from the mounted element's realm rather than
    // the realm the Wasm module was instantiated in.
    property(event.as_ref(), "pointerId")?.as_f64()?;
    Some(event.unchecked_into())
}

pub(super) fn client_position(event: &PointerEvent) -> (f64, f64) {
    let read = |name, fallback| {
        property(event.as_ref(), name)
            .and_then(|value| value.as_f64())
            .unwrap_or(f64::from(fallback))
    };
    (
        read("clientX", event.client_x()),
        read("clientY", event.client_y()),
    )
}

pub(super) fn target_node(event: &Event) -> Option<Node> {
    let target = event.target()?;
    property(target.as_ref(), "nodeType")?.as_f64()?;
    Some(target.unchecked_into())
}

pub(super) fn hit_element(
    doc: &Document,
    menu: Option<&Element>,
    x: f64,
    y: f64,
) -> Option<Element> {
    let tree = menu.map(|menu| menu.get_root_node());
    let (scope, hit_test) = tree
        .as_ref()
        .and_then(|tree| {
            let scope = tree.as_ref();
            method(scope, "elementFromPoint").map(|hit_test| (scope, hit_test))
        })
        .or_else(|| {
            let scope = doc.as_ref();
            method(scope, "elementFromPoint").map(|hit_test| (scope, hit_test))
        })?;
    let hit = hit_test
        .call2(scope, &JsValue::from_f64(x), &JsValue::from_f64(y))
        .ok()?;
    (!hit.is_null_or_undefined()).then(|| hit.unchecked_into())
}

pub(super) fn html_element(element: Element, doc: &Document) -> Option<HtmlElement> {
    let view = doc.default_view()?;
    let constructor = property(view.as_ref(), "HTMLElement")?;
    let prototype: Object = property(&constructor, "prototype")?.unchecked_into();
    prototype
        .is_prototype_of(element.as_ref())
        .then(|| element.unchecked_into())
}

pub(super) fn focus_target(menu: Option<&Element>, row: Option<&HtmlElement>) {
    const FOCUSABLE: &str = "[tabindex],a[href],button,input,select,textarea,[contenteditable]";
    let target = if let Some(row) = row {
        if row.matches(FOCUSABLE).unwrap_or(false) {
            Some(row.clone().into())
        } else {
            row.query_selector(FOCUSABLE).ok().flatten()
        }
    } else {
        menu.cloned()
    };
    if let Some(target) = target {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        options.set_focus_visible(false);
        // Use the target's native methods even on focusable SVG descendants.
        if target.matches(":focus-visible").unwrap_or(false)
            && let Some(blur) = method(target.as_ref(), "blur")
        {
            let _ = blur.call0(target.as_ref());
        }
        if let Some(focus) = method(target.as_ref(), "focus") {
            let _ = focus.call1(target.as_ref(), options.as_ref());
        }
    }
}

pub(super) fn click_row(row: &HtmlElement, release: &PointerEvent) -> Option<()> {
    let init = MouseEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_composed(true);
    init.set_detail(0);
    init.set_button(release.button());
    for name in ["clientX", "clientY", "screenX", "screenY"] {
        let key = JsValue::from_str(name);
        let value = Reflect::get(release.as_ref(), &key).ok()?;
        Reflect::set(init.as_ref(), &key, &value).ok()?;
    }
    init.set_ctrl_key(release.ctrl_key());
    init.set_shift_key(release.shift_key());
    init.set_alt_key(release.alt_key());
    init.set_meta_key(release.meta_key());
    let view = row.owner_document()?.default_view()?;
    let constructor = method(view.as_ref(), "MouseEvent")?;
    let args = Array::of2(&JsValue::from_str("click"), init.as_ref());
    let click: Event = Reflect::construct(&constructor, &args)
        .ok()?
        .unchecked_into();
    row.dispatch_event(&click).ok()?;
    Some(())
}

pub(super) fn vertical_rect(element: &Element) -> Option<(f64, f64, f64)> {
    let rect = method(element.as_ref(), "getBoundingClientRect")?
        .call0(element.as_ref())
        .ok()?;
    Some((
        property(&rect, "top")?.as_f64()?,
        property(&rect, "bottom")?.as_f64()?,
        property(&rect, "height")?.as_f64()?,
    ))
}

pub(super) fn scroll_step(element: &Element, delta: f64) -> Option<bool> {
    // The typed stable Element API truncates fractional scroll positions.
    let before = property(element.as_ref(), "scrollTop")?.as_f64()?;
    Reflect::set(
        element.as_ref(),
        &JsValue::from_str("scrollTop"),
        &JsValue::from_f64(before + delta),
    )
    .ok()?;
    Some(property(element.as_ref(), "scrollTop")?.as_f64()? != before)
}
