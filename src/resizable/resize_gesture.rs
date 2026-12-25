use std::cell::Cell;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, throw_val};
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlElement};

use super::{ResizableRegion, ResizeDirection};

#[cfg(target_arch = "wasm32")]
fn resize_handle_is_rtl(node: &DomElement) -> bool {
    let Some(view) = node.owner_document().and_then(|doc| doc.default_view()) else {
        return false;
    };
    view.get_computed_style(node)
        .unwrap_or_else(|error| throw_val(error))
        .is_some_and(|style| {
            style
                .get_property_value("direction")
                .unwrap_or_else(|error| throw_val(error))
                == "rtl"
        })
}

pub(super) fn adjacent_snap_point(size: f64, points: &[f64], grows: bool, count: usize) -> f64 {
    // Factory points are already bounded, deduplicated and sorted. At an
    // endpoint the source still performs a zero-distance keyboard step.
    if grows {
        points
            .iter()
            .copied()
            .filter(|&point| point > size)
            .take(count)
            .last()
            .unwrap_or(size)
    } else {
        points
            .iter()
            .rev()
            .copied()
            .filter(|&point| point < size)
            .take(count)
            .last()
            .unwrap_or(size)
    }
}

pub(super) fn is_rtl(node: Option<&MountedEvent>) -> bool {
    #[cfg(target_arch = "wasm32")]
    return node.is_some_and(|event| {
        event
            .data()
            .downcast::<DomElement>()
            .is_some_and(resize_handle_is_rtl)
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = node;
        false
    }
}

#[derive(Clone, Copy)]
pub(super) struct DragStart {
    pub(super) size: f64,
    pub(super) was_collapsed: bool,
    pub(super) direction: ResizeDirection,
    pub(super) should_reverse: bool,
}

pub(super) struct Drag {
    region: Option<ResizableRegion>,
    id: i32,
    origin: f64,
    has_moved: Cell<bool>,
    pub(super) start: DragStart,
    #[cfg(target_arch = "wasm32")]
    target: DomElement,
}

impl Drag {
    pub(super) fn begin(
        event: &PointerEvent,
        node: Option<&MountedEvent>,
        start: DragStart,
        region: Option<ResizableRegion>,
    ) -> Option<Self> {
        if event
            .trigger_button()
            .is_some_and(|button| button != MouseButton::Primary)
        {
            return None;
        }
        let id = event.pointer_id();
        #[cfg(target_arch = "wasm32")]
        let target = {
            // Capture on the stable separator, not on custom grip children that
            // can be replaced in response to a resize.
            let data = node?.data();
            let root = data.downcast::<DomElement>()?;
            root.set_pointer_capture(id).ok()?;
            root.clone()
        };
        #[cfg(not(target_arch = "wasm32"))]
        let _ = node;
        event.prevent_default();
        event.stop_propagation();
        if let Some(region) = region {
            region.begin_gesture();
        }
        Some(Self {
            region,
            id,
            origin: coordinate(event, start.direction),
            has_moved: Cell::new(false),
            start,
            #[cfg(target_arch = "wasm32")]
            target,
        })
    }

    pub(super) fn owns(&self, event: &PointerEvent) -> bool {
        self.id == event.pointer_id()
    }

    pub(super) fn target_size(&self, event: &PointerEvent) -> Option<f64> {
        let delta = coordinate(event, self.start.direction) - self.origin;
        if delta != 0.0 {
            self.has_moved.set(true);
        }
        let target = self.start.size
            + if self.start.should_reverse {
                -delta
            } else {
                delta
            };
        self.has_moved.get().then_some(target)
    }
}

impl Drop for Drag {
    fn drop(&mut self) {
        if let Some(region) = self.region {
            region.end_gesture();
        }
        #[cfg(target_arch = "wasm32")]
        if self.target.has_pointer_capture(self.id) {
            let _ = self.target.release_pointer_capture(self.id);
        }
    }
}

fn coordinate(event: &PointerEvent, direction: ResizeDirection) -> f64 {
    let point = event.client_coordinates();
    match direction {
        ResizeDirection::Horizontal => point.x,
        ResizeDirection::Vertical => point.y,
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) struct InertPanel(DomElement);
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct InertPanel;

impl InertPanel {
    pub(super) fn hold(
        node: Option<&MountedEvent>,
        controls: Option<&str>,
        is_reversed: bool,
        is_overlay: bool,
    ) -> Option<Self> {
        #[cfg(target_arch = "wasm32")]
        {
            let data = node?.data();
            let handle = data.downcast::<DomElement>()?;
            let document = handle.owner_document()?;
            let panel = match controls {
                Some(id) => document.get_element_by_id(id),
                None if is_overlay => None,
                None if is_reversed => handle.next_element_sibling(),
                None => handle.previous_element_sibling(),
            }?;
            // An overlay separator must remain reachable; never inert its ancestor.
            if panel.contains(Some(handle.as_ref())) || panel.has_attribute("inert") {
                return None;
            }
            if document
                .active_element()
                .is_some_and(|active| panel.contains(Some(active.as_ref())))
                && let Some(handle) = handle.dyn_ref::<HtmlElement>()
            {
                let _ = handle.focus();
            }
            panel.set_attribute("inert", "").ok()?;
            Some(Self(panel))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (node, controls, is_reversed, is_overlay);
            None
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for InertPanel {
    fn drop(&mut self) {
        let _ = self.0.remove_attribute("inert");
    }
}

#[cfg(test)]
mod tests {
    use super::adjacent_snap_point;

    #[test]
    fn endpoint_arrows_still_target_the_current_size() {
        assert_eq!(
            adjacent_snap_point(300.0, &[100.0, 200.0, 300.0], true, 1),
            300.0
        );
        assert_eq!(
            adjacent_snap_point(100.0, &[100.0, 200.0, 300.0], false, 2),
            100.0
        );
    }

    #[test]
    fn shift_skips_two_points_or_uses_the_nearest_remaining_endpoint() {
        assert_eq!(
            adjacent_snap_point(300.0, &[100.0, 200.0, 300.0], false, 2),
            100.0
        );
        assert_eq!(
            adjacent_snap_point(200.0, &[100.0, 200.0, 300.0], true, 2),
            300.0
        );
    }
}
