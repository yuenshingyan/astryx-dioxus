//! Resizable's private pane and release-glide owner, from resizablePane.ts.

use std::cell::Cell;
use std::rc::{Rc, Weak};

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, HtmlElement, Node};

use super::ResizeDirection;
use crate::motion::animated_layout::{EdgeReport, GlideProgress, LayoutEdge, spring_glide};
use crate::motion::resolve_motion::resolve_spring;
use crate::motion::role_value::browser::get;
use crate::motion::spring::relative_velocity;
use crate::motion::theme_tempo::theme_tempo;
use crate::motion::uikit::springs::{register_springs_table, springs};

#[derive(Clone)]
struct PaneBinding {
    handle: Element,
    controls: Option<String>,
    direction: ResizeDirection,
    is_reversed: bool,
    is_overlay: bool,
}

impl PaneBinding {
    fn resolve(&self) -> Result<Option<(HtmlElement, HtmlElement)>, JsValue> {
        let pane = if self.is_overlay {
            self.handle.parent_element()
        } else if let Some(id) = &self.controls {
            self.handle
                .owner_document()
                .and_then(|document| document.get_element_by_id(id))
        } else if self.is_reversed {
            self.handle.next_element_sibling()
        } else {
            self.handle.previous_element_sibling()
        };
        let Some(pane) = pane else {
            return Ok(None);
        };
        let Some(area) = pane.parent_element() else {
            return Ok(None);
        };
        for element in [&pane, &area, &self.handle] {
            if element.namespace_uri().as_deref() != Some("http://www.w3.org/1999/xhtml") {
                return Err(JsValue::from_str(
                    "Resizable motion requires an HTML pane, row and handle",
                ));
            }
        }
        Ok(Some((pane.unchecked_into(), area.unchecked_into())))
    }

    fn edge(&self) -> LayoutEdge {
        match (self.direction, self.is_reversed) {
            (ResizeDirection::Horizontal, false) => LayoutEdge::InlineEnd,
            (ResizeDirection::Horizontal, true) => LayoutEdge::InlineStart,
            (ResizeDirection::Vertical, false) => LayoutEdge::BlockEnd,
            (ResizeDirection::Vertical, true) => LayoutEdge::BlockStart,
        }
    }
}

#[derive(Clone, Copy)]
enum PendingChange {
    Direct,
    Release { velocity: f64, expected_size: f64 },
}

struct PaneReveal {
    binding: PaneBinding,
    pane: HtmlElement,
    area: HtmlElement,
    report: EdgeReport,
    pending: Option<PendingChange>,
    shown_before: f64,
    last_model_size: Option<f64>,
}

impl PaneReveal {
    fn new(binding: PaneBinding) -> Result<Option<Self>, JsValue> {
        let Some((pane, area)) = binding.resolve()? else {
            return Ok(None);
        };
        let report = EdgeReport::new(area.clone(), pane.clone(), binding.edge());
        Ok(Some(Self {
            binding,
            pane,
            area,
            report,
            pending: None,
            shown_before: 0.0,
            last_model_size: None,
        }))
    }

    fn ensure_area(&mut self) -> Result<bool, JsValue> {
        let Some((pane, area)) = self.binding.resolve()? else {
            self.land()?;
            return Ok(!self.pane.is_connected());
        };
        if pane == self.pane && area == self.area {
            return Ok(false);
        }
        self.land()?;
        self.pane = pane;
        self.area = area;
        self.report = EdgeReport::new(self.area.clone(), self.pane.clone(), self.binding.edge());
        self.last_model_size = None;
        Ok(true)
    }

    fn content_adjustment(&self) -> Result<f64, JsValue> {
        let Some(view) = self
            .pane
            .owner_document()
            .and_then(|document| document.default_view())
        else {
            return Ok(0.0);
        };
        let Some(style) = view.get_computed_style(&self.pane)? else {
            return Ok(0.0);
        };
        if style.get_property_value("box-sizing")? == "border-box" {
            return Ok(0.0);
        }
        let properties = if self.binding.direction == ResizeDirection::Horizontal {
            [
                "padding-inline-start",
                "padding-inline-end",
                "border-inline-start-width",
                "border-inline-end-width",
            ]
        } else {
            [
                "padding-block-start",
                "padding-block-end",
                "border-block-start-width",
                "border-block-end-width",
            ]
        };
        properties.into_iter().try_fold(0.0, |sum, name| {
            let value = style.get_property_value(name)?;
            let pixels = value
                .trim()
                .trim_end_matches("px")
                .parse::<f64>()
                .unwrap_or(0.0);
            Ok(sum + pixels)
        })
    }

