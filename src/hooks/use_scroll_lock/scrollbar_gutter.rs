use wasm_bindgen::JsCast;
use web_sys::{Element, Window};

use super::bindings::{ScrollElement, ScrollWindow, supports_property};
use super::root_scroll_styles::InlineStyles;

pub(super) enum ScrollbarGutter {
    Unchanged,
    Stable,
    Padding { width_before: f64, padding: f64 },
}

impl ScrollbarGutter {
    pub(super) fn prepare(root: &Element, view: &Window) -> Self {
        let viewport_width = root.client_width();
        let inner_width = view.inner_width().ok().and_then(|width| width.as_f64());
        if viewport_width == 0
            || !inner_width.is_some_and(|width| width > f64::from(viewport_width))
        {
            return Self::Unchanged;
        }

        let style = view
            .unchecked_ref::<ScrollWindow>()
            .computed_style(root)
            .ok()
            .flatten();
        if supports_property("scrollbar-gutter", "stable").unwrap_or(false) {
            // Preserve an existing gutter, including the author's both-edges choice.
            return if style.is_some_and(|style| style.value("scrollbar-gutter").contains("stable"))
            {
                Self::Unchanged
            } else {
                Self::Stable
            };
        }

        // Older engines can compensate document content, but not fixed chrome.
        let padding = style
            .and_then(|style| {
                style
                    .value("padding-right")
                    .trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%')
                    .parse()
                    .ok()
            })
            .unwrap_or(0.0);
        Self::Padding {
            width_before: bounding_width(root),
            padding,
        }
    }

    pub(super) fn settle(self, root: &Element) -> Option<InlineStyles> {
        match self {
            Self::Unchanged => None,
            Self::Stable => InlineStyles::hold(root, [("scrollbar-gutter", "stable")]),
            Self::Padding {
                width_before,
                padding,
            } => {
                let gained = bounding_width(root) - width_before;
                if gained > 0.0 {
                    InlineStyles::hold(
                        root,
                        [("padding-right", &format!("{}px", padding + gained))],
                    )
                } else {
                    None
                }
            }
        }
    }
}

fn bounding_width(root: &Element) -> f64 {
    root.unchecked_ref::<ScrollElement>()
        .bounding_rect()
        .width()
}
