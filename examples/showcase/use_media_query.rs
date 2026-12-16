use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{SpacingStep, Stack, StackDirection, use_media_query};

const VIEWPORT_QUERY: &str = "screen and (min-width: 48rem)";
const WIDER_QUERY: &str = "screen and (min-width: 80rem)";

#[component]
fn SecondaryReader(query: String) -> Element {
    let is_matching = use_media_query(&query);
    let is_initial_match = use_hook(|| is_matching);
    rsx! { output { id: "use-media-query-secondary", "data-matches": is_matching.to_string(), "data-first-match": is_initial_match.to_string(), "data-query": query, "Second reader: {is_matching}" } }
}

#[component]
fn MediaQueryDemo() -> Element {
    let mut is_wider_breakpoint = use_signal(|| false);
    let mut has_secondary = use_signal(|| false);
    let mut secondary_query = use_signal(|| VIEWPORT_QUERY.to_string());
    let is_wider = is_wider_breakpoint();
    let viewport_query = if is_wider {
        WIDER_QUERY
    } else {
        VIEWPORT_QUERY
    };
    let is_wide = use_media_query(viewport_query);
    let prefers_dark = use_media_query("(prefers-color-scheme: dark)");
    let prefers_reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");
    // Keep the actual first hook results visible after browser effects settle.
    let initial_matches = use_hook(|| (is_wide, prefers_dark, prefers_reduced_motion));
    let renders = use_hook(|| Rc::new(Cell::new(0_usize)));
    renders.set(renders.get().saturating_add(1));
    let direction = if is_wide {
        StackDirection::Horizontal
    } else {
        StackDirection::Vertical
    };
    let color_scheme = if prefers_dark {
        "Dark"
    } else {
        "No dark match"
    };
    let motion = if prefers_reduced_motion {
        "Reduce"
    } else {
        "No reduce match"
    };

    rsx! {
        div { id: "use-media-query-demo",
            "data-first-width": initial_matches.0.to_string(),
            "data-first-color": initial_matches.1.to_string(),
            "data-first-motion": initial_matches.2.to_string(),
            "data-renders": renders.get().to_string(),
            "data-width-match": is_wide.to_string(),
            "data-color-match": prefers_dark.to_string(),
            "data-motion-match": prefers_reduced_motion.to_string(),
            h3 { "Viewport-width layout switching" }
            button {
                id: "use-media-query-breakpoint", r#type: "button",
                aria_pressed: if is_wider { "true" } else { "false" },
                onclick: move |_| is_wider_breakpoint.toggle(),
                "Use the wider breakpoint"
            }
            p { code { "{viewport_query}" } }
            Stack { id: "use-media-query-layout", direction, gap: SpacingStep::Three,
                span { "Navigation" }
                span { "Content" }
            }
            h3 { "Color-scheme preference" }
            p { id: "use-media-query-color", "{color_scheme}" }
            h3 { "Motion preference" }
            p { id: "use-media-query-motion", "{motion}" }
            button { id: "use-media-query-reader-toggle", r#type: "button", onclick: move |_| has_secondary.toggle(), "Mount or unmount a second viewport reader" }
            input { id: "use-media-query-secondary-query", aria_label: "CSS query for the second reader", value: secondary_query(), oninput: move |event| secondary_query.set(event.value()) }
            if has_secondary() { SecondaryReader { query: secondary_query() } }
        }
    }
}

#[component]
pub(super) fn UseMediaQueryExamples() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        section { id: "use-media-query-examples",
            h2 { "useMediaQuery" }
            p { "Prefer Astryx responsive tokens and component props for styling. Use CSS if the layout must match on first paint." }
            button { id: "use-media-query-mount", r#type: "button", onclick: move |_| is_mounted.toggle(), "Mount or unmount query consumers" }
            if is_mounted() { MediaQueryDemo {} }
        }
    }
}
