//! Source-owned photo motion from Astryx Lightbox/useZoomCore.ts.

use std::array::from_fn;
use std::cell::{Cell, RefCell};
use std::mem::replace;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::{Element, HtmlElement};

use super::use_zoom_stage::ZOOM_DISMISSING_ATTRIBUTE;
use super::zoom_stage::{Bounds, Point, Pose, Size, ZoomGeometry, ZoomTransform};
use crate::motion::animator::browser::{CallOptions, EngineOptions, Motion, MotionEngine};
use crate::motion::animator::{PartialValues, PlayCurve, Property};
use crate::motion::coast::browser::coast_with_roles;
use crate::motion::coast::{Bounds as CoastBounds, CoastOptions, Translation};
use crate::motion::decay::decay_rest_distance;
use crate::motion::reduced_motion_plan::CrossfadeRole;
use crate::motion::resolve_motion::resolve_motion;
use crate::motion::role_value::browser::get;
use crate::motion::theme_tempo::theme_tempo;
use crate::motion::uikit::scroll::NORMAL_DECELERATION_RATE;
use crate::motion::uikit::springs::{register_springs_table, springs};
use crate::motion::uikit::zoom_media::{
    MAX_PIXEL_ZOOM_MULTIPLE, register_zoom_media_table, zoom_media,
};

