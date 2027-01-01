use std::fmt::Display;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::{Error, Object, Promise, futures::future_to_promise};

use crate::animator::{
    AnimatorChannel, AnimatorFuture, AnimatorHandle, AnimatorOptions, AnimatorValues,
    create_animator,
};
use crate::motion::role_value::browser::{get, record};

fn error(error: impl Display) -> JsValue {
    Error::new(&error.to_string()).into()
}

fn values(input: &JsValue) -> AnimatorValues {
    [
        ("x", AnimatorChannel::X),
        ("y", AnimatorChannel::Y),
        ("scale", AnimatorChannel::Scale),
        ("rotate", AnimatorChannel::Rotate),
        ("opacity", AnimatorChannel::Opacity),
    ]
    .into_iter()
    .fold(
        AnimatorValues::default(),
        |values, (key, channel)| match get(input, key).ok().and_then(|value| value.as_f64()) {
            Some(value) => values.with(channel, value),
            None => values,
        },
    )
}

fn completion(operation: AnimatorFuture) -> Promise {
    future_to_promise(async move { operation.await.map(|()| JsValue::UNDEFINED).map_err(error) })
}

#[wasm_bindgen]
pub struct ProbeAnimator(AnimatorHandle);

#[wasm_bindgen]
impl ProbeAnimator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<ProbeAnimator, JsValue> {
        create_animator().map(Self).map_err(error)
    }

    pub fn animate(&self, target: &JsValue, velocity: &JsValue) -> Promise {
        completion(self.0.animate(
            values(target),
            AnimatorOptions {
                velocity: values(velocity),
            },
        ))
    }

    pub fn decay(&self, velocity: &JsValue) -> Promise {
        completion(self.0.decay(values(velocity)))
    }

    pub fn set(&self, target: &JsValue) -> Result<(), JsValue> {
        self.0.set(values(target)).map_err(error)
    }

    pub fn snapshot(&self, read_velocity: bool) -> Result<Object, JsValue> {
        let snapshot = if read_velocity {
            self.0.get_velocity()
        } else {
            self.0.get()
        }
        .map_err(error)?;
        record([
            ("x", snapshot.x.into()),
            ("y", snapshot.y.into()),
            ("scale", snapshot.scale.into()),
            ("rotate", snapshot.rotate.into()),
            ("opacity", snapshot.opacity.into()),
        ])
    }

    pub fn stop(&self) -> Result<(), JsValue> {
        self.0.stop().map_err(error)
    }

    pub fn destroy(&self) -> Result<(), JsValue> {
        self.0.destroy().map_err(error)
    }

    pub fn attach(&self, element: &JsValue) -> Result<(), JsValue> {
        self.0
            .attach((!element.is_null_or_undefined()).then(|| element.unchecked_ref()))
            .map_err(error)
    }
}
