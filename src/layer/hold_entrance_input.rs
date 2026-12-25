//! Presentation-only adaptation of Meta Astryx `Layer/holdEntranceInput.ts`,
//! pin 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.

#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Promise, Reflect};
use web_sys::{Element, Window};

use crate::utils::coarse_pointer::is_coarse_pointer;

use super::input_hold::{InputHold, InputHoldScope, hold_input, on_completion};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type AnimatedElement;

    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &AnimatedElement) -> Result<Array, JsValue>;

    type AnimationEffect;

    #[wasm_bindgen(method, structural, catch, js_name = getComputedTiming)]
    fn computed_timing(this: &AnimationEffect) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(extends = Window)]
    type EntranceWindow;

    // Keep the browser's native delay conversion, including fractional caps.
    #[wasm_bindgen(method, structural, catch, js_name = setTimeout)]
    fn set_timeout(this: &EntranceWindow, callback: &Function, delay: f64) -> Result<i32, JsValue>;
}

/// One opening's input hold and optional cap. Drop before closing, reopening,
/// or changing either the owner element or the animated target.
#[must_use = "dropping the guard releases the entrance input hold"]
pub(crate) struct EntranceInputHold {
    _hold: InputHold,
    _cap: Option<Rc<RefCell<Option<Cap>>>>,
}

/// Snapshot all finite, running animations on `entrance` after native opening.
/// A coarse primary pointer is required. The hold ends when all animations
/// finish, the first rejects, the optional cap expires, or the guard is dropped.
/// Pass `layer` as `entrance` when the layer itself is animated.
pub(crate) fn hold_entrance_input(
    layer: &Element,
    entrance: &Element,
    scope: InputHoldScope,
    cap_ms: Option<f64>,
) -> Result<Option<EntranceInputHold>, JsValue> {
    if cap_ms.is_some_and(|cap| !cap.is_finite() || cap < 0.0) {
        return Err(JsValue::from_str(
            "Entrance cap must be finite and nonnegative",
        ));
    }
    // getAnimations flushes styles and captures this opening, not a future
    // opening on the same element. Unsupported browsers have no entrance.
    let Ok(animations) = entrance.unchecked_ref::<AnimatedElement>().animations() else {
        return Ok(None);
    };
    let running: Vec<_> = animations.iter().filter(is_finite_running).collect();
    let Some(view) = layer.owner_document().and_then(|doc| doc.default_view()) else {
        return Ok(None);
    };
    if running.is_empty() || !is_coarse_pointer(Some(&view)) {
        return Ok(None);
    }
    let finished: Array = running
        .iter()
        .map(|animation| property(animation, "finished"))
        .collect();
    let ended = Promise::all(finished.as_ref());
    let Some(delay) = cap_ms else {
        return Ok(Some(EntranceInputHold {
            _hold: hold_input(layer, scope, &ended)?,
            _cap: None,
        }));
    };
    let mut resolve = None;
    let capped = Promise::new(&mut |finish, _| resolve = Some(finish));
    let resolve =
        resolve.ok_or_else(|| JsValue::from_str("Entrance cap has no promise resolver"))?;
    let choices = Array::new();
    choices.push(ended.as_ref());
    choices.push(capped.as_ref());
    // Observe the real animation promises even if installing the cap or the
    // shield fails, or if the caller releases before animations settle.
    let settled = Promise::race(choices.as_ref());
    let cap = Rc::new(RefCell::new(None));
    let current = Rc::downgrade(&cap);
    on_completion(&settled, move || {
        if let Some(current) = current.upgrade() {
            let cap = current.borrow_mut().take();
            drop(cap);
        }
    })?;
    let mut timer = Cap {
        view,
        handle: None,
        resolve,
    };
    timer.handle = Some(
        timer
            .view
            .unchecked_ref::<EntranceWindow>()
            .set_timeout(&timer.resolve, delay)?,
    );
    *cap.borrow_mut() = Some(timer);
    Ok(Some(EntranceInputHold {
        _hold: hold_input(layer, scope, &settled)?,
        _cap: Some(cap),
    }))
}

fn is_finite_running(animation: &JsValue) -> bool {
    if property(animation, "playState").as_string().as_deref() != Some("running") {
        return false;
    }
    let effect = property(animation, "effect");
    effect.is_object()
        && effect
            .unchecked_ref::<AnimationEffect>()
            .computed_timing()
            .is_ok_and(|timing| {
                property(&timing, "endTime")
                    .as_f64()
                    .is_some_and(f64::is_finite)
            })
}

fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

struct Cap {
    view: Window,
    handle: Option<i32>,
    resolve: Function,
}

impl Drop for Cap {
    fn drop(&mut self) {
        if let Some(handle) = self.handle {
            self.view.clear_timeout_with_handle(handle);
        }
        // An early owner drop leaves only weak handlers on still-running
        // animations. Settle the cap branch now rather than leave it pending.
        let _ = self.resolve.call0(&JsValue::UNDEFINED);
    }
}
