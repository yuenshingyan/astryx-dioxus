use dioxus::prelude::*;

use astryx_dioxus::{SpacingStep, Stack, StackDirection, use_media_query};

#[component]
pub(super) fn UseMediaQueryExamples() -> Element {
    let mut is_wider_breakpoint = use_signal(|| false);
    let is_wider = is_wider_breakpoint();
    let viewport_query = if is_wider {
        "screen and (min-width: 80rem)"
    } else {
        "screen and (min-width: 48rem)"
    };
    let is_wide = use_media_query(viewport_query);
    let prefers_dark = use_media_query("(prefers-color-scheme: dark)");
    let prefers_reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");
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
        section { id: "use-media-query-examples",
            h2 { "useMediaQuery" }
            p { "Prefer Astryx responsive tokens and component props for styling. Use CSS if the layout must match on first paint." }
            h3 { "Viewport-width layout switching" }
            button {
                r#type: "button",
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
        }
    }
}
