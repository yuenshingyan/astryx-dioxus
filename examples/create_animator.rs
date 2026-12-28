//! Dioxus mount for the animator recipe and browser probes.
#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;

use astryx_dioxus::STYLES;

#[cfg(target_arch = "wasm32")]
#[path = "../src/motion/decay.rs"]
mod decay;
#[cfg(target_arch = "wasm32")]
#[path = "showcase/create_animator/deck.rs"]
mod deck;
#[cfg(target_arch = "wasm32")]
#[path = "../src/motion/uikit/scroll/constants.rs"]
mod scroll;
#[cfg(target_arch = "wasm32")]
#[path = "../src/motion/spring.rs"]
mod spring;

const FIGTREE: Asset = asset!("/assets/fonts/Figtree-latin.woff2");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    #[cfg(target_arch = "wasm32")]
    let mounted = use_hook(|| Rc::new(RefCell::new(None)));
    #[cfg(target_arch = "wasm32")]
    {
        let cleanup = mounted.clone();
        use_drop(move || {
            cleanup.borrow_mut().take();
        });
    }
    rsx! {
        style { "{STYLES}" }
        style { "@font-face {{font-family:Figtree;src:url('{FIGTREE}') format('woff2');font-style:normal;font-weight:300 900;font-display:swap;}}" }
        // Match the original documentation application's native-control context.
        // These caller-owned styles do not add paint or layout to the factory.
        style { "
            html, body {{ margin:0; background:white; }}
            main {{ font-family:var(--font-family-body); line-height:1.5; color:var(--color-text-primary);
                -webkit-font-smoothing:antialiased; -moz-osx-font-smoothing:grayscale; }}
            #factory-deck-stage {{ display:grid; place-items:center; width:360px; margin-left:420px;
                background:var(--color-background-surface); }}
            #factory-deck-wrapper, #factory-deck-wrapper * {{ box-sizing:border-box; border:0 solid currentColor; }}
            #factory-discard {{ display:block; font:inherit; color:inherit; margin:0; padding:0;
                border:0 solid currentColor; background:transparent; cursor:pointer; appearance:button; }}
            #factory-a, #factory-b {{ position:absolute;left:0;top:40px;width:48px;height:64px;background:#3366cc;border-radius:6px; }}
            #factory-b {{top:140px;}}
        " }
        main {
            "data-astryx-theme": "neutral",
            onmounted: move |_| {
                #[cfg(target_arch = "wasm32")]
                {
                    mounted.borrow_mut().take();
                    match browser::Fixture::mount() {
                        Ok(fixture) => *mounted.borrow_mut() = Some(fixture),
                        Err(error) => astryx_dioxus::dev_warn("Animator fixture", &format!("Could not mount: {error:?}")),
                    }
                }
            },
            div { id: "factory-a" }
            div { id: "factory-b" }
            div { id: "factory-deck-stage",
                div { id: "factory-deck-wrapper", style: "display:grid;gap:16px;padding:16px;max-width:360px",
                    div { id: "factory-table", style: "height:200px;display:grid;place-items:center" }
                    button { id: "factory-discard", r#type: "button", "Discard the top card" }
                }
            }
            section { style: "margin-left:420px;margin-top:32px",
                button { id: "factory-exit-control", r#type: "button", "Remove focused example" }
                div { id: "factory-exit", style: "width:180px;height:80px;background:lightblue",
                    button { id: "factory-exit-descendant", r#type: "button", "Press Delete to remove this example" }
                }
                output { id: "factory-exit-status" }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::{Cell, RefCell};
    use std::f64::consts::TAU;
    use std::rc::{Rc, Weak};

    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::js_sys::futures::{future_to_promise, spawn_local};
    use web_sys::js_sys::{Object, Promise, Reflect};
    use web_sys::{FocusOptions, HtmlElement, KeyboardEvent, Window};

    use astryx_dioxus::{
        AnimatorFuture, AnimatorHandle, AnimatorOptions, AnimatorSnapshot, AnimatorValues,
        create_animator,
    };

    use super::decay::Decay;
    use super::deck::{Deck, Listener, animator_error, document, node};
    use super::scroll::NORMAL_DECELERATION_RATE;
    use super::spring::Spring;

    const GLOBAL: &str = "__animatorFactory";

    pub(super) struct Fixture(Rc<State>);

    struct State {
        view: Window,
        deck: RefCell<Option<Deck>>,
        exit: RefCell<Option<Exit>>,
        handles: RefCell<Vec<AnimatorHandle>>,
    }

    impl Fixture {
        pub(super) fn mount() -> Result<Self, JsValue> {
            let doc = document()?;
            let view = doc
                .default_view()
                .ok_or_else(|| JsValue::from_str("The test document has no window"))?;
            let state = Rc::new(State {
                view,
                deck: RefCell::new(Some(Deck::mount()?)),
                exit: RefCell::new(Some(Exit::mount()?)),
                handles: RefCell::new(Vec::new()),
            });
            let fixture = Self(state);
            let probe = factory_object(Rc::downgrade(&fixture.0))?;
            set(fixture.0.view.unchecked_ref(), GLOBAL, &probe)?;
            Ok(fixture)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            self.0.cleanup();
        }
    }

    impl State {
        fn cleanup(&self) {
            self.exit.borrow_mut().take();
            self.deck.borrow_mut().take();
            for handle in self.handles.borrow_mut().drain(..) {
                let _ = handle.destroy();
            }
            let _ = Reflect::delete_property(self.view.unchecked_ref::<Object>(), &GLOBAL.into());
        }
    }

    struct Exit {
        animator: AnimatorHandle,
        is_live: Rc<Cell<bool>>,
        _listeners: Vec<Listener>,
    }

    impl Exit {
        fn mount() -> Result<Self, JsValue> {
            let doc = document()?;
            let element = node(&doc, "factory-exit")?;
            let descendant = node(&doc, "factory-exit-descendant")?;
            let control = node(&doc, "factory-exit-control")?;
            let status = node(&doc, "factory-exit-status")?;
            let animator = create_animator().map_err(animator_error)?;
            let is_live = Rc::new(Cell::new(true));
            let mut mounted = Self {
                animator,
                is_live,
                _listeners: Vec::new(),
            };
            mounted
                .animator
                .attach(Some(&element))
                .map_err(animator_error)?;
            let is_exiting = Cell::new(false);
            let handle = mounted.animator.clone();
            let live = mounted.is_live.clone();
            let focus = control.clone();
            let exit = Rc::new(move || {
                if is_exiting.replace(true) {
                    return;
                }
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = focus.focus_with_options(&options);
                let leaving = handle.animate(
                    AnimatorValues {
                        x: Some(400.0),
                        opacity: Some(0.0),
                        ..AnimatorValues::default()
                    },
                    AnimatorOptions::default(),
                );
                let (handle, live, element, status) = (
                    handle.clone(),
                    live.clone(),
                    element.clone(),
                    status.clone(),
                );
                spawn_local(async move {
                    if leaving.await.is_ok() && live.get() {
                        let _ = handle.destroy();
                        element.remove();
                        status.set_text_content(Some("Example removed"));
                    }
                });
            });
            let click = exit.clone();
            mounted
                ._listeners
                .push(Listener::add(control.as_ref(), "click", move |_| click())?);
            mounted._listeners.push(Listener::add(
                descendant.as_ref(),
                "keydown",
                move |event| {
                    if event
                        .dyn_ref::<KeyboardEvent>()
                        .is_some_and(|key| key.key() == "Delete")
                    {
                        event.prevent_default();
                        exit();
                    }
                },
            )?);
            Ok(mounted)
        }
    }

    impl Drop for Exit {
        fn drop(&mut self) {
            self._listeners.clear();
            self.is_live.set(false);
            let _ = self.animator.destroy();
        }
    }

    macro_rules! bind {
        ($object:expr, $name:literal, $signature:ty, $callback:expr) => {
            set(
                &$object,
                $name,
                &Closure::<$signature>::own_aborting($callback).into_js_value(),
            )?
        };
    }

    fn factory_object(state: Weak<State>) -> Result<Object, JsValue> {
        let object = Object::new();
        let create = state.clone();
        bind!(
            object,
            "create",
            dyn FnMut(JsValue) -> Result<JsValue, JsValue>,
            move |element: JsValue| {
                let state = live(&create)?;
                let handle = create_animator().map_err(animator_error)?;
                attach(&handle, element)?;
                let probe = handle_object(&handle)?;
                state.handles.borrow_mut().push(handle);
                Ok(probe.into())
            }
        );
        let attachable = state.clone();
        bind!(
            object,
            "attachable",
            dyn FnMut() -> Result<JsValue, JsValue>,
            move || {
                let state = live(&attachable)?;
                let handle = create_animator().map_err(animator_error)?;
                let pair = Object::new();
                set(&pair, "animator", &handle_object(&handle)?.into())?;
                state.handles.borrow_mut().push(handle.clone());
                bind!(
                    pair,
                    "attach",
                    dyn FnMut(JsValue) -> Result<(), JsValue>,
                    move |element| attach(&handle, element)
                );
                Ok(pair.into())
            }
        );
        let deck_mount = state.clone();
        bind!(
            object,
            "mountDeck",
            dyn FnMut() -> Result<(), JsValue>,
            move || {
                let state = live(&deck_mount)?;
                state.deck.borrow_mut().take();
                *state.deck.borrow_mut() = Some(Deck::mount()?);
                Ok(())
            }
        );
        let deck_unmount = state.clone();
        bind!(object, "unmountDeck", dyn FnMut(), move || {
            if let Some(state) = deck_unmount.upgrade() {
                state.deck.borrow_mut().take();
            }
        });
        bind!(object, "cleanup", dyn FnMut(), move || {
            if let Some(state) = state.upgrade() {
                state.cleanup();
            }
        });
        set(&object, "spring", &spring_object()?.into())?;
        set(&object, "decay", &decay_object()?.into())?;
        let springs = Object::new();
        let state_change = Object::new();
        set(&state_change, "response", &0.55.into())?;
        set(&state_change, "dampingRatio", &1.0.into())?;
        set(&springs, "stateChange", &state_change)?;
        set(&object, "springs", &springs)?;
        Ok(object)
    }

    fn live(state: &Weak<State>) -> Result<Rc<State>, JsValue> {
        state
            .upgrade()
            .ok_or_else(|| JsValue::from_str("The animator fixture unmounted"))
    }

    fn attach(handle: &AnimatorHandle, element: JsValue) -> Result<(), JsValue> {
        if element.is_null() || element.is_undefined() {
            handle.detach().map_err(animator_error)
        } else {
            let html = element.dyn_into::<HtmlElement>()?;
            handle.attach(Some(&html)).map_err(animator_error)
        }
    }

    fn handle_object(handle: &AnimatorHandle) -> Result<Object, JsValue> {
        let object = Object::new();
        let animation = handle.clone();
        bind!(
            object,
            "animate",
            dyn FnMut(JsValue, JsValue) -> Promise,
            move |target, options: JsValue| {
                let velocity = Reflect::get(&options, &"velocity".into()).ok();
                let velocity = velocity
                    .as_ref()
                    .map_or_else(AnimatorValues::default, values);
                promise(animation.animate(values(&target), AnimatorOptions { velocity }))
            }
        );
        let decay = handle.clone();
        bind!(
            object,
            "decay",
            dyn FnMut(JsValue) -> Promise,
            move |velocity| promise(decay.decay(values(&velocity)))
        );
        let setter = handle.clone();
        bind!(
            object,
            "set",
            dyn FnMut(JsValue) -> Result<(), JsValue>,
            move |value| setter.set(values(&value)).map_err(animator_error)
        );
        let reader = handle.clone();
        bind!(
            object,
            "get",
            dyn FnMut() -> Result<JsValue, JsValue>,
            move || snapshot(reader.get().map_err(animator_error)?)
        );
        let velocity = handle.clone();
        bind!(
            object,
            "getVelocity",
            dyn FnMut() -> Result<JsValue, JsValue>,
            move || snapshot(velocity.get_velocity().map_err(animator_error)?)
        );
        let stop = handle.clone();
        bind!(
            object,
            "stop",
            dyn FnMut() -> Result<(), JsValue>,
            move || stop.stop().map_err(animator_error)
        );
        let destroy = handle.clone();
        bind!(
            object,
            "destroy",
            dyn FnMut() -> Result<(), JsValue>,
            move || destroy.destroy().map_err(animator_error)
        );
        Ok(object)
    }

    fn promise(future: AnimatorFuture) -> Promise {
        future_to_promise(async move {
            future
                .await
                .map(|()| JsValue::UNDEFINED)
                .map_err(animator_error)
        })
    }

    fn values(value: &JsValue) -> AnimatorValues {
        AnimatorValues {
            x: number(value, "x"),
            y: number(value, "y"),
            scale: number(value, "scale"),
            rotate: number(value, "rotate"),
            opacity: number(value, "opacity"),
        }
    }

    fn snapshot(value: AnimatorSnapshot) -> Result<JsValue, JsValue> {
        let object = Object::new();
        for (name, value) in [
            ("x", value.x),
            ("y", value.y),
            ("scale", value.scale),
            ("rotate", value.rotate),
            ("opacity", value.opacity),
        ] {
            set(&object, name, &value.into())?;
        }
        Ok(object.into())
    }

    fn spring_object() -> Result<Object, JsValue> {
        let object = Object::new();
        bind!(
            object,
            "toSpring",
            dyn FnMut(JsValue) -> Result<JsValue, JsValue>,
            move |description| {
                let (response, ratio) = spring_parameters(&description)?;
                let frequency = TAU / response;
                let physics = Object::new();
                set(&physics, "mass", &1.0.into())?;
                set(&physics, "stiffness", &(frequency * frequency).into())?;
                set(&physics, "damping", &(2.0 * ratio * frequency).into())?;
                Ok(physics.into())
            }
        );
        bind!(
            object,
            "solveSpring",
            dyn FnMut(JsValue, JsValue) -> Result<JsValue, JsValue>,
            move |input, movement| {
                let (response, ratio) = spring_parameters(&input)?;
                let tempo = number(&input, "tempo")
                    .filter(|tempo| *tempo > 0.0)
                    .unwrap_or(1.0);
                let curve = Spring::response(response, ratio).at_tempo(tempo).solve(
                    required(&movement, "from")?,
                    required(&movement, "to")?,
                    number(&movement, "velocity").unwrap_or(0.0),
                );
                let solution = Object::new();
                bind!(solution, "value", dyn FnMut(f64) -> f64, move |time| curve
                    .sample(time)
                    .0);
                bind!(solution, "velocity", dyn FnMut(f64) -> f64, move |time| {
                    curve.sample(time).1
                });
                bind!(
                    solution,
                    "settleTime",
                    dyn FnMut(f64) -> f64,
                    move |epsilon| curve.settle_time(epsilon)
                );
                Ok(solution.into())
            }
        );
        Ok(object)
    }

    fn spring_parameters(input: &JsValue) -> Result<(f64, f64), JsValue> {
        let (response, ratio) = if let Some(response) = number(input, "response") {
            (response, required(input, "dampingRatio")?)
        } else if let Some(duration) = number(input, "duration") {
            let bounce = required(input, "bounce")?.clamp(-0.999999, 1.0);
            (
                duration,
                if bounce >= 0.0 {
                    1.0 - bounce
                } else {
                    1.0 / (1.0 + bounce)
                },
            )
        } else {
            let mass = number(input, "mass").unwrap_or(1.0);
            let stiffness = required(input, "stiffness")?;
            let damping = required(input, "damping")?;
            let allows_overdamping = Reflect::get(input, &"allowOverdamping".into())
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let critical = 2.0 * (stiffness * mass).sqrt();
            let ratio = damping / critical;
            (
                TAU / (stiffness / mass).sqrt(),
                if allows_overdamping {
                    ratio
                } else {
                    ratio.min(1.0)
                },
            )
        };
        if response.is_finite() && response > 0.0 && ratio.is_finite() && ratio >= 0.0 {
            Ok((response, ratio))
        } else {
            Err(JsValue::from_str(
                "Invalid spring response or damping ratio",
            ))
        }
    }

    fn decay_object() -> Result<Object, JsValue> {
        let object = Object::new();
        bind!(
            object,
            "solveDecay",
            dyn FnMut(JsValue) -> Result<JsValue, JsValue>,
            move |input| {
                let from = required(&input, "from")?;
                let velocity = required(&input, "velocity")?;
                let rate = number(&input, "rate").unwrap_or(NORMAL_DECELERATION_RATE);
                if !(rate > 0.0 && rate < 1.0) {
                    return Err(JsValue::from_str("Decay rate must be in (0, 1)"));
                }
                let curve = Decay::new(from, velocity, rate);
                let result = Object::new();
                for (name, value) in [
                    ("from", from),
                    ("initialVelocity", velocity),
                    ("rate", rate),
                    ("rest", curve.rest()),
                ] {
                    set(&result, name, &value.into())?;
                }
                bind!(result, "value", dyn FnMut(f64) -> f64, move |time| curve
                    .sample(time)
                    .0);
                bind!(result, "velocity", dyn FnMut(f64) -> f64, move |time| curve
                    .sample(time)
                    .1);
                bind!(
                    result,
                    "settleTime",
                    dyn FnMut(f64) -> f64,
                    move |epsilon| curve.settle_time(epsilon)
                );
                bind!(
                    result,
                    "timeToReach",
                    dyn FnMut(f64) -> JsValue,
                    move |target| curve
                        .time_to_reach(target)
                        .map_or(JsValue::NULL, JsValue::from_f64)
                );
                Ok(result.into())
            }
        );
        Ok(object)
    }

    fn number(input: &JsValue, name: &str) -> Option<f64> {
        Reflect::get(input, &name.into())
            .ok()?
            .as_f64()
            .filter(|value| value.is_finite())
    }

    fn required(input: &JsValue, name: &str) -> Result<f64, JsValue> {
        number(input, name).ok_or_else(|| JsValue::from_str(&format!("Missing finite {name}")))
    }

    fn set(object: &Object, name: &str, value: &JsValue) -> Result<(), JsValue> {
        Reflect::set(object, &name.into(), value).and_then(|is_set| {
            if is_set {
                Ok(())
            } else {
                Err(JsValue::from_str(&format!("Could not set {name}")))
            }
        })
    }
}