    fn begin(&mut self, model_size: f64) -> Result<Option<f64>, JsValue> {
        self.ensure_area()?;
        if !self.pane.is_connected() || !self.report.is_gliding()? {
            return Ok(None);
        }
        let shown = (self.report.shown_extent()? - self.content_adjustment()?).max(0.0);
        if (shown - model_size).abs() < 0.5 {
            return Ok(None);
        }
        self.report.pause()?;
        Ok(Some(shown))
    }

    fn prepare(&mut self, expected_size: Option<f64>, velocity: f64) -> Result<(), JsValue> {
        self.ensure_area()?;
        self.shown_before = self.report.shown_extent()?;
        self.report.measure_before()?;
        self.pending = Some(
            expected_size.map_or(PendingChange::Direct, |expected_size| {
                PendingChange::Release {
                    velocity,
                    expected_size,
                }
            }),
        );
        Ok(())
    }

    fn committed(&mut self, model_size: f64) -> Result<(), JsValue> {
        let has_model_changed = self
            .last_model_size
            .is_some_and(|previous| previous != model_size);
        self.last_model_size = Some(model_size);
        let Some(pending) = self.pending.take() else {
            return if has_model_changed {
                self.report.land()
            } else {
                Ok(())
            };
        };
        if self.ensure_area()? || !self.pane.is_connected() || !self.binding.handle.is_connected() {
            return self.report.land();
        }
        match pending {
            PendingChange::Direct => self.report.land(),
            PendingChange::Release {
                velocity,
                expected_size,
            } => {
                // End-of-gesture basis reconciliation is not the measured
                // release request. Current bounds must land immediately.
                if model_size != expected_size {
                    return self.report.land();
                }
                let after = self.report.committed_extent()?;
                let delta = after - self.shown_before;
                if delta.abs() < 0.5 {
                    return self.report.land();
                }
                let progress =
                    slide_next_on_release(&self.area, delta.signum() * velocity, delta.abs())?;
                self.report.animate(progress)
            }
        }
    }

    fn land(&mut self) -> Result<(), JsValue> {
        self.pending = None;
        self.report.land()
    }
}

impl Drop for PaneReveal {
    fn drop(&mut self) {
        if self.land().is_err() {
            web_sys::console::error_1(&JsValue::from_str(
                "Resizable could not release its pane motion",
            ));
        }
    }
}

fn slide_next_on_release(
    row: &HtmlElement,
    velocity: f64,
    distance: f64,
) -> Result<GlideProgress, JsValue> {
    if !(distance > 0.0 && distance.is_finite() && velocity.is_finite()) {
        return Err(JsValue::from_str(
            "Resizable release requires finite velocity and a positive finite distance",
        ));
    }
    register_springs_table().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let table = springs().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let spring = get(table.as_ref(), "settle")?;
    let style = row
        .owner_document()
        .and_then(|document| document.default_view())
        .and_then(|view| view.get_computed_style(row).ok().flatten());
    let spring = resolve_spring(&spring, || theme_tempo(style.as_ref()))
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    spring_glide(spring, relative_velocity(velocity, 0.0, distance))
}

#[wasm_bindgen]
extern "C" {
    type PaneObserver;
    #[wasm_bindgen(method,structural,catch,js_name=observe)]
    fn observe(this: &PaneObserver, target: &Node, options: &JsValue) -> Result<(), JsValue>;
    #[wasm_bindgen(method,structural,js_name=disconnect)]
    fn disconnect(this: &PaneObserver);
}

struct PaneWatch {
    observer: PaneObserver,
    callback: Option<Closure<dyn FnMut() -> Result<(), JsValue>>>,
}

