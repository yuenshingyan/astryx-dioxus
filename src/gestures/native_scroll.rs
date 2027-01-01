//! Astryx `gestures/nativeScroll.ts` at 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use std::cell::OnceCell;

use wasm_bindgen::JsCast;
use web_sys::js_sys::Reflect;
use web_sys::{CssStyleDeclaration, Element, Node};

use crate::utils::flat_tree::parent_across_shadow;
use crate::utils::node_type::is_element;

use super::touch_action::parse_touch_action;

struct Entry {
    element: Element,
    x: bool,
    y: bool,
    is_rtl: bool,
    stops_x: bool,
    stops_y: bool,
}

struct Chain {
    entries: Vec<Entry>,
    allows_pan: bool,
}

/// Styles are sampled lazily once per contact; scroll offsets remain live.
pub(crate) struct DomNativeScrollProbe {
    target: Option<Element>,
    reads_touch_action: bool,
    chain: OnceCell<Chain>,
}

impl DomNativeScrollProbe {
    pub(crate) fn new(target: Option<&Node>, reads_touch_action: bool) -> Self {
        let target = target.and_then(|node| {
            if is_element(node.as_ref()) {
                Some(node.clone().unchecked_into())
            } else {
                node.parent_element()
            }
        });
        Self {
            target,
            reads_touch_action,
            chain: OnceCell::new(),
        }
    }

    fn chain(&self) -> &Chain {
        self.chain.get_or_init(|| {
            self.target.as_ref().map_or(
                Chain {
                    entries: Vec::new(),
                    allows_pan: false,
                },
                |target| build_chain(target, self.reads_touch_action),
            )
        })
    }

    pub(crate) fn allows_native_pan(&self) -> bool {
        self.chain().allows_pan
    }

    pub(crate) fn can_scroll(&self, dx: f64, dy: f64) -> bool {
        let consider_x = dx.abs() > 0.0 && dx.abs() >= dy.abs() / 2.0;
        let consider_y = dy.abs() > 0.0 && dy.abs() >= dx.abs() / 2.0;
        for entry in &self.chain().entries {
            if (consider_y && entry.y && can_move_y(&entry.element, dy))
                || (consider_x && entry.x && can_move_x(&entry.element, dx, entry.is_rtl))
            {
                return true;
            }
            if (!consider_x || entry.stops_x)
                && (!consider_y || entry.stops_y)
                && (entry.stops_x || entry.stops_y)
            {
                return false;
            }
        }
        false
    }
}

fn property(style: &CssStyleDeclaration, name: &str, default: &str) -> String {
    style
        .get_property_value(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.into())
}

fn scrollable(value: &str) -> bool {
    matches!(value, "auto" | "scroll" | "overlay")
}

fn root_overflow(
    root: &CssStyleDeclaration,
    body: Option<&CssStyleDeclaration>,
    axis: &str,
) -> String {
    let name = format!("overflow-{axis}");
    let value = property(root, &name, "visible");
    let value = if value == "visible" {
        body.map_or(value.clone(), |body| property(body, &name, "visible"))
    } else {
        value
    };
    if value == "visible" {
        "auto".into()
    } else {
        value
    }
}

fn build_chain(target: &Element, reads_touch_action: bool) -> Chain {
    let mut chain = Chain {
        entries: Vec::new(),
        allows_pan: false,
    };
    let Some(document) = target.owner_document() else {
        return chain;
    };
    let Some(view) = document.default_view() else {
        return chain;
    };
    let Some(document_root) = document.document_element() else {
        return chain;
    };
    let root = document
        .scrolling_element()
        .unwrap_or_else(|| document_root.clone());
    let root_style = view.get_computed_style(&document_root).ok().flatten();
    let body_style = document
        .body()
        .and_then(|body| view.get_computed_style(&body).ok().flatten());
    let mut allow_x = true;
    let mut allow_y = true;
    let mut reached_root = false;
    let mut current = Some(target.clone().unchecked_into::<Node>());
    while let Some(node) = current {
        current = parent_across_shadow(&node);
        if !is_element(node.as_ref()) {
            continue;
        }
        let element = node.unchecked_ref::<Element>();
        let Some(style) = view.get_computed_style(element).ok().flatten() else {
            continue;
        };
        if reads_touch_action {
            let pans = parse_touch_action(&property(&style, "touch-action", "auto"));
            allow_x &= pans.x;
            allow_y &= pans.y;
        }
        let is_root = element == &root || element == &document_root;
        let overflow = |axis| {
            if is_root {
                root_style.as_ref().map_or_else(
                    || "auto".into(),
                    |style| root_overflow(style, body_style.as_ref(), axis),
                )
            } else {
                property(&style, &format!("overflow-{axis}"), "visible")
            }
        };
        let x = scrollable(&overflow("x"));
        let y = scrollable(&overflow("y"));
        if x || y {
            let actual = if is_root {
                root.clone()
            } else {
                element.clone()
            };
            let shorthand = property(&style, "overscroll-behavior", "auto");
            let mut parts = shorthand.split_whitespace();
            let first = parts.next().unwrap_or("auto");
            let second = parts.next().unwrap_or(first);
            chain.entries.push(Entry {
                element: actual,
                x: x && allow_x,
                y: y && allow_y,
                is_rtl: property(&style, "direction", "ltr") == "rtl",
                stops_x: property(&style, "overscroll-behavior-x", first) != "auto",
                stops_y: property(&style, "overscroll-behavior-y", second) != "auto",
            });
        }
        if is_root {
            reached_root = true;
            break;
        }
    }
    if !reached_root {
        chain.entries.push(Entry {
            element: root,
            x: allow_x
                && root_style.as_ref().is_some_and(|style| {
                    scrollable(&root_overflow(style, body_style.as_ref(), "x"))
                }),
            y: allow_y
                && root_style.as_ref().is_some_and(|style| {
                    scrollable(&root_overflow(style, body_style.as_ref(), "y"))
                }),
            is_rtl: false,
            stops_x: false,
            stops_y: false,
        });
    }
    chain.allows_pan = allow_x || allow_y;
    chain
}

fn scroll_offset(element: &Element, name: &str) -> f64 {
    Reflect::get(element, &name.into())
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
}

fn can_move_y(element: &Element, dy: f64) -> bool {
    let extent = f64::from(element.scroll_height() - element.client_height());
    extent > 1.0
        && if dy > 0.0 {
            scroll_offset(element, "scrollTop") > 0.5
        } else {
            scroll_offset(element, "scrollTop") < extent - 0.5
        }
}

fn can_move_x(element: &Element, dx: f64, is_rtl: bool) -> bool {
    let extent = f64::from(element.scroll_width() - element.client_width());
    let (min, max) = if is_rtl {
        (-extent, 0.0)
    } else {
        (0.0, extent)
    };
    extent > 1.0
        && if dx > 0.0 {
            scroll_offset(element, "scrollLeft") > min + 0.5
        } else {
            scroll_offset(element, "scrollLeft") < max - 0.5
        }
}
