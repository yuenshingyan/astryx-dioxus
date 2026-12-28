use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsValue;
use web_sys::HtmlElement;

use super::create_animator::{
    AnimatorError, AnimatorFuture, AnimatorOptions, AnimatorSnapshot, AnimatorValues,
};
use crate::motion::animator::browser::{CallOptions, Curves, EngineOptions, Motion, MotionEngine};
use crate::motion::animator::{PROPERTY_COUNT, PartialValues, PlayCurve, Property, REST};
use crate::motion::coast::browser::coast_with_roles;
use crate::motion::coast::{Coast, CoastOptions, Translation};
use crate::motion::theme_tempo::theme_tempo;

#[derive(Clone)]
pub(super) struct AnimatorDom {
    engine: MotionEngine,
}

impl AnimatorDom {
    pub(super) fn new() -> Result<Self, AnimatorError> {
        MotionEngine::new(None, EngineOptions::default())
            .map(|engine| Self { engine })
            .map_err(|_| AnimatorError::InitializationFailed)
    }

    pub(super) fn animate(
        &self,
        target: AnimatorValues,
        options: AnimatorOptions,
    ) -> AnimatorFuture {
        let targets = finite_values(target);
        if self.engine.element().is_none() || targets.iter().all(Option::is_none) {
            return AnimatorFuture::ready(Ok(()));
        }
        self.start(Motion::Animate {
            targets,
            velocities: finite_values(options.velocity),
            spring: None,
        })
    }

    pub(super) fn decay(&self, velocities: AnimatorValues) -> AnimatorFuture {
        let Some(element) = self.engine.element() else {
            return AnimatorFuture::ready(Ok(()));
        };
        let velocities = finite_values(velocities);
        if velocities.iter().all(Option::is_none) {
            return AnimatorFuture::ready(Ok(()));
        }
        let result = self.decay_motions(&element, velocities);
        match result {
            Ok(motions) => self.start_many(motions),
            Err(error) => AnimatorFuture::ready(Err(error)),
        }
    }

    fn decay_motions(
        &self,
        element: &HtmlElement,
        velocities: PartialValues,
    ) -> Result<Vec<Motion>, AnimatorError> {
        let mut translations = Curves::default();
        let coasts = coast_with_roles(
            |axis, at| {
                self.engine
                    .sample(
                        match axis {
                            Translation::X => Property::X,
                            Translation::Y => Property::Y,
                        },
                        at,
                    )
                    .0
            },
            [
                velocities[Property::X.index()],
                velocities[Property::Y.index()],
            ],
            CoastOptions::default(),
            None,
            || {
                let style = element
                    .owner_document()
                    .and_then(|doc| doc.default_view())
                    .and_then(|view| view.get_computed_style(element).ok().flatten());
                theme_tempo(style.as_ref())
            },
            |axis| match axis {
                Translation::X => Property::X.threshold(),
                Translation::Y => Property::Y.threshold(),
            },
        )
        .map_err(|_| AnimatorError::OperationFailed)?;
        for (property, coast) in [Property::X, Property::Y].into_iter().zip(coasts) {
            if let Some(coast) = coast {
                let mut curve = momentum_curve(coast)?;
                curve.is_transition = coast.is_transition();
                translations[property.index()] = Some(curve);
            }
        }
        let mut others = Curves::default();
        for property in [Property::ScaleX, Property::Rotate, Property::Opacity] {
            let Some(velocity) = velocities[property.index()] else {
                continue;
            };
            let from = self.engine.sample(property, None).0;
            let curve = momentum_curve(Coast::new(
                from,
                velocity,
                property.threshold(),
                property == Property::Opacity,
            ))?;
            if property == Property::ScaleX {
                others[Property::ScaleY.index()] = Some(curve.clone());
            }
            others[property.index()] = Some(curve);
        }
        Ok([(translations, true), (others, false)]
            .into_iter()
            .filter(|(curves, _)| curves.iter().any(Option::is_some))
            .map(|(curves, is_decay)| Motion::Play { curves, is_decay })
            .collect())
    }

