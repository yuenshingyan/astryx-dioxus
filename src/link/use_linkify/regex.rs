use std::error::Error;
use std::fmt;

use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use super::CapturedMatch;

/// Failure to construct an ECMAScript linkification pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkifyRegexError {
    /// The flags did not include `g`.
    MissingGlobalFlag,
    /// The JS engine rejected the pattern or flags.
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

#[wasm_bindgen(module = "/src/link/use_linkify/regex.js")]
extern "C" {
    type CompiledRegex;
    type RegexMatch;

    #[wasm_bindgen(catch, js_name = compileLinkifyRegex)]
    fn compile_regex(source: &str, flags: &str) -> Result<CompiledRegex, JsValue>;

    #[wasm_bindgen(js_name = scanLinkifyRegex)]
    fn scan_regex(text: &str, regex: &CompiledRegex) -> Vec<RegexMatch>;

    #[wasm_bindgen(method, getter, structural)]
    fn start(this: &RegexMatch) -> usize;

    #[wasm_bindgen(method, getter, structural)]
    fn end(this: &RegexMatch) -> usize;

    #[wasm_bindgen(method, getter, structural)]
    fn groups(this: &RegexMatch) -> Vec<JsValue>;
}

pub(super) struct Scanner(CompiledRegex);

pub(super) fn compile(source: &str, flags: &str) -> Result<Scanner, LinkifyRegexError> {
    if !flags.contains('g') {
        return Err(LinkifyRegexError::MissingGlobalFlag);
    }
    compile_regex(source, flags)
        .map(Scanner)
        .map_err(|_| LinkifyRegexError::InvalidRegex)
}

impl Scanner {
    pub(super) fn scan(&self, text: &str) -> Vec<CapturedMatch> {
        scan_regex(text, &self.0)
            .into_iter()
            .map(|item| CapturedMatch {
                range: item.start()..item.end(),
                groups: item.groups().iter().map(JsValue::as_string).collect(),
            })
            .collect()
    }
}
