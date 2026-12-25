use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, JsString, Object, Reflect};
use web_sys::{Element as DomElement, Window, window};

use super::EntryAnimationPreset;
use super::duration::milliseconds;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Window, js_name = Window)]
    type PaintWindow;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn performance(this: &PaintWindow) -> Result<PaintPerformance, JsValue>;

    type PaintPerformance;

    #[wasm_bindgen(method, structural, catch, js_name = getEntriesByName)]
    fn entries(this: &PaintPerformance, name: &str, kind: &str) -> Result<Array, JsValue>;

    #[wasm_bindgen(extends = DomElement, js_name = Element)]
    type AnimatedElement;

    #[wasm_bindgen(method, structural, catch, js_name = animate)]
    fn animate_entry(
        this: &AnimatedElement,
        keyframes: &Object,
        options: &Object,
    ) -> Result<JsValue, JsValue>;
}

#[derive(Clone, Copy)]
enum PaintState {
    Idle,
    Pending(i32),
    Complete,
}

type FrameCallback = Closure<dyn FnMut(f64)>;

struct EntryPaintGate {
    view: Option<Window>,
    state: Cell<PaintState>,
    callbacks: [RefCell<Option<FrameCallback>>; 2],
}

impl EntryPaintGate {
    fn new() -> Rc<Self> {
        let gate = Rc::new(Self {
            view: window(),
            state: Cell::new(PaintState::Idle),
            callbacks: [RefCell::new(None), RefCell::new(None)],
        });
        for index in 0..2 {
            let current = Rc::downgrade(&gate);
            gate.callbacks[index].replace(Some(Closure::<dyn FnMut(f64)>::own_aborting(
                move |_| {
                    if let Some(gate) = current.upgrade() {
                        if index == 0 {
                            gate.request_frame(1);
                        } else {
                            gate.state.set(PaintState::Complete);
                        }
                    }
                },
            )));
        }
        gate
    }

    fn request_frame(&self, index: usize) {
        if let Some(view) = &self.view
            && let Some(callback) = self.callbacks[index].borrow().as_ref()
            && let Ok(handle) = view.request_animation_frame(callback.as_ref().unchecked_ref())
        {
            self.state.set(PaintState::Pending(handle));
        }
    }

    fn arm(&self) {
        if !matches!(self.state.get(), PaintState::Idle) {
            return;
        }
        // Do not infer eligibility before the root's initial component snapshots,
        // even if the page painted before delayed or streamed hydration.
        let has_painted = self
            .view
            .as_ref()
            .and_then(|view| {
                view.unchecked_ref::<PaintWindow>()
                    .performance()
                    .ok()?
                    .entries("first-paint", "paint")
                    .ok()
            })
            .is_some_and(|entries| entries.length() > 0);
        if has_painted {
            self.state.set(PaintState::Complete);
        } else {
            self.request_frame(0);
        }
    }

    fn cancel(&self) {
        if let PaintState::Pending(handle) = self.state.get() {
            if let Some(view) = &self.view {
                let _ = view.cancel_animation_frame(handle);
            }
            self.state.set(PaintState::Idle);
        }
    }

    fn is_ready(&self) -> bool {
        matches!(self.state.get(), PaintState::Complete)
    }
}

impl Drop for EntryPaintGate {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub(super) fn use_paint_gate() {
    let gate = use_context_provider(EntryPaintGate::new);
    let cleanup = gate.clone();
    use_drop(move || cleanup.cancel());
    use_effect(move || gate.arm());
}

pub(super) fn is_paint_complete() -> bool {
    try_consume_context::<Rc<EntryPaintGate>>().is_some_and(|gate| gate.is_ready())
}

fn play_entry_animation(node: &DomElement, preset: EntryAnimationPreset) -> Result<(), JsValue> {
    let Some(view) = node
        .owner_document()
        .and_then(|document| document.default_view())
    else {
        return Ok(());
    };
    if !node.is_connected() || node.has_attribute("data-node-hydration") {
        return Ok(());
    }
    let Some(query) = view.match_media("(prefers-reduced-motion: reduce)")? else {
        return Ok(());
    };
    if query.matches() {
        return Ok(());
    }
    let Some(style) = view.get_computed_style(node)? else {
        return Ok(());
    };
    let duration =
        String::from(JsString::from(style.get_property_value("--duration-fast-max")?).trim());
    let easing = String::from(JsString::from(style.get_property_value("--ease-standard")?).trim());
    let Some(duration) = milliseconds(&duration) else {
        return Ok(());
    };
    if easing.is_empty() {
        return Ok(());
    }
    let keyframes = Object::new();
    Reflect::set(
        &keyframes,
        &"opacity".into(),
        &Array::of2(&0.into(), &1.into()),
    )?;
    let transform = match preset {
        EntryAnimationPreset::SlideDown => {
            Some(["translateY(calc(-1 * var(--spacing-2)))", "translateY(0)"])
        }
        EntryAnimationPreset::SlideUp => Some(["translateY(var(--spacing-2))", "translateY(0)"]),
        EntryAnimationPreset::ScaleIn => Some(["scale(0.95)", "scale(1)"]),
        EntryAnimationPreset::FadeIn => None,
    };
    if let Some([from, to]) = transform {
        Reflect::set(
            &keyframes,
            &"transform".into(),
            &Array::of2(&from.into(), &to.into()),
        )?;
    }
    let options = Object::new();
    Reflect::set(&options, &"duration".into(), &duration.into())?;
    Reflect::set(&options, &"easing".into(), &easing.into())?;
    Reflect::set(&options, &"fill".into(), &"backwards".into())?;
    node.unchecked_ref::<AnimatedElement>()
        .animate_entry(&keyframes, &options)?;
    Ok(())
}

pub(super) fn apply(preset: EntryAnimationPreset, event: &MountedEvent) {
    let data = event.data();
    if let Some(node) = data.downcast::<DomElement>() {
        // Invalid scoped timing must not prevent the caller's content mounting.
        let _ = play_entry_animation(node, preset);
    }
}