    fn start_many(&self, motions: Vec<Motion>) -> AnimatorFuture {
        if motions.is_empty() {
            return AnimatorFuture::ready(Ok(()));
        }
        let (future, done) = AnimatorFuture::pending();
        let completion = Rc::new(RefCell::new(MovingCompletion {
            remaining: motions.len(),
            done: Some(Box::new(done)),
        }));
        for motion in motions {
            let result = completion.clone();
            if let Err(error) = self.engine.start(
                motion,
                CallOptions::default(),
                Box::new(|_| {}),
                Box::new(move |outcome| MovingCompletion::settle(&result, outcome)),
            ) {
                MovingCompletion::settle(&completion, Err(error));
                break;
            }
        }
        future
    }

    fn start(&self, motion: Motion) -> AnimatorFuture {
        let (future, done) = AnimatorFuture::pending();
        if self
            .engine
            .start(
                motion,
                CallOptions::default(),
                Box::new(|_| {}),
                Box::new(move |result| done(result.is_ok())),
            )
            .is_err()
        {
            return AnimatorFuture::ready(Err(AnimatorError::OperationFailed));
        }
        future
    }

    pub(super) fn set(&self, values: AnimatorValues) -> Result<(), AnimatorError> {
        if self.engine.element().is_none() {
            return Ok(());
        }
        self.engine
            .set(finite_values(values), true)
            .map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn get(&self, is_velocity: bool) -> Result<AnimatorSnapshot, AnimatorError> {
        let [x, y, rotate, scale, _, opacity] = self.engine.snapshot(is_velocity);
        Ok(AnimatorSnapshot {
            x,
            y,
            scale,
            rotate,
            opacity,
        })
    }

    pub(super) fn stop(&self) -> Result<(), AnimatorError> {
        if self.engine.element().is_none() {
            return Ok(());
        }
        self.engine
            .stop([true; PROPERTY_COUNT], None)
            .map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn destroy(&self) -> Result<(), AnimatorError> {
        self.engine
            .dispose(true)
            .map_err(|_| AnimatorError::OperationFailed)
    }

    pub(super) fn attach(&self, element: Option<&HtmlElement>) -> Result<(), AnimatorError> {
        let previous = self.engine.element();
        if previous.as_ref() == element {
            return Ok(());
        }
        if previous.is_some() {
            // The old node keeps its presented values. Only the model for the
            // next attachment returns to rest, as in createAttachableAnimator.
            self.engine
                .stop([true; PROPERTY_COUNT], None)
                .and_then(|()| self.engine.attach(None))
                .and_then(|()| self.engine.set(REST.map(Some), false))
                .map_err(|_| AnimatorError::AttachmentFailed)?;
        }
        self.engine
            .attach(element)
            .map_err(|_| AnimatorError::AttachmentFailed)
    }
}

type CompleteMotion = Box<dyn FnOnce(bool)>;

struct MovingCompletion {
    remaining: usize,
    done: Option<CompleteMotion>,
}

impl MovingCompletion {
    fn settle(owner: &Rc<RefCell<Self>>, result: Result<bool, JsValue>) {
        let completion = {
            let mut owner = owner.borrow_mut();
            if owner.done.is_none() {
                return;
            }
            owner.remaining = owner.remaining.saturating_sub(1);
            match result {
                Err(_) => owner.done.take().map(|done| (done, false)),
                Ok(completed) if !completed || owner.remaining == 0 => {
                    owner.done.take().map(|done| (done, true))
                }
                Ok(_) => None,
            }
        };
        // Completion can wake caller code that starts or stops another operation.
        if let Some((done, is_success)) = completion {
            done(is_success);
        }
    }
}

fn momentum_curve(coast: Coast) -> Result<PlayCurve, AnimatorError> {
    PlayCurve::new(coast.duration, Rc::new(move |time| coast.sample(time)))
        .map_err(|_| AnimatorError::OperationFailed)
}

fn finite_values(values: AnimatorValues) -> PartialValues {
    [
        values.x,
        values.y,
        values.rotate,
        values.scale,
        values.scale,
        values.opacity,
    ]
    .map(|value| value.filter(|value| value.is_finite()))
}
