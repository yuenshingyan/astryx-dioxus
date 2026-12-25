use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, Window};

use super::browser::PRESS_ROOT;

#[wasm_bindgen]
extern "C" {
    type NativeElement;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeElement) -> JsValue;
    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &NativeElement, options: &Object) -> Result<Array, JsValue>;
    type AnimationEffect;
    #[wasm_bindgen(method, structural, catch, js_name = getComputedTiming)]
    fn timing(this: &AnimationEffect) -> Result<JsValue, JsValue>;
    type Promise;
    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(this: &Promise, success: &JsValue, failure: &JsValue) -> Result<(), JsValue>;
    type Performance;
    #[wasm_bindgen(method, structural)]
    fn now(this: &Performance) -> f64;
}

pub(super) fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &JsValue::from_str(name)).unwrap_or(JsValue::UNDEFINED)
}

pub(super) fn number(value: &JsValue, name: &str) -> f64 {
    property(value, name).as_f64().unwrap_or(0.0)
}

pub(super) fn now_ms(view: &Window) -> f64 {
    let performance = property(view.as_ref(), "performance");
    if performance.is_object() {
        performance.unchecked_ref::<Performance>().now()
    } else {
        web_sys::js_sys::Date::now()
    }
}

pub(super) struct Bounds {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) right: f64,
    pub(super) bottom: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

impl Bounds {
    pub(super) fn read(element: &Element) -> Self {
        let rect = element.unchecked_ref::<NativeElement>().bounds();
        Self {
            left: number(&rect, "left"),
            top: number(&rect, "top"),
            right: number(&rect, "right"),
            bottom: number(&rect, "bottom"),
            width: number(&rect, "width"),
            height: number(&rect, "height"),
        }
    }

    pub(super) fn contains(&self, x: f64, y: f64, dx: f64, dy: f64) -> bool {
        x >= self.left - dx && x <= self.right + dx && y >= self.top - dy && y <= self.bottom + dy
    }

    pub(super) fn distance(&self, x: f64, y: f64) -> f64 {
        (x - self.left - self.width / 2.0).hypot(y - self.top - self.height / 2.0)
    }
}

pub(super) struct Timer {
    view: Window,
    id: i32,
    pub(super) has_run: Rc<Cell<bool>>,
    _callback: Closure<dyn FnMut()>,
}

impl Timer {
    pub(super) fn new(view: &Window, delay: f64, run: impl FnOnce() + 'static) -> Option<Self> {
        let has_run = Rc::new(Cell::new(false));
        let finished = has_run.clone();
        let callback = Closure::once_aborting(move || {
            finished.set(true);
            run();
        });
        let id = view
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                delay as i32,
            )
            .ok()?;
        Some(Self {
            view: view.clone(),
            id,
            has_run,
            _callback: callback,
        })
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.id);
    }
}

pub(super) fn register_strength(view: &Window) {
    let css = property(view.as_ref(), "CSS");
    let register = property(&css, "registerProperty");
    let Some(register) = register.dyn_ref::<Function>() else {
        return;
    };
    let descriptor = Object::new();
    for (name, value) in [
        ("name", "--_astryx-press-strength".into()),
        ("syntax", "<number>".into()),
        ("inherits", JsValue::TRUE),
        ("initialValue", "0".into()),
    ] {
        let _ = Reflect::set(&descriptor, &JsValue::from_str(name), &value);
    }
    // Browsers keep this registration for the document lifetime.
    let _ = register.call1(&css, &descriptor);
}

pub(super) fn after_owned_animations(element: &Element, done: impl FnOnce() + 'static) {
    let options = Object::new();
    let _ = Reflect::set(&options, &"subtree".into(), &JsValue::TRUE);
    let animations = element
        .unchecked_ref::<NativeElement>()
        .animations(&options)
        .unwrap_or_default();
    let finished = Array::new();
    for animation in animations.iter() {
        if !Reflect::has(&animation, &"animationName".into()).unwrap_or(false)
            || property(&animation, "playState").as_string().as_deref() == Some("finished")
        {
            continue;
        }
        let effect = property(&animation, "effect");
        let Some(target) = property(&effect, "target").dyn_into::<Element>().ok() else {
            continue;
        };
        let is_owned = target == *element
            || target.closest(PRESS_ROOT).ok().flatten().as_ref() == Some(element);
        if is_owned
            && effect
                .unchecked_ref::<AnimationEffect>()
                .timing()
                .ok()
                .and_then(|timing| property(&timing, "endTime").as_f64())
                .is_some_and(f64::is_finite)
        {
            finished.push(&property(&animation, "finished"));
        }
    }
    let all = element
        .owner_document()
        .and_then(|document| document.default_view())
        .and_then(|view| {
            if finished.length() == 0 {
                return None;
            }
            let promise = property(view.as_ref(), "Promise");
            property(&promise, "allSettled")
                .dyn_into::<Function>()
                .ok()?
                .call1(&promise, &finished)
                .ok()
        });
    if let Some(all) = all {
        let done = Rc::new(std::cell::RefCell::new(Some(done)));
        let callback = done.clone();
        let callback = Closure::once_into_js(move || {
            if let Some(done) = callback.borrow_mut().take() {
                done();
            }
        });
        if all
            .unchecked_ref::<Promise>()
            .on_settle(&callback, &callback)
            .is_err()
            && let Some(done) = done.borrow_mut().take()
        {
            done();
        }
    } else {
        done();
    }
}
