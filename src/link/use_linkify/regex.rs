use std::error::Error;
use std::fmt;

use wasm_bindgen::{JsValue, prelude::wasm_bindgen, throw_val};
use web_sys::js_sys::{Array, JsString, Reflect};

use super::CapturedMatch;
use super::unicode::Utf16Cursor;

/// Failure to construct an ECMAScript linkification pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkifyRegexError {
    /// The flags did not include `g`.
    MissingGlobalFlag,
    /// The native ECMAScript engine rejected the pattern or flags.
    InvalidRegex,
}

impl fmt::Display for LinkifyRegexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingGlobalFlag => "linkify regex flags must include 'g'",
            Self::InvalidRegex => "linkify regex source or flags are invalid for this JS engine",
        })
    }
}

impl Error for LinkifyRegexError {}

// Use the browser's standard RegExp API. The scan, Unicode boundary checks and
// capture conversion belong to Rust rather than a project JavaScript module.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = RegExp)]
    type CompiledRegex;

    #[wasm_bindgen(constructor, catch, js_class = RegExp)]
    fn new(source: &str, flags: &str) -> Result<CompiledRegex, JsValue>;

    #[wasm_bindgen(method, getter, structural)]
    fn source(this: &CompiledRegex) -> String;
    #[wasm_bindgen(method, getter, structural)]
    fn flags(this: &CompiledRegex) -> String;
    #[wasm_bindgen(method, getter, structural, js_name = lastIndex)]
    fn last_index(this: &CompiledRegex) -> f64;
    #[wasm_bindgen(method, setter, structural, js_name = lastIndex)]
    fn set_last_index(this: &CompiledRegex, index: f64);
    #[wasm_bindgen(method, catch, js_name = exec)]
    fn exec(this: &CompiledRegex, text: &JsString) -> Result<Option<Array>, JsValue>;
}

pub(super) struct Scanner(CompiledRegex);

pub(super) fn compile(source: &str, flags: &str) -> Result<Scanner, LinkifyRegexError> {
    if !flags.contains('g') {
        return Err(LinkifyRegexError::MissingGlobalFlag);
    }
    CompiledRegex::new(source, flags)
        .map(Scanner)
        .map_err(|_| LinkifyRegexError::InvalidRegex)
}

fn or_throw<T>(result: Result<T, JsValue>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => throw_val(error),
    }
}

impl Scanner {
    pub(super) fn scan(&self, text: &str) -> Vec<CapturedMatch> {
        // matchAll clones a regex and leaves the compiled instance untouched.
        let flags = self.0.flags();
        let regex = or_throw(CompiledRegex::new(&self.0.source(), &flags));
        regex.set_last_index(self.0.last_index());
        let is_unicode = flags.contains('u') || flags.contains('v');
        let native_text = JsString::from(text);
        let mut cursor = Utf16Cursor::new(text);
        let mut matches = Vec::new();
        while let Some(item) = or_throw(regex.exec(&native_text)) {
            let index = or_throw(Reflect::get(&item, &JsValue::from_str("index"))).as_f64();
            let Some(index) = index.filter(|index| index.is_finite() && *index >= 0.0) else {
                throw_val(JsValue::from_str("RegExp returned an invalid match index"));
            };
            let Some(matched) = item.get(0).as_string() else {
                throw_val(JsValue::from_str("RegExp returned a non-string match"));
            };
            let start = index as usize;
            let length = matched.encode_utf16().count();
            if length == 0 {
                if start >= native_text.length() as usize {
                    break;
                }
                // exec alone does not advance after an empty global match.
                // Retain AdvanceStringIndex's full-Unicode behavior from matchAll.
                let lead = native_text.char_code_at(start as u32) as u32;
                let next = native_text.char_code_at(start as u32 + 1) as u32;
                let step = if is_unicode
                    && (0xd800..=0xdbff).contains(&lead)
                    && (0xdc00..=0xdfff).contains(&next)
                {
                    2
                } else {
                    1
                };
                regex.set_last_index((start + step) as f64);
                continue;
            }
            let start_byte = cursor.byte_index(start);
            let end_byte = cursor.byte_index(start + length);
            if let (Some(start), Some(end)) = (start_byte, end_byte) {
                matches.push(CapturedMatch {
                    range: start..end,
                    groups: (1..item.length())
                        .map(|index| item.get(index).as_string())
                        .collect(),
                });
            }
        }
        matches
    }
}
