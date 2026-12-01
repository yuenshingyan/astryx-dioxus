use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, FocusOptions, HtmlInputElement};

use super::number_parser::NumberSymbols;

#[wasm_bindgen(inline_js = r#"
const symbolsByLocale = new Map();
export function numberInputSymbols(locale) {
  if (symbolsByLocale.has(locale)) return symbolsByLocale.get(locale);
  let format;
  try { format = new Intl.NumberFormat(locale); }
  catch { format = new Intl.NumberFormat('en'); }
  const parts = format.formatToParts(11111111111.1);
  const group = parts.find(part => part.type === 'group')?.value ?? ',';
  const decimal = parts.find(part => part.type === 'decimal')?.value ?? '.';
  const widths = parts.filter(part => part.type === 'integer').map(part => [...part.value].length);
  const symbols = `${group.normalize('NFKC')}\n${decimal}\n${widths.length > 1 ? widths.at(-1) : 3}\n${widths.length > 1 ? widths.at(-2) : 3}`;
  symbolsByLocale.set(locale, symbols);
  return symbols;
}
export function numberInputNormalize(text) {
  // Adjacent Nd blocks contain a whole number of ten-digit alphabets.
  const digit = /\p{Nd}/u;
  return text.normalize('NFKC').replace(/\p{Nd}/gu, ch => {
    const code = ch.codePointAt(0);
    let zero = code;
    while (digit.test(String.fromCodePoint(zero - 1))) --zero;
    return String((code - zero) % 10);
  }).replace(/\p{Sc}/gu, '$');
}
export function numberInputListen(input, step) {
  const onWheel = event => {
    if (input.getRootNode().activeElement !== input || input.disabled || input.readOnly ||
        !event.cancelable || !event.deltaY || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    event.stopPropagation();
    step(event.deltaY < 0 ? 1 : -1);
  };
  input.addEventListener('wheel', onWheel, {passive: false});
  return onWheel;
}
export function numberInputUnlisten(input, onWheel) {
  input.removeEventListener('wheel', onWheel);
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = numberInputSymbols)]
    fn number_symbols(locale: &str) -> String;
    #[wasm_bindgen(js_name = numberInputNormalize)]
    pub(super) fn normalize_number_text(text: &str) -> String;
    #[wasm_bindgen(js_name = numberInputListen)]
    fn listen(input: &HtmlInputElement, step: &Closure<dyn FnMut(f64)>) -> JsValue;
    #[wasm_bindgen(js_name = numberInputUnlisten)]
    fn unlisten(input: &HtmlInputElement, listener: &JsValue);
}

pub(super) fn input_element(event: &MountedEvent) -> Option<HtmlInputElement> {
    event
        .data()
        .downcast::<DomElement>()?
        .dyn_ref::<HtmlInputElement>()
        .cloned()
}

pub(super) fn symbols(locale: &str) -> Option<NumberSymbols> {
    let symbols = number_symbols(locale);
    let mut parts = symbols.split('\n');
    Some(NumberSymbols {
        group: parts.next()?.chars().next()?,
        decimal: parts.next()?.chars().next()?,
        primary: parts.next()?.parse().ok()?,
        secondary: parts.next()?.parse().ok()?,
    })
}

pub(super) fn focus(input: &HtmlInputElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = input.focus_with_options(&options);
}

pub(super) struct WheelListener {
    input: HtmlInputElement,
    listener: JsValue,
    _step: Closure<dyn FnMut(f64)>,
}

impl WheelListener {
    pub(super) fn new(input: HtmlInputElement, step: Callback<f64>) -> Self {
        let step = Closure::new(move |direction| step.call(direction));
        let listener = listen(&input, &step);
        Self {
            input,
            listener,
            _step: step,
        }
    }
}

impl Drop for WheelListener {
    fn drop(&mut self) {
        unlisten(&self.input, &self.listener);
    }
}
