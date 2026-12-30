use std::cell::Cell;
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, prelude::wasm_bindgen, throw_val};
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, HtmlElement, PointerEvent as DomPointerEvent};

#[cfg(target_arch = "wasm32")]
use crate::gestures::{Point, VelocityTracker};

#[cfg(target_arch = "wasm32")]
use super::resizable_pane::PaneSlot;
use super::{ResizableRegion, ResizeDirection};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    type GripElement;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn grip_rect(this: &GripElement) -> GripRect;
    type GesturePointer;
    #[wasm_bindgen(method, structural, getter, js_name = clientX)]
    fn pointer_x(this: &GesturePointer) -> f64;
    #[wasm_bindgen(method, structural, getter, js_name = clientY)]
    fn pointer_y(this: &GesturePointer) -> f64;
    type GripRect;
    #[wasm_bindgen(method, structural, getter)]
    fn width(this: &GripRect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn height(this: &GripRect) -> f64;
}

#[cfg(target_arch = "wasm32")]
fn gesture_scale(handle: &DomElement, direction: ResizeDirection) -> f64 {
    let mut node = handle
        .query_selector(":scope > .astryx-resize-handle-grab")
        .unwrap_or_else(|error| throw_val(error))
        .or_else(|| Some(handle.clone()));
    while let Some(element) = node {
        if element.namespace_uri().as_deref() == Some("http://www.w3.org/1999/xhtml") {
            let element = element.unchecked_ref::<HtmlElement>();
            let rect = element.unchecked_ref::<GripElement>().grip_rect();
            let (shown, laid_out) = match direction {
                ResizeDirection::Horizontal => (rect.width(), f64::from(element.offset_width())),
                ResizeDirection::Vertical => (rect.height(), f64::from(element.offset_height())),
            };
            let scale = shown / laid_out;
            if scale.is_finite() && scale > 0.0 {
                return if (scale - 1.0).abs() >= 0.01 {
                    scale
                } else {
                    1.0
                };
            }
        }
        // A collapsed separator has no box on its resize axis. Its row still
        // supplies the same ancestor scale for a caught closing pane.
        node = element.parent_element();
    }
    1.0
}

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
    #[cfg(target_arch = "wasm32")]
    velocity: RefCell<VelocityTracker>,
    #[cfg(target_arch = "wasm32")]
    scale: f64,
    #[cfg(target_arch = "wasm32")]
    motion: PaneSlot,
    #[cfg(target_arch = "wasm32")]
    is_motion_caught: bool,
}

impl Drag {
    pub(super) fn begin(
        event: &PointerEvent,
        node: Option<&MountedEvent>,
        start: DragStart,
        region: Option<ResizableRegion>,
        #[cfg(target_arch = "wasm32")] motion: PaneSlot,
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
        #[cfg(target_arch = "wasm32")]
        let (start, is_motion_caught) = match motion
            .begin(start.size)
            .unwrap_or_else(|error| throw_val(error))
        {
            Some(size) => (DragStart { size, ..start }, true),
            None => (start, false),
        };
        if let Some(region) = region {
            region.begin_gesture();
        }
        #[cfg(target_arch = "wasm32")]
        let velocity = {
            let mut tracker = VelocityTracker::default();
            if let Some(native) = event.data().downcast::<DomPointerEvent>() {
                tracker.add(
                    Point {
                        x: coordinate(event, start.direction),
                        y: 0.0,
                    },
                    native.time_stamp(),
                );
            }
            RefCell::new(tracker)
        };
        #[cfg(target_arch = "wasm32")]
        let scale = gesture_scale(&target, start.direction);
        Some(Self {
            region,
            id,
            origin: coordinate(event, start.direction),
            has_moved: Cell::new(false),
            start,
            #[cfg(target_arch = "wasm32")]
            target,
            #[cfg(target_arch = "wasm32")]
            velocity,
            #[cfg(target_arch = "wasm32")]
            scale,
            #[cfg(target_arch = "wasm32")]
            motion,
            #[cfg(target_arch = "wasm32")]
            is_motion_caught,
        })
    }

    pub(super) fn owns(&self, event: &PointerEvent) -> bool {
        self.id == event.pointer_id()
    }

    pub(super) fn target_size(&self, event: &PointerEvent) -> Option<f64> {
        #[cfg(target_arch = "wasm32")]
        if let Some(native) = event.data().downcast::<DomPointerEvent>() {
            self.velocity.borrow_mut().add(
                Point {
                    x: coordinate(event, self.start.direction),
                    y: 0.0,
                },
                native.time_stamp(),
            );
        }
        let delta = coordinate(event, self.start.direction) - self.origin;
        #[cfg(target_arch = "wasm32")]
        let delta = delta / self.scale;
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

    #[cfg(target_arch = "wasm32")]
    pub(super) fn is_motion_caught(&self) -> bool {
        self.is_motion_caught
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn prepare_change(&self, event: &PointerEvent, expected_size: Option<f64>) {
        self.motion
            .prepare(expected_size, self.release_velocity(event))
            .unwrap_or_else(|error| throw_val(error));
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn resume_motion(&self) {
        self.motion
            .resume()
            .unwrap_or_else(|error| throw_val(error));
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn hold_motion(&self, size: f64) {
        self.motion
            .hold_at(size.max(0.0))
            .unwrap_or_else(|error| throw_val(error));
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn release_velocity(&self, event: &PointerEvent) -> f64 {
        let data = event.data();
        let Some(native) = data.downcast::<DomPointerEvent>() else {
            return 0.0;
        };
        let velocity = self.velocity.borrow().velocity(Some(native.time_stamp())).x / self.scale;
        if self.start.should_reverse {
            -velocity
        } else {
            velocity
        }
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
    #[cfg(target_arch = "wasm32")]
    if let Some(native) = event.data().downcast::<DomPointerEvent>() {
        // The web-sys/Dioxus integer client getters truncate subpixel pointer
        // coordinates, which becomes visible when converting scaled travel.
        let point = native.unchecked_ref::<GesturePointer>();
        return match direction {
            ResizeDirection::Horizontal => point.pointer_x(),
            ResizeDirection::Vertical => point.pointer_y(),
        };
    }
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
