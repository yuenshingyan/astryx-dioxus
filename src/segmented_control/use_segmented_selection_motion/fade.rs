//! The incoming lens entrance and the in-place departing surface share one task clock.

use std::cell::Cell;
use std::rc::{Rc, Weak};

use wasm_bindgen::JsValue;
use web_sys::HtmlElement;

use crate::motion::animator::browser::{CallOptions, EngineOptions, Motion, MotionEngine};
use crate::motion::animator::{PartialValues, Property};
use crate::motion::reduced_motion_plan::CrossfadeRole;
use crate::motion::role_value::browser::get;
use crate::motion::uikit::segmented::{register_segmented_table, segmented_control};

const COMPOSITOR_FADE: &str = "data-segmented-compositor-fade";

pub(super) struct FadeLayers {
    layers: Rc<Layers>,
}

struct Layers {
    root: HtmlElement,
    incoming: MotionEngine,
    leaving: MotionEngine,
    completion: Cell<Completion>,
}

#[derive(Clone, Copy)]
enum Layer {
    Incoming,
    Leaving,
}

#[derive(Clone, Copy)]
enum Completion {
    Pending,
    Incoming,
    Leaving,
    Released,
}

impl Layers {
    fn finished(&self, layer: Layer, result: Result<bool, JsValue>) {
        if matches!(self.completion.get(), Completion::Released) {
            report(result.map(|_| ()));
            return;
        }
        match result {
            Ok(true) => match (self.completion.get(), layer) {
                (Completion::Pending, Layer::Incoming) => self.completion.set(Completion::Incoming),
                (Completion::Pending, Layer::Leaving) => self.completion.set(Completion::Leaving),
                (Completion::Incoming, Layer::Leaving) | (Completion::Leaving, Layer::Incoming) => {
                    self.release();
                }
                _ => {}
            },
            Ok(false) => self.release(),
            Err(error) => {
                report(Err(error));
                self.release();
            }
        }
    }

    fn release(&self) {
        if matches!(
            self.completion.replace(Completion::Released),
            Completion::Released
        ) {
            return;
        }
        // CSS already owns the landed opacity/geometry. Both layers must release
        // their parking effects as well as their visible fade tracks.
        report(self.incoming.dispose(false));
        report(self.leaving.dispose(false));
        report(self.root.remove_attribute(COMPOSITOR_FADE));
    }
}

impl FadeLayers {
    pub(super) fn play(
        root: &HtmlElement,
        leaving_x: f64,
        leaving_opacity: f64,
        is_touch_release: bool,
    ) -> Result<Self, JsValue> {
        register_segmented_table().map_err(boundary_error)?;
        let spring = get(
            segmented_control().map_err(boundary_error)?.as_ref(),
            "selectionSpring",
        )?;
        let layers = Self {
            layers: Rc::new(Layers {
                root: root.clone(),
                incoming: MotionEngine::new(
                    Some(root),
                    EngineOptions {
                        pseudo: Some("::before".into()),
                        base: [Some(0.0), None, None, Some(1.0), Some(1.0), Some(1.0)],
                        ..EngineOptions::default()
                    },
                )?,
                leaving: MotionEngine::new(
                    Some(root),
                    EngineOptions {
                        pseudo: Some("::after".into()),
                        initial: values(Property::Opacity, leaving_opacity),
                        base: [Some(0.0), None, None, None, None, Some(0.0)],
                        ..EngineOptions::default()
                    },
                )?,
                completion: Cell::new(Completion::Pending),
            }),
        };
        root.set_attribute(COMPOSITOR_FADE, "")?;
        let mut arrival = values(Property::X, 0.0);
        arrival[Property::ScaleX.index()] = Some(1.0);
        arrival[Property::ScaleY.index()] = Some(1.0);
        let incoming = Rc::downgrade(&layers.layers);
        layers.layers.incoming.start(
            Motion::Animate {
                targets: arrival,
                velocities: [None; 6],
                spring: Some(spring.clone()),
            },
            CallOptions {
                crossfade_as: Some(CrossfadeRole::Entrance),
                is_touch_release,
                ..CallOptions::default()
            },
            Box::new(|_| {}),
            Box::new(move |result| finish(&incoming, Layer::Incoming, result)),
        )?;
        let mut departure = values(Property::Opacity, 0.0);
        departure[Property::X.index()] = Some(leaving_x);
        let leaving = Rc::downgrade(&layers.layers);
        layers.layers.leaving.start(
            Motion::Animate {
                targets: departure,
                velocities: [None; 6],
                spring: Some(spring),
            },
            CallOptions {
                is_touch_release,
                ..CallOptions::default()
            },
            Box::new(|_| {}),
            Box::new(move |result| finish(&leaving, Layer::Leaving, result)),
        )?;
        Ok(layers)
    }
}

impl Drop for FadeLayers {
    fn drop(&mut self) {
        self.layers.release();
    }
}

fn finish(layers: &Weak<Layers>, layer: Layer, result: Result<bool, JsValue>) {
    if let Some(layers) = layers.upgrade() {
        layers.finished(layer, result);
    } else {
        report(result.map(|_| ()));
    }
}

fn values(property: Property, value: f64) -> PartialValues {
    let mut values = [None; 6];
    values[property.index()] = Some(value);
    values
}

fn boundary_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

pub(super) fn report(result: Result<(), JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_2(
            &JsValue::from_str("SegmentedControl selection fade failed"),
            &error,
        );
    }
}
