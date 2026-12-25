use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, Window};

use super::platform::{Bounds, closest, is_visible, matches, rect, select, stamp};
use super::{BUTTON, ORIENTATION, POSITION, TRACK, is_enabled};

const TARGET_SIZE: f64 = 44.0;
const LAYER: &str = "[popover]:popover-open,dialog:modal";
const INTERACTIVE: &str = "button,a[href],input,select,textarea,[tabindex]";
const GROUPED: &str = ".astryx-button[data-astryx-grouped=\"true\"]";
const OWNED_INSETS: [&str; 4] = [
    "--_group-hit-left",
    "--_group-hit-right",
    "--_group-hit-top",
    "--_group-hit-bottom",
];

#[derive(Default)]
pub(super) struct HitArea {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl HitArea {
    pub(super) fn update(root: &Element, view: &Window, list: &[Element], tracks: bool) {
        let tracked: Vec<_> = list
            .iter()
            .filter(|element| matches(element, BUTTON))
            .filter(|element| {
                let is_tracked = tracks && is_enabled(element) && !is_menu(element);
                stamp(element, TRACK, is_tracked.then_some("true"));
                is_tracked
            })
            .collect();
        let host = rect(root);
        let mut growth = Self::default();
        if tracks && host.width() > 0.0 && host.height() > 0.0 {
            for element in tracked {
                growth.include_target(&host, &rect(element));
            }
            if let Some(doc) = root.owner_document() {
                let layer = closest(root, LAYER);
                for element in select(doc.query_selector_all(INTERACTIVE)).filter(|element| {
                    !root.contains(Some(element))
                        && !element.contains(Some(root))
                        && is_visible(view, element)
                        && closest(element, LAYER) == layer
                }) {
                    growth.clip_at_neighbour(&host, &rect(&element));
                }
            }
        }
        growth.apply(root.unchecked_ref(), &host);
    }

    fn include_target(&mut self, host: &Bounds, target: &Bounds) {
        let x = ((TARGET_SIZE - target.width()) / 2.0).max(0.0);
        let y = ((TARGET_SIZE - target.height()) / 2.0).max(0.0);
        self.left = self.left.max(host.left() - target.left() + x);
        self.right = self.right.max(target.right() + x - host.right());
        self.top = self.top.max(host.top() - target.top() + y);
        self.bottom = self.bottom.max(target.bottom() + y - host.bottom());
    }

    fn clip_at_neighbour(&mut self, host: &Bounds, target: &Bounds) {
        if target.top() < host.bottom() && target.bottom() > host.top() {
            if target.right() <= host.left() {
                self.left = self.left.min((host.left() - target.right()) / 2.0);
            }
            if target.left() >= host.right() {
                self.right = self.right.min((target.left() - host.right()) / 2.0);
            }
        }
        if target.left() < host.right() && target.right() > host.left() {
            if target.bottom() <= host.top() {
                self.top = self.top.min((host.top() - target.bottom()) / 2.0);
            }
            if target.top() >= host.bottom() {
                self.bottom = self.bottom.min((target.top() - host.bottom()) / 2.0);
            }
        }
    }

    fn apply(self, root: &HtmlElement, host: &Bounds) {
        // Rects are in transformed viewport pixels but variables feed local CSS.
        let x = scale(host.width(), root.offset_width());
        let y = scale(host.height(), root.offset_height());
        let style = root.style();
        for (name, growth) in OWNED_INSETS.into_iter().zip([
            self.left / x,
            self.right / x,
            self.top / y,
            self.bottom / y,
        ]) {
            let value = format!("{}px", growth.max(0.0));
            if style.get_property_value(name).as_deref() != Ok(value.as_str()) {
                let _ = style.set_property(name, &value);
            }
        }
    }

    pub(super) fn clear(root: &Element) {
        let style = root.unchecked_ref::<HtmlElement>().style();
        for property in OWNED_INSETS {
            let _ = style.remove_property(property);
        }
    }
}

fn is_menu(element: &Element) -> bool {
    matches!(
        element.get_attribute("aria-haspopup").as_deref(),
        Some("true" | "menu" | "listbox")
    )
}

fn scale(visual: f64, layout: i32) -> f64 {
    let scale = visual / f64::from(layout);
    if scale.is_nan() || scale == 0.0 {
        1.0
    } else {
        scale
    }
}

pub(super) fn update_positions(
    root: &Element,
    view: &Window,
    list: &[Element],
    orientation: Option<&str>,
) {
    let mut slots = Vec::new();
    surface_slots(root, view, &mut slots);
    for element in list.iter().filter(|element| matches(element, GROUPED)) {
        let slot = slots
            .iter()
            .find(|candidate| candidate.contains(Some(element)));
        let position = match (slot == slots.first(), slot == slots.last()) {
            (true, true) => "only",
            (true, false) => "first",
            (false, true) => "last",
            (false, false) => "middle",
        };
        stamp(element, POSITION, Some(position));
        stamp(
            element,
            ORIENTATION,
            Some(
                orientation
                    .filter(|value| !value.is_empty())
                    .unwrap_or("horizontal"),
            ),
        );
    }
}

fn surface_slots(element: &Element, view: &Window, slots: &mut Vec<Element>) {
    let mut child = element.first_element_child();
    while let Some(element) = child {
        child = element.next_element_sibling();
        if matches(&element, "[popover],template,dialog") {
            continue;
        }
        let is_contents = view
            .get_computed_style(&element)
            .ok()
            .flatten()
            .is_some_and(|style| {
                style
                    .get_property_value("display")
                    .is_ok_and(|value| value == "contents")
            });
        if is_contents {
            surface_slots(&element, view, slots);
        } else {
            slots.push(element);
        }
    }
}
