use std::cell::RefCell;
use std::collections::HashMap;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen, throw_val};
use web_sys::js_sys::{Array, Function, JsString, Object, Reflect, RegExp};
use web_sys::{Element as DomElement, Event as DomEvent, FocusOptions, HtmlInputElement};

use super::number_parser::NumberSymbols;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Intl, js_name = NumberFormat)]
    type NumberFormat;

    #[wasm_bindgen(constructor, catch, js_namespace = Intl, js_class = NumberFormat)]
    fn new(locale: &str) -> Result<NumberFormat, JsValue>;

    #[wasm_bindgen(method, catch, js_name = formatToParts)]
    fn parts(this: &NumberFormat, sample: f64) -> Result<Array, JsValue>;

    #[wasm_bindgen(extends = HtmlInputElement, js_name = HTMLInputElement)]
    type WheelTarget;

    // Use the options overload without requiring another web-sys feature.
    #[wasm_bindgen(method, catch, structural, js_name = addEventListener)]
    fn add_wheel_listener(
        this: &WheelTarget,
        name: &str,
        callback: &Function,
        options: &Object,
    ) -> Result<(), JsValue>;
}

thread_local! {
    static SYMBOLS_BY_LOCALE: RefCell<HashMap<String, NumberSymbols>> = RefCell::new(HashMap::new());
}

fn property(object: &JsValue, key: &str) -> JsValue {
    Reflect::get(object, &JsValue::from_str(key)).unwrap_or_else(|error| throw_val(error))
}

fn nfkc(text: &str) -> String {
    String::from(JsString::from(text).normalize("NFKC"))
}

pub(super) fn normalize_number_text(text: &str) -> String {
    let digit = RegExp::new(r"\p{Nd}", "u");
    let currency = RegExp::new(r"\p{Sc}", "u");
    let mut buffer = [0; 4];
    nfkc(text)
        .chars()
        .map(|ch| {
            if ch.is_ascii() {
                return ch;
            }
            if digit.test(ch.encode_utf8(&mut buffer)) {
                let code = u32::from(ch);
                let mut zero = code;
                // Adjacent Nd blocks contain complete ten-digit alphabets.
                while char::from_u32(zero - 1)
                    .is_some_and(|prior| digit.test(prior.encode_utf8(&mut buffer)))
                {
                    zero -= 1;
                }
                char::from(b'0' + ((code - zero) % 10) as u8)
            } else if currency.test(ch.encode_utf8(&mut buffer)) {
                '$'
            } else {
                ch
            }
        })
        .collect()
}

pub(super) fn input_element(event: &MountedEvent) -> Option<HtmlInputElement> {
    event
        .data()
        .downcast::<DomElement>()?
        .dyn_ref::<HtmlInputElement>()
        .cloned()
}

pub(super) fn symbols(locale: &str) -> Option<NumberSymbols> {
    if let Some(cached) = SYMBOLS_BY_LOCALE.with_borrow(|cache| cache.get(locale).copied()) {
        return Some(cached);
    }
    let format = NumberFormat::new(locale)
        .or_else(|_| NumberFormat::new("en"))
        .unwrap_or_else(|error| throw_val(error));
    let parts = format
        .parts(11_111_111_111.1)
        .unwrap_or_else(|error| throw_val(error));
    let mut group = None;
    let mut decimal = None;
    let mut widths = Vec::new();
    for part in parts.iter() {
        match property(&part, "type").as_string().as_deref() {
            Some("group") if group.is_none() => group = property(&part, "value").as_string(),
            Some("decimal") if decimal.is_none() => decimal = property(&part, "value").as_string(),
            Some("integer") => widths.push(property(&part, "value").as_string()?.chars().count()),
            _ => {}
        }
    }
    let (primary, secondary) = match widths.as_slice() {
        [.., secondary, primary] => (*primary, *secondary),
        _ => (3, 3),
    };
    let result = NumberSymbols {
        group: nfkc(group.as_deref().unwrap_or(",")).chars().next()?,
        decimal: decimal.as_deref().unwrap_or(".").chars().next()?,
        primary,
        secondary,
    };
    SYMBOLS_BY_LOCALE.with_borrow_mut(|cache| {
        cache.insert(locale.to_owned(), result);
    });
    Some(result)
}

pub(super) fn focus(input: &HtmlInputElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = input.focus_with_options(&options);
}

pub(super) struct WheelListener {
    input: HtmlInputElement,
    listener: Closure<dyn Fn(DomEvent)>,
}

impl WheelListener {
    pub(super) fn new(input: HtmlInputElement, step: Callback<f64>) -> Self {
        let target = input.clone();
        let listener = Closure::new(move |event: DomEvent| {
            let target_value: &JsValue = target.as_ref();
            if !property(target.get_root_node().as_ref(), "activeElement").eq(target_value)
                || target.disabled()
                || target.read_only()
                || !event.cancelable()
                || property(event.as_ref(), "deltaY").is_falsy()
                || ["altKey", "ctrlKey", "metaKey", "shiftKey"]
                    .iter()
                    .any(|key| property(event.as_ref(), key).is_truthy())
            {
                return;
            }
            event.prevent_default();
            event.stop_propagation();
            let is_upward = property(event.as_ref(), "deltaY").lt(&JsValue::from_f64(0.0));
            step.call(if is_upward { 1.0 } else { -1.0 });
        });
        let options = Object::new();
        Reflect::set(&options, &JsValue::from_str("passive"), &JsValue::FALSE)
            .unwrap_or_else(|error| throw_val(error));
        input
            .unchecked_ref::<WheelTarget>()
            .add_wheel_listener("wheel", listener.as_ref().unchecked_ref(), &options)
            .unwrap_or_else(|error| throw_val(error));
        Self { input, listener }
    }
}

impl Drop for WheelListener {
    fn drop(&mut self) {
        self.input
            .remove_event_listener_with_callback("wheel", self.listener.as_ref().unchecked_ref())
            .unwrap_or_else(|error| throw_val(error));
    }
}
