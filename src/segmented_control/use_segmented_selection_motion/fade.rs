//! The incoming lens entrance and the in-place departing surface share one task clock.

use std::rc::Rc;

use wasm_bindgen::JsValue;
use web_sys::HtmlElement;

use crate::motion::animator::browser::{CallOptions, EngineOptions, Motion, MotionEngine};
use crate::motion::animator::{PartialValues, Property};
use crate::motion::reduced_motion_plan::CrossfadeRole;
use crate::motion::role_value::browser::get;
use crate::motion::uikit::segmented::{register_segmented_table, segmented_control};

const COMPOSITOR_FADE: &str = "data-segmented-compositor-fade";

pub(super) struct FadeLayers {
    root: HtmlElement,
    incoming: MotionEngine,
    leaving: Rc<LeavingLayer>,
}

struct LeavingLayer {
    engine: MotionEngine,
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
            root: root.clone(),
            incoming: MotionEngine::new(
                Some(root),
                EngineOptions {
                    pseudo: Some("::before".into()),
                    base: [Some(0.0), None, None, Some(1.0), Some(1.0), Some(1.0)],
                    ..EngineOptions::default()
                },
            )?,
            leaving: Rc::new(LeavingLayer {
                engine: MotionEngine::new(
                    Some(root),
                    EngineOptions {
                        pseudo: Some("::after".into()),
                        initial: values(Property::Opacity, leaving_opacity),
                        base: [Some(0.0), None, None, None, None, Some(0.0)],
                        ..EngineOptions::default()
                    },
                )?,
            }),
        };
        root.set_attribute(COMPOSITOR_FADE, "")?;
        let mut arrival = values(Property::X, 0.0);
        arrival[Property::ScaleX.index()] = Some(1.0);
        arrival[Property::ScaleY.index()] = Some(1.0);
        layers.incoming.start(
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
            Box::new(report_finished),
        )?;
        let mut departure = values(Property::Opacity, 0.0);
        departure[Property::X.index()] = Some(leaving_x);
        let leaving = Rc::downgrade(&layers.leaving);
        layers.leaving.engine.start(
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
            Box::new(move |result| {
                match result {
                    Ok(true) => {
                        if let Some(layer) = leaving.upgrade() {
                            // The hidden leaving surface needs no translated native hold.
                            report(layer.engine.set(values(Property::X, 0.0), false));
                        }
                    }
                    Ok(false) => {}
                    Err(error) => report(Err(error)),
                }
            }),
        )?;
        Ok(layers)
    }
}

impl Drop for FadeLayers {
    fn drop(&mut self) {
        report(self.incoming.dispose(false));
        report(self.leaving.engine.dispose(false));
        report(self.root.remove_attribute(COMPOSITOR_FADE));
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

fn report_finished(result: Result<bool, JsValue>) {
    report(result.map(|_| ()));
}

pub(super) fn report(result: Result<(), JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_2(
            &JsValue::from_str("SegmentedControl selection fade failed"),
            &error,
        );
    }
}
