use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::Element as DomElement;

use super::{DEFAULT_MOVE_CANCEL_PX, LongPressPoint, UseLongPressOptions};

#[wasm_bindgen(module = "/src/hooks/use_long_press/long_press_detector.js")]
extern "C" {
    type LongPressDetector;

    #[wasm_bindgen(constructor)]
    fn new(target: &DomElement, report: &JsValue) -> LongPressDetector;

    #[wasm_bindgen(method)]
    fn configure(this: &LongPressDetector, disabled: bool, delay_ms: u32, move_cancel_px: f64);

    #[wasm_bindgen(method)]
    fn disconnect(this: &LongPressDetector);
}

struct Binding {
    detector: LongPressDetector,
    _report: Closure<dyn Fn(f64, f64)>,
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.detector.disconnect();
    }
}

pub(super) fn use_binding(options: UseLongPressOptions) -> Callback<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Binding>)));
    let cleanup = binding.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });

    let report = use_callback(move |point| {
        if !options.disabled {
            options.on_long_press.call(point);
        }
    });
    let disabled = options.disabled;
    let delay = options.delay_ms.min(i32::MAX as u32);
    let tolerance = if options.move_cancel_px.is_finite() && options.move_cancel_px >= 0.0 {
        options.move_cancel_px
    } else {
        DEFAULT_MOVE_CANCEL_PX
    };

    let configured = binding.clone();
    use_effect(use_reactive(
        (&disabled, &delay, &tolerance),
        move |(disabled, delay, tolerance)| {
            if let Some(binding) = configured.borrow().as_ref() {
                binding.detector.configure(disabled, delay, tolerance);
            }
        },
    ));

    use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(target) = data.downcast::<DomElement>() else {
            return;
        };
        let callback = Closure::<dyn Fn(f64, f64)>::own_assert_unwind_safe(move |x, y| {
            report.call(LongPressPoint { x, y });
        });
        let detector = LongPressDetector::new(target, callback.as_ref());
        detector.configure(disabled, delay, tolerance);
        binding.replace(Some(Binding {
            detector,
            _report: callback,
        }));
    })
}