#[wasm_bindgen]
extern "C" {
    type ZoomElement;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &ZoomElement) -> ZoomRect;
    #[wasm_bindgen(method, structural, getter, js_name = naturalWidth)]
    fn natural_width(this: &ZoomElement) -> f64;
    type ZoomRect;
    #[wasm_bindgen(method, structural, getter)]
    fn left(this: &ZoomRect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn top(this: &ZoomRect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn width(this: &ZoomRect) -> f64;
    #[wasm_bindgen(method, structural, getter)]
    fn height(this: &ZoomRect) -> f64;
}

enum MotionPhase {
    Idle,
    Scheduled,
    Running,
    Failed(JsValue),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DismissPhase {
    Inactive,
    Dragging,
    Returning,
    Leaving,
}

pub(super) struct DismissCompletion {
    generation: Rc<Cell<u64>>,
    expected: u64,
    phase: Rc<Cell<DismissPhase>>,
}

impl DismissCompletion {
    pub(super) fn is_current(&self) -> bool {
        self.generation.get() == self.expected && self.phase.get() == DismissPhase::Leaving
    }
}

enum Completion {
    Settled,
    Returned,
    Dismissed(Rc<dyn Fn(DismissCompletion)>),
}

pub(super) struct ZoomCore {
    stage: Element,
    image: Option<HtmlElement>,
    animator: MotionEngine,
    geometry: Option<ZoomGeometry>,
    origin: Point,
    target: ZoomTransform,
    is_zoomed: bool,
    phase: Rc<RefCell<MotionPhase>>,
    generation: Rc<Cell<u64>>,
    dismiss_phase: Rc<Cell<DismissPhase>>,
}

impl ZoomCore {
    pub(super) fn new(stage: &Element) -> Result<Self, JsValue> {
        Ok(Self {
            stage: stage.clone(),
            image: None,
            animator: MotionEngine::new(None, EngineOptions::default())?,
            geometry: None,
            origin: Point::default(),
            target: ZoomTransform::IDENTITY,
            is_zoomed: false,
            phase: Rc::new(RefCell::new(MotionPhase::Idle)),
            generation: Rc::new(Cell::new(0)),
            dismiss_phase: Rc::new(Cell::new(DismissPhase::Inactive)),
        })
    }

    pub(super) fn attach(&mut self, image: Option<&HtmlElement>) -> Result<(), JsValue> {
        self.catch()?;
        // Release the outgoing photo in its fitted state, not at its last zoom.
        self.write(ZoomTransform::IDENTITY)?;
        self.animator.attach(image)?;
        self.image = image.cloned();
        self.geometry = None;
        self.write(ZoomTransform::IDENTITY)?;
        self.set_zoomed(false);
        Ok(())
    }

    pub(super) fn check_error(&self) -> Result<(), JsValue> {
        let mut phase = self.phase.borrow_mut();
        if matches!(*phase, MotionPhase::Failed(_))
            && let MotionPhase::Failed(error) = replace(&mut *phase, MotionPhase::Idle)
        {
            return Err(error);
        }
        Ok(())
    }

    fn measure(&mut self) -> Option<ZoomGeometry> {
        let image = self.image.as_ref()?;
        let view = self.stage.owner_document()?.default_view()?;
        let rect = self.stage.unchecked_ref::<ZoomElement>().bounds();
        let width = if rect.width() > 0.0 {
            rect.width()
        } else {
            f64::from(self.stage.client_width())
        };
        let height = if rect.height() > 0.0 {
            rect.height()
        } else {
            f64::from(self.stage.client_height())
        };
        let style = view.get_computed_style(image).ok().flatten()?;
        let used = |name: &str, fallback: i32| {
            style
                .get_property_value(name)
                .ok()
                .and_then(|value| value.trim().trim_end_matches("px").parse::<f64>().ok())
                .filter(|value| *value > 0.0 && value.is_finite())
                .unwrap_or(f64::from(fallback))
        };
        let fitted = Size {
            width: used("width", image.offset_width()),
            height: used("height", image.offset_height()),
        };
        if !(width > 0.0 && height > 0.0 && fitted.width > 0.0 && fitted.height > 0.0) {
            return None;
        }
        self.origin = Point::new(
            rect.left() + f64::from(self.stage.client_left()),
            rect.top() + f64::from(self.stage.client_top()),
        );
        let natural = if image.local_name() == "img" {
            image.unchecked_ref::<ZoomElement>().natural_width()
        } else {
            0.0
        };
        let geometry = ZoomGeometry::new(
            Size { width, height },
            fitted,
            if natural > 0.0 { natural } else { fitted.width },
            view.device_pixel_ratio(),
            MAX_PIXEL_ZOOM_MULTIPLE,
        );
        self.geometry = Some(geometry);
        Some(geometry)
    }

    fn current(&self) -> ZoomTransform {
        let values = self.animator.snapshot(false);
        ZoomTransform {
            x: values[Property::X.index()],
            y: values[Property::Y.index()],
            scale: values[Property::ScaleX.index()],
        }
    }

    pub(super) fn current_pose(&self, drag_y: f64) -> Option<Pose> {
        self.geometry
            .map(|geometry| geometry.pose(self.current(), drag_y))
    }

    pub(super) fn is_zoomed(&self) -> bool {
        self.is_zoomed
    }

    pub(super) fn is_leaving(&self) -> bool {
        self.dismiss_phase.get() == DismissPhase::Leaving
    }

    pub(super) fn is_returning(&self) -> bool {
        self.dismiss_phase.get() == DismissPhase::Returning
    }

    pub(super) fn has_dismiss_interaction(&self) -> bool {
        self.dismiss_phase.get() != DismissPhase::Inactive
    }

    pub(super) fn is_moving(&self) -> bool {
        if self.is_leaving() {
            return false;
        }
        if matches!(
            *self.phase.borrow(),
            MotionPhase::Idle | MotionPhase::Failed(_)
        ) {
            return false;
        }
        let shown = self.current();
        (shown.x - self.target.x).abs() > 0.01
            || (shown.y - self.target.y).abs() > 0.01
            || (shown.scale - self.target.scale).abs() > 0.0001
    }

    fn set_zoomed(&mut self, is_zoomed: bool) {
        self.is_zoomed = is_zoomed;
        if self.image.is_some() && self.stage.get_attribute("data-zoom").as_deref() == Some("true")
        {
            let value = if is_zoomed { "true" } else { "false" };
            let _ = self.stage.set_attribute("data-zoomed", value);
            let _ = self.stage.set_attribute("aria-pressed", value);
        } else {
            let _ = self.stage.remove_attribute("data-zoomed");
            let _ = self.stage.remove_attribute("aria-pressed");
        }
    }

    fn write(&mut self, transform: ZoomTransform) -> Result<(), JsValue> {
        self.generation.set(self.generation.get().wrapping_add(1));
        self.target = transform;
        self.animator.set(values(transform), false)?;
        *self.phase.borrow_mut() = MotionPhase::Idle;
        if let Some(geometry) = self.geometry {
            self.set_zoomed(geometry.is_zoomed(transform));
        }
        Ok(())
    }

    pub(super) fn write_pose(&mut self, pose: Pose) -> Result<(), JsValue> {
        let Some(geometry) = self.geometry.or_else(|| self.measure()) else {
            return Ok(());
        };
        self.write(geometry.transform_for_pose(pose))
    }

    pub(super) fn catch(&mut self) -> Result<(), JsValue> {
        self.dismiss_phase.set(DismissPhase::Inactive);
        self.stage.remove_attribute(ZOOM_DISMISSING_ATTRIBUTE)?;
        self.generation.set(self.generation.get().wrapping_add(1));
        self.animator.stop([true; 6], None)?;
        let mut opacity = [None; 6];
        opacity[Property::Opacity.index()] = Some(1.0);
        self.animator.set(opacity, false)?;
        self.target = self.current();
        if let Some(geometry) = self.geometry {
            self.set_zoomed(geometry.is_zoomed(self.target));
        }
        *self.phase.borrow_mut() = MotionPhase::Idle;
        Ok(())
    }

    fn start(&mut self, motion: Motion, options: CallOptions) -> Result<(), JsValue> {
        self.start_with_completion(motion, options, Completion::Settled)
    }

    fn start_with_completion(
        &mut self,
        motion: Motion,
        options: CallOptions,
        completion: Completion,
    ) -> Result<(), JsValue> {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        *self.phase.borrow_mut() = MotionPhase::Scheduled;
        let started = self.phase.clone();
        let finished = self.phase.clone();
        let start_generation = self.generation.clone();
        let finish_generation = self.generation.clone();
        let dismiss_phase = self.dismiss_phase.clone();
        let stage = self.stage.clone();
        let result = self.animator.start(
            motion,
            options,
            Box::new(move |_| {
                if start_generation.get() == generation {
                    *started.borrow_mut() = MotionPhase::Running;
                }
            }),
            Box::new(move |result| {
                if finish_generation.get() == generation {
                    match result {
                        Err(error) => {
                            *finished.borrow_mut() = MotionPhase::Failed(error);
                            dismiss_phase.set(DismissPhase::Inactive);
                            let _ = stage.remove_attribute(ZOOM_DISMISSING_ATTRIBUTE);
                        }
                        Ok(has_finished) => {
                            *finished.borrow_mut() = MotionPhase::Idle;
                            if has_finished {
                                match completion {
                                    Completion::Settled => {}
                                    Completion::Returned => {
                                        dismiss_phase.set(DismissPhase::Inactive);
                                        let _ = stage.remove_attribute(ZOOM_DISMISSING_ATTRIBUTE);
                                    }
                                    Completion::Dismissed(notify) => notify(DismissCompletion {
                                        generation: finish_generation.clone(),
                                        expected: generation,
                                        phase: dismiss_phase.clone(),
                                    }),
                                }
                            }
                        }
                    }
                }
            }),
        );
        if result.is_err() {
            *self.phase.borrow_mut() = MotionPhase::Idle;
            self.dismiss_phase.set(DismissPhase::Inactive);
            let _ = self.stage.remove_attribute(ZOOM_DISMISSING_ATTRIBUTE);
        }
        result.map(|_| ())
    }

    pub(super) fn begin_dismiss(&mut self) -> Result<(), JsValue> {
        self.catch()?;
        self.dismiss_phase.set(DismissPhase::Dragging);
        self.stage.set_attribute(ZOOM_DISMISSING_ATTRIBUTE, "")
    }

    pub(super) fn release_dismiss(
        &mut self,
        velocity: Point,
        is_committed: bool,
        notify: Rc<dyn Fn(DismissCompletion)>,
    ) -> Result<(), JsValue> {
        self.catch()?;
        // Position-only layout changes do not notify ResizeObserver. Read the
        // current stage origin before converting the screen's bottom to stage px.
        let geometry = self
            .measure()
            .ok_or_else(|| JsValue::from_str("Lightbox dismissal requires a measured photo"))?;
        let shown = self.current();
        let (target, spring, completion) = if is_committed {
            register_zoom_media_table().map_err(|error| JsValue::from_str(&error.to_string()))?;
            let table = zoom_media().map_err(|error| JsValue::from_str(&error.to_string()))?;
            let dismiss = get(table.as_ref(), "dismiss")?;
            let spring = get(&dismiss, "dismissPositionSpring")?;
            let view = self
                .stage
                .owner_document()
                .and_then(|document| document.default_view())
                .ok_or_else(|| JsValue::from_str("Lightbox dismissal has no owner window"))?;
            let bottom = view
                .inner_height()?
                .as_f64()
                .ok_or_else(|| JsValue::from_str("Lightbox viewport height is not numeric"))?
                - self.origin.y;
            let target = ZoomTransform {
                y: geometry.dismiss_exit_y(shown, bottom),
                ..shown
            };
            self.dismiss_phase.set(DismissPhase::Leaving);
            (target, spring, Completion::Dismissed(notify))
        } else {
            register_springs_table().map_err(|error| JsValue::from_str(&error.to_string()))?;
            let table = springs().map_err(|error| JsValue::from_str(&error.to_string()))?;
            let role = get(table.as_ref(), "settle")?;
            let style = self
                .stage
                .owner_document()
                .and_then(|document| document.default_view())
                .and_then(|view| view.get_computed_style(&self.stage).ok().flatten());
            let spring = resolve_motion(&role, None, || theme_tempo(style.as_ref()))?;
            self.dismiss_phase.set(DismissPhase::Returning);
            (ZoomTransform::IDENTITY, spring, Completion::Returned)
        };
        self.stage.set_attribute(ZOOM_DISMISSING_ATTRIBUTE, "")?;
        self.target = target;
        self.set_zoomed(geometry.is_zoomed(target));
        let mut velocities = [None; 6];
        velocities[Property::X.index()] = Some(velocity.x);
        velocities[Property::Y.index()] = Some(velocity.y);
        self.start_with_completion(
            Motion::Animate {
                targets: values(target),
                velocities,
                spring: Some(spring),
            },
            CallOptions {
                is_touch_release: true,
                crossfade_as: is_committed.then_some(CrossfadeRole::Exit),
                ..CallOptions::default()
            },
            completion,
        )
    }

    pub(super) fn reset_answered_dismissal(&mut self) -> Result<(), JsValue> {
        if !self.is_leaving() {
            return Ok(());
        }
        self.catch()?;
        self.write(ZoomTransform::IDENTITY)
    }

    fn settle(
        &mut self,
        geometry: ZoomGeometry,
        target: ZoomTransform,
        is_touch_release: bool,
    ) -> Result<(), JsValue> {
        let from = self.current();
        self.catch()?;
        self.target = target;
        self.set_zoomed(geometry.is_zoomed(target));
        if from == target {
            return Ok(());
        }
        register_springs_table().map_err(|error| JsValue::from_str(&error.to_string()))?;
        let table = springs().map_err(|error| JsValue::from_str(&error.to_string()))?;
        let spring = get(table.as_ref(), "settle")?;
        self.start(
            Motion::Animate {
                targets: values(target),
                velocities: [None; 6],
                spring: Some(spring),
            },
            CallOptions {
                is_touch_release,
                ..CallOptions::default()
            },
        )
    }

    pub(super) fn toggle(
        &mut self,
        client: Option<Point>,
        is_touch_release: bool,
    ) -> Result<(), JsValue> {
        let Some(geometry) = self.measure() else {
            return Ok(());
        };
        let (from, point) = match client {
            Some(client) => (self.current(), client.delta_from(self.origin)),
            None => (
                self.target,
                Point::new(geometry.size.width / 2.0, geometry.size.height / 2.0),
            ),
        };
        self.settle(
            geometry,
            geometry.zoom_target(from, point),
            is_touch_release,
        )
    }

    pub(super) fn fit(&mut self) -> Result<(), JsValue> {
        let Some(geometry) = self.measure() else {
            return Ok(());
        };
        self.settle(geometry, ZoomTransform::IDENTITY, false)
    }

    pub(super) fn pan_by(&mut self, dx: f64, dy: f64) -> Result<(), JsValue> {
        let Some(geometry) = self.measure() else {
            return Ok(());
        };
        if !self.is_zoomed {
            return Ok(());
        }
        let target = geometry.resting(ZoomTransform {
            x: self.target.x + dx,
            y: self.target.y + dy,
            ..self.target
        });
        self.settle(geometry, target, false)
    }

    pub(super) fn resize(&mut self) -> Result<(), JsValue> {
        let before = self.geometry;
        let Some(after) = self.measure() else {
            return Ok(());
        };
        if let Some(before) = before.filter(|_| self.is_zoomed) {
            let target = after.resized(before, self.target);
            self.catch()?;
            self.write(target)?;
        }
        Ok(())
    }

    pub(super) fn fitted_bounds(&self) -> Option<Bounds> {
        self.geometry.map(|geometry| Bounds {
            origin: self.origin,
            size: geometry.fitted,
        })
    }

    pub(super) fn release_caught(&mut self, client: Point) -> Result<(), JsValue> {
        let Some(geometry) = self.measure() else {
            return Ok(());
        };
        let shown = self.current();
        let target = geometry.release_target(shown, client.delta_from(self.origin));
        if target.scale == shown.scale {
            self.coast(Point::default())
        } else {
            self.settle(geometry, target, true)
        }
    }

    pub(super) fn coast(&mut self, velocity: Point) -> Result<(), JsValue> {
        self.catch()?;
        let Some(geometry) = self.measure() else {
            return Ok(());
        };
        let from = self.current();
        if from.scale < geometry.min_scale || from.scale > geometry.max_scale {
            let centre = Point::new(
                self.origin.x + geometry.size.width / 2.0,
                self.origin.y + geometry.size.height / 2.0,
            );
            return self.release_caught(centre);
        }
        let [x, y] = geometry.ranges(from.scale);
        let velocity = [
            if x.0 == x.1 { 0.0 } else { velocity.x },
            if y.0 == y.1 { 0.0 } else { velocity.y },
        ];
        let rest = |value: f64, speed: f64, (min, max): (f64, f64)| -> Result<f64, JsValue> {
            if value < min || value > max {
                return Ok(value.clamp(min, max));
            }
            decay_rest_distance(speed, NORMAL_DECELERATION_RATE)
                .map(|distance| (value + distance).clamp(min, max))
                .map_err(|error| JsValue::from_str(&error.to_string()))
        };
        self.target = ZoomTransform {
            x: rest(from.x, velocity[0], x)?,
            y: rest(from.y, velocity[1], y)?,
            scale: from.scale,
        };
        self.set_zoomed(geometry.is_zoomed(from));
        let style = self
            .stage
            .owner_document()
            .and_then(|document| document.default_view())
            .and_then(|view| view.get_computed_style(&self.stage).ok().flatten());
        let curves = coast_with_roles(
            |axis, _| match axis {
                Translation::X => from.x,
                Translation::Y => from.y,
            },
            velocity.map(Some),
            CoastOptions {
                bounds: [
                    Some(CoastBounds { min: x.0, max: x.1 }),
                    Some(CoastBounds { min: y.0, max: y.1 }),
                ],
                ..CoastOptions::default()
            },
            None,
            || theme_tempo(style.as_ref()),
            |axis| match axis {
                Translation::X => Property::X.threshold(),
                Translation::Y => Property::Y.threshold(),
            },
        )
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let mut play = from_fn(|_| None);
        for (property, curve) in [Property::X, Property::Y].into_iter().zip(curves) {
            if let Some(curve) = curve {
                let mut sampled =
                    PlayCurve::new(curve.duration, Rc::new(move |time| curve.sample(time)))
                        .map_err(|_| JsValue::from_str("Lightbox coast has an invalid duration"))?;
                sampled.is_transition = curve.is_transition();
                play[property.index()] = Some(sampled);
            }
        }
        // A coast is the person's own momentum, including under reduced motion.
        self.start(
            Motion::Play {
                curves: play,
                is_decay: true,
            },
            CallOptions::default(),
        )
    }
}

impl Drop for ZoomCore {
    fn drop(&mut self) {
        self.generation.set(self.generation.get().wrapping_add(1));
        let mut reset = values(ZoomTransform::IDENTITY);
        reset[Property::Opacity.index()] = Some(1.0);
        let reset_result = self.animator.set(reset, false);
        let dispose_result = self.animator.dispose(false);
        let _ = self.stage.remove_attribute("data-zoomed");
        let _ = self.stage.remove_attribute("aria-pressed");
        let _ = self.stage.remove_attribute(ZOOM_DISMISSING_ATTRIBUTE);
        if reset_result.is_err() || dispose_result.is_err() {
            web_sys::console::error_1(&JsValue::from_str(
                "Lightbox could not release its photo motion",
            ));
        }
    }
}

fn values(transform: ZoomTransform) -> PartialValues {
    let mut values = [None; 6];
    values[Property::X.index()] = Some(transform.x);
    values[Property::Y.index()] = Some(transform.y);
    values[Property::ScaleX.index()] = Some(transform.scale);
    values[Property::ScaleY.index()] = Some(transform.scale);
    values
}
