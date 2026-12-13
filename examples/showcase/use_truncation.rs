use dioxus::prelude::*;

use astryx_dioxus::{TooltipProps, use_truncation};

/// Caller-owned anchor for the file path table in “useTruncation — Tooltip on Cut-Off Text”.
#[component]
pub(super) fn TruncationExampleCell(
    id: String,
    text: String,
    max_lines: u32,
    #[props(default)] is_status: bool,
    #[props(default)] is_expanded: bool,
) -> Element {
    let truncation = use_truncation(id.clone(), max_lines, is_expanded);
    let is_truncated = (truncation.is_truncated)();
    let full_text = (truncation.full_text)();
    // Dioxus retains omitted inline declarations when updating `style`, so every
    // mode must override the previous clamp on the same measured span.
    let style = match (max_lines, is_expanded) {
        (0, _) | (_, true) => concat!(
            "display:block;max-width:120px;overflow:visible;text-overflow:clip;",
            "white-space:normal;overflow-wrap:anywhere;word-break:normal;",
            "-webkit-line-clamp:none;-webkit-box-orient:initial"
        )
        .to_owned(),
        (1, false) => concat!(
            "display:block;max-width:120px;overflow:hidden;text-overflow:ellipsis;",
            "white-space:nowrap;overflow-wrap:inherit;word-break:inherit;",
            "-webkit-line-clamp:none;-webkit-box-orient:initial"
        )
        .to_owned(),
        (lines, false) => format!(
            "display:-webkit-box;max-width:120px;overflow:hidden;text-overflow:clip;\
             white-space:inherit;overflow-wrap:inherit;word-break:break-all;\
             -webkit-line-clamp:{lines};-webkit-box-orient:vertical"
        ),
    };
    rsx! {
        span {
            id: id.clone(),
            "data-astryx-truncation-id": id.clone(),
            "data-hook-state": "{is_truncated}",
            onmounted: truncation.onmounted,
            role: is_status.then_some("status"),
            tabindex: is_truncated.then_some(0),
            style,
            "{text}"
        }
        if is_truncated {
            // A sibling Tooltip leaves the measured span mounted and excludes the tooltip from textContent.
            {TooltipProps::anchored(TooltipProps::options(), rsx! { "{full_text}" }, id.clone())}
        }
    }
}

#[derive(Clone, Copy)]
enum BuildStatus {
    Ready,
    Uploading,
    Retrying,
}

impl BuildStatus {
    fn next(self) -> Self {
        match self {
            Self::Ready => Self::Uploading,
            Self::Uploading => Self::Retrying,
            Self::Retrying => Self::Ready,
        }
    }

    fn text(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Uploading => "Uploading all release artifacts to the build archive",
            Self::Retrying => "Retrying the upload after the build archive connection timed out",
        }
    }
}

/// Swap status content at a fixed width so text mutations, not size changes, drive the Tooltip.
#[component]
pub(super) fn TruncationStatusExample() -> Element {
    let mut status = use_signal(|| BuildStatus::Ready);
    let mut is_expanded = use_signal(|| false);
    rsx! {
        h3 { "useTruncation — Live Status" }
        button {
            id: "tx-status-next",
            onclick: move |_| {
                let next = status.peek().next();
                status.set(next);
            },
            "Change build status"
        }
        div { style: "width:120px;max-width:100%",
            TruncationExampleCell {
                id: "tx-status", text: status().text(), max_lines: 1, is_status: true,
                is_expanded: is_expanded(),
            }
        }
        button {
            id: "tx-status-expand",
            aria_controls: "tx-status",
            aria_expanded: is_expanded(),
            onclick: move |_| is_expanded.toggle(),
            if is_expanded() { "Clamp build status" } else { "Show full build status" }
        }
    }
}