impl PaneWatch {
    fn new(
        binding: PaneBinding,
        value: Weak<Cell<Option<PaneReveal>>>,
        cancel: Rc<dyn Fn()>,
    ) -> Result<Self, JsValue> {
        let document = binding
            .handle
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Resizable handle has no owner document"))?;
        let callback = Closure::<dyn FnMut() -> Result<(), JsValue>>::new(move || {
            let Some(value) = value.upgrade() else {
                return Ok(());
            };
            let (pane, outcome) = if let Some(mut pane) = value.take() {
                let outcome = pane.ensure_area();
                (Some(pane), outcome)
            } else {
                let pane = PaneReveal::new(binding.clone())?;
                let has_changed = pane.is_some();
                (pane, Ok(has_changed))
            };
            value.set(pane);
            if outcome? {
                cancel();
            }
            Ok(())
        });
        let view = document
            .default_view()
            .ok_or_else(|| JsValue::from_str("Resizable handle has no owner window"))?;
        let constructor = Reflect::get(view.as_ref(), &JsValue::from_str("MutationObserver"))?
            .dyn_into::<Function>()?;
        let observer = Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?
            .unchecked_into::<PaneObserver>();
        let options = Object::new();
        Reflect::set(&options, &JsValue::from_str("childList"), &JsValue::TRUE)?;
        Reflect::set(&options, &JsValue::from_str("subtree"), &JsValue::TRUE)?;
        // Controls may identify a pane outside the handle's immediate row.
        observer.observe(document.as_ref(), options.as_ref())?;
        Ok(Self {
            observer,
            callback: Some(callback),
        })
    }
}

impl Drop for PaneWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
        drop(self.callback.take());
    }
}

/// The component supplies commit notification and gesture cancellation; the
/// private pane owner does not own application operations.
#[derive(Clone)]
pub(super) struct PaneSlot {
    value: Rc<Cell<Option<PaneReveal>>>,
    watch: Rc<Cell<Option<PaneWatch>>>,
    notify: Rc<dyn Fn()>,
    cancel: Rc<dyn Fn()>,
}

impl PaneSlot {
    pub(super) fn new(notify: impl Fn() + 'static, cancel: impl Fn() + 'static) -> Self {
        Self {
            value: Rc::new(Cell::new(None)),
            watch: Rc::new(Cell::new(None)),
            notify: Rc::new(notify),
            cancel: Rc::new(cancel),
        }
    }
    fn with<T>(
        &self,
        apply: impl FnOnce(&mut PaneReveal) -> Result<T, JsValue>,
    ) -> Result<Option<T>, JsValue> {
        let Some(mut pane) = self.value.take() else {
            return Ok(None);
        };
        let result = apply(&mut pane);
        self.value.set(Some(pane));
        result.map(Some)
    }
    pub(super) fn attach(
        &self,
        handle: Option<&Element>,
        controls: Option<&str>,
        direction: ResizeDirection,
        is_reversed: bool,
        is_overlay: bool,
    ) -> Result<(), JsValue> {
        self.detach();
        let Some(handle) = handle else {
            return Ok(());
        };
        let binding = PaneBinding {
            handle: handle.clone(),
            controls: controls.map(str::to_owned),
            direction,
            is_reversed,
            is_overlay,
        };
        self.value.set(PaneReveal::new(binding.clone())?);
        self.watch.set(Some(PaneWatch::new(
            binding,
            Rc::downgrade(&self.value),
            self.cancel.clone(),
        )?));
        Ok(())
    }
    pub(super) fn begin(&self, size: f64) -> Result<Option<f64>, JsValue> {
        self.with(|pane| pane.begin(size)).map(Option::flatten)
    }
    pub(super) fn prepare(&self, expected_size: Option<f64>, velocity: f64) -> Result<(), JsValue> {
        self.with(|pane| pane.prepare(expected_size, velocity))?;
        (self.notify)();
        Ok(())
    }
    pub(super) fn committed(&self, size: f64) -> Result<(), JsValue> {
        self.with(|pane| pane.committed(size))?;
        Ok(())
    }
    pub(super) fn resume(&self) -> Result<(), JsValue> {
        self.with(|pane| pane.report.resume())?;
        Ok(())
    }
    pub(super) fn hold_at(&self, size: f64) -> Result<(), JsValue> {
        self.with(|pane| {
            let extent = size + pane.content_adjustment()?;
            pane.report.hold_at_extent(extent)
        })?;
        Ok(())
    }
    pub(super) fn land(&self) -> Result<(), JsValue> {
        self.with(PaneReveal::land)?;
        Ok(())
    }
    pub(super) fn detach(&self) {
        drop(self.watch.take());
        drop(self.value.take());
    }
}
