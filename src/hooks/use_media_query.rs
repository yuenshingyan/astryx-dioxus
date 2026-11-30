// Adapted from Astryx useMediaQuery. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
use self::browser::use_browser_query;

/// Reports whether an arbitrary CSS media query matches.
///
/// The first render returns `false`, including on the server. After rendering,
/// the browser evaluates the query and reports changes through `window.matchMedia`.
/// Without that API, the result stays `false`. The browser parses the query as passed.
///
/// Use this for behavior that depends on viewport width, color scheme, or motion
/// preferences. Prefer Astryx responsive tokens and component props for layout and
/// styling. Use CSS rather than this hook when the first paint must match the query.
///
/// ```rust
/// use astryx_dioxus::use_media_query;
/// use dioxus::prelude::*;
///
/// fn app() -> Element {
///     let prefers_reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");
///     rsx! { p { "Reduced motion requested: {prefers_reduced_motion}" } }
/// }
/// ```
pub fn use_media_query(query: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_query(query)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = query;
        false
    }
}
