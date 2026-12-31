//! Window keyboard guide from Astryx `keyboard/keyboardLayoutGuide.ts`.
//! See `THIRD_PARTY_NOTICES.md`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect, WeakMap};
use web_sys::{Element, EventTarget, Window};

use crate::keyboard::keyboard_height::{
    KeyboardHeightEvent, KeyboardHeightSubscription, KeyboardTask, get_keyboard_height,
    has_virtual_keyboard, is_text_entry_control, keyboard_now, report_keyboard_error,
    subscribe_keyboard_height,
};
use crate::keyboard::keyboard_model::{
    KeyboardCurve, KeyboardModel, KeyboardProfile, KeyboardTransition, KeyboardTransitionKind,
};
use crate::utils::layout_viewport::{number, property};
use crate::utils::shared_realm::{realm_value, shared_key};

type Listener = Rc<dyn Fn(KeyboardTransition)>;

struct Guide {
    view: Window,
    profile: Option<KeyboardProfile>,
    model: KeyboardModel,
    listeners: BTreeMap<u64, Listener>,
    next_id: u64,
    reports: Option<KeyboardHeightSubscription>,
    verify_timer: Option<KeyboardTask>,
    handoff_timer: Option<KeyboardTask>,
    keyboard_focus_at: f64,
}

thread_local! {
    static GUIDES: WeakMap<Window, Object> = realm_value(
        &shared_key("keyboard/keyboard-layout-guide/guides", 1),
        WeakMap::new_typed,
        |value| value.dyn_into().ok(),
    );
}

// The model and its tasks belong to the creating WASM instance. Other copies
// use only the native interface's getters and functions, never its Rust Rc.
#[derive(Clone)]
enum GuideAccess {
    Owner(Rc<RefCell<Guide>>),
    Shared { interface: Object, view: Window },
}

#[derive(Clone)]
pub(crate) struct KeyboardLayoutGuide(GuideAccess);

pub(crate) fn keyboard_profile_of(view: &Window) -> Option<KeyboardProfile> {
    has_virtual_keyboard(view).then_some(KeyboardProfile::Chromium)
}

pub(crate) fn brings_up_keyboard(target: Option<&EventTarget>) -> bool {
    let element = target.and_then(|target| target.dyn_ref::<Element>());
    is_text_entry_control(element)
        || element.is_some_and(|element| {
            element.tag_name() == "SELECT"
                && property(element.as_ref(), "disabled").as_bool() != Some(true)
        })
}

fn opens_picker_over_page(target: Option<&EventTarget>) -> bool {
    target
        .and_then(|target| target.dyn_ref::<Element>())
        .is_some_and(|element| {
            element.tag_name() == "SELECT"
                || (element.tag_name() == "INPUT"
                    && matches!(
                        property(element.as_ref(), "type").as_string().as_deref(),
                        Some("date" | "datetime-local" | "month" | "time" | "week")
                    ))
        })
}

pub(crate) fn hides_field(element: &Element) -> bool {
    matches!(
        element.tag_name().as_str(),
        "IFRAME" | "FRAME" | "OBJECT" | "EMBED"
    ) || !property(element.as_ref(), "shadowRoot").is_null()
        && !property(element.as_ref(), "shadowRoot").is_undefined()
        || element.tag_name().contains('-')
}

fn keeps_input_view(profile: Option<KeyboardProfile>, target: Option<&EventTarget>) -> bool {
    brings_up_keyboard(target)
        && !(profile == Some(KeyboardProfile::Chromium) && opens_picker_over_page(target))
}

fn awaits_hide(guide: &Guide) -> bool {
    let transition = guide.model.transition();
    let active = guide
        .view
        .document()
        .and_then(|document| document.active_element());
    transition.kind == KeyboardTransitionKind::Hide
        && transition.is_predicted
        && !keeps_input_view(guide.profile, active.as_ref().map(AsRef::as_ref))
        && !active.as_ref().is_some_and(hides_field)
}

pub(crate) fn get_keyboard_layout_guide(view: &Window) -> Result<KeyboardLayoutGuide, JsValue> {
    let interface = if let Some(interface) = GUIDES.with(|guides| guides.get_checked(view)) {
        interface
    } else {
        let guide = KeyboardLayoutGuide(GuideAccess::Owner(Rc::new(RefCell::new(Guide {
            view: view.clone(),
            profile: keyboard_profile_of(view),
            model: KeyboardModel::new(get_keyboard_height(view)?),
            listeners: BTreeMap::new(),
            next_id: 0,
            reports: None,
            verify_timer: None,
            handoff_timer: None,
            keyboard_focus_at: f64::NEG_INFINITY,
        }))));
        let interface = guide_interface(&guide, view)?;
        GUIDES.with(|guides| guides.set(view, &interface));
        interface
    };
    Ok(KeyboardLayoutGuide(GuideAccess::Shared {
        interface,
        view: view.clone(),
    }))
}

impl KeyboardLayoutGuide {
    pub(crate) fn profile(&self) -> Option<KeyboardProfile> {
        match &self.0 {
            GuideAccess::Owner(guide) => guide.borrow().profile,
            GuideAccess::Shared { interface, .. } => (property(interface.as_ref(), "profile")
                .as_string()
                .as_deref()
                == Some("chromium"))
            .then_some(KeyboardProfile::Chromium),
        }
    }

    pub(crate) fn inset(&self) -> f64 {
        match &self.0 {
            GuideAccess::Owner(guide) => guide.borrow().model.inset(),
            GuideAccess::Shared { interface, view } => match number(interface.as_ref(), "inset") {
                Ok(inset) => inset,
                Err(error) => {
                    report_keyboard_error(view, Err(error));
                    0.0
                }
            },
        }
    }

    pub(crate) fn transition(&self) -> KeyboardTransition {
        match &self.0 {
            GuideAccess::Owner(guide) => guide.borrow().model.transition(),
            GuideAccess::Shared { interface, view } => {
                transition_from_value(&property(interface.as_ref(), "transition")).unwrap_or_else(
                    || {
                        report_keyboard_error(
                            view,
                            Err(JsValue::from_str("Invalid shared keyboard transition")),
                        );
                        KeyboardModel::new(self.inset()).transition()
                    },
                )
            }
        }
    }

    pub(crate) fn presentation(&self, time: f64) -> f64 {
        match &self.0 {
            GuideAccess::Owner(guide) => guide.borrow().model.presentation(time),
            GuideAccess::Shared { interface, view } => {
                let result = property(interface.as_ref(), "presentation")
                    .dyn_into::<Function>()
                    .and_then(|present| present.call1(interface.as_ref(), &time.into()))
                    .and_then(|value| {
                        value.as_f64().ok_or_else(|| {
                            JsValue::from_str("Invalid shared keyboard presentation")
                        })
                    });
                match result {
                    Ok(inset) => inset,
                    Err(error) => {
                        report_keyboard_error(view, Err(error));
                        self.inset()
                    }
                }
            }
        }
    }

    pub(crate) fn subscribe(
        &self,
        listener: impl Fn(KeyboardTransition) + 'static,
    ) -> Result<KeyboardGuideSubscription, JsValue> {
        let guide = match &self.0 {
            GuideAccess::Owner(guide) => guide,
            GuideAccess::Shared { interface, view } => {
                let report_view = view.clone();
                let callback = Closure::<dyn Fn(JsValue)>::own_aborting(move |value| {
                    if let Some(transition) = transition_from_value(&value) {
                        listener(transition);
                    } else {
                        report_keyboard_error(
                            &report_view,
                            Err(JsValue::from_str(
                                "Invalid shared keyboard transition report",
                            )),
                        );
                    }
                });
                let subscribe: Function = property(interface.as_ref(), "subscribe").dyn_into()?;
                let stop: Function = subscribe
                    .call1(interface.as_ref(), callback.as_ref())?
                    .dyn_into()?;
                return Ok(KeyboardGuideSubscription(GuideSubscription::Shared {
                    view: view.clone(),
                    stop,
                    _callback: callback,
                }));
            }
        };
        if guide.borrow().reports.is_none() {
            let view = guide.borrow().view.clone();
            {
                let mut guide = guide.borrow_mut();
                guide.profile = keyboard_profile_of(&view);
                guide.model = KeyboardModel::new(get_keyboard_height(&view)?);
                guide.keyboard_focus_at = f64::NEG_INFINITY;
            }
            let weak = Rc::downgrade(guide);
            let subscription = subscribe_keyboard_height(&view, true, move |event| {
                if let Some(guide) = weak.upgrade() {
                    let view = guide.borrow().view.clone();
                    report_keyboard_error(&view, on_report(&guide, event));
                }
            })?;
            guide.borrow_mut().reports = Some(subscription);
        }
        let id = {
            let mut guide = guide.borrow_mut();
            let id = guide.next_id;
            guide.next_id += 1;
            guide.listeners.insert(id, Rc::new(listener));
            id
        };
        Ok(KeyboardGuideSubscription(GuideSubscription::Owner {
            guide: guide.clone(),
            id,
        }))
    }
}

enum GuideSubscription {
    Owner {
        guide: Rc<RefCell<Guide>>,
        id: u64,
    },
    Shared {
        view: Window,
        stop: Function,
        _callback: Closure<dyn Fn(JsValue)>,
    },
}

pub(crate) struct KeyboardGuideSubscription(GuideSubscription);

impl Drop for KeyboardGuideSubscription {
    fn drop(&mut self) {
        match &self.0 {
            GuideSubscription::Owner { guide, id } => {
                let mut guide = guide.borrow_mut();
                guide.listeners.remove(id);
                if guide.listeners.is_empty() {
                    guide.reports = None;
                    guide.verify_timer = None;
                    guide.handoff_timer = None;
                }
            }
            GuideSubscription::Shared { view, stop, .. } => {
                // The owner removes this exact callback before its client-side
                // closure is dropped, even if callbacks have since been replaced.
                report_keyboard_error(view, stop.call0(&JsValue::UNDEFINED).map(|_| ()));
            }
        }
    }
}

fn set(record: &Object, name: &str, value: &JsValue) {
    let _ = Reflect::set(record, &name.into(), value);
}

fn define_accessor(
    interface: &Object,
    name: &str,
    getter: impl Fn() -> JsValue + 'static,
) -> Result<(), JsValue> {
    let getter = Closure::<dyn Fn() -> JsValue>::own_aborting(getter).into_js_value();
    let descriptor = Object::new();
    set(&descriptor, "get", &getter);
    set(&descriptor, "enumerable", &true.into());
    if Reflect::define_property(interface, &name.into(), &descriptor)? {
        Ok(())
    } else {
        Err(JsValue::from_str(
            "Could not define shared keyboard guide accessor",
        ))
    }
}

fn guide_interface(guide: &KeyboardLayoutGuide, view: &Window) -> Result<Object, JsValue> {
    let interface = Object::new();
    let reader = guide.clone();
    define_accessor(&interface, "profile", move || match reader.profile() {
        Some(KeyboardProfile::Chromium) => "chromium".into(),
        None => JsValue::NULL,
    })?;
    let reader = guide.clone();
    define_accessor(&interface, "inset", move || reader.inset().into())?;
    let reader = guide.clone();
    define_accessor(&interface, "transition", move || {
        transition_value(reader.transition()).into()
    })?;

    let reader = guide.clone();
    let clock_view = view.clone();
    let presentation =
        Closure::<dyn Fn(JsValue) -> Result<f64, JsValue>>::own_aborting(move |time: JsValue| {
            let time = if time.is_undefined() {
                keyboard_now(&clock_view)?
            } else {
                time.as_f64().ok_or_else(|| {
                    JsValue::from_str("Keyboard presentation time must be a number")
                })?
            };
            Ok(reader.presentation(time))
        });
    set(&interface, "presentation", &presentation.into_js_value());

    let owner = guide.clone();
    let report_view = view.clone();
    let subscribe = Closure::<dyn Fn(Function) -> Result<JsValue, JsValue>>::own_aborting(
        move |callback: Function| {
            let view = report_view.clone();
            let subscription = owner.subscribe(move |transition| {
                report_keyboard_error(
                    &view,
                    callback
                        .call1(&JsValue::UNDEFINED, &transition_value(transition))
                        .map(|_| ()),
                );
            })?;
            let mut subscription = Some(subscription);
            let stop = Closure::<dyn FnMut()>::own_aborting(move || {
                // Taking first makes native unsubscribe idempotent and drops the
                // latest owner subscription, not an earlier callback snapshot.
                drop(subscription.take());
            });
            Ok(stop.into_js_value())
        },
    );
    set(&interface, "subscribe", &subscribe.into_js_value());
    Ok(interface)
}

fn transition_value(transition: KeyboardTransition) -> Object {
    let record = Object::new();
    let kind = match transition.kind {
        KeyboardTransitionKind::Show => "show",
        KeyboardTransitionKind::Hide => "hide",
        KeyboardTransitionKind::Change => "change",
    };
    set(&record, "kind", &kind.into());
    set(&record, "from", &transition.from.into());
    set(&record, "to", &transition.to.into());
    set(&record, "start", &transition.start.into());
    set(&record, "velocity", &transition.velocity.into());
    set(&record, "animated", &transition.is_animated.into());
    set(&record, "predicted", &transition.is_predicted.into());
    let curve = transition.curve.map(|curve| {
        let record = Object::new();
        set(&record, "durationMs", &curve.duration_ms.into());
        let points = Array::new();
        for point in curve.points {
            points.push(&point.into());
        }
        set(&record, "points", points.as_ref());
        record
    });
    set(
        &record,
        "curve",
        curve.as_ref().map_or(&JsValue::NULL, AsRef::as_ref),
    );
    record
}

fn transition_from_value(value: &JsValue) -> Option<KeyboardTransition> {
    let kind = match property(value, "kind").as_string()?.as_str() {
        "show" => KeyboardTransitionKind::Show,
        "hide" => KeyboardTransitionKind::Hide,
        "change" => KeyboardTransitionKind::Change,
        _ => return None,
    };
    let curve = property(value, "curve");
    let curve = if curve.is_null() {
        None
    } else {
        let points: Array = property(&curve, "points").dyn_into().ok()?;
        if points.length() != 4 {
            return None;
        }
        Some(KeyboardCurve {
            duration_ms: number(&curve, "durationMs").ok()?,
            points: [
                points.get(0).as_f64()?,
                points.get(1).as_f64()?,
                points.get(2).as_f64()?,
                points.get(3).as_f64()?,
            ],
        })
    };
    Some(KeyboardTransition {
        kind,
        from: number(value, "from").ok()?,
        to: number(value, "to").ok()?,
        // The initial source transition starts at negative infinity.
        start: property(value, "start")
            .as_f64()
            .filter(|start| !start.is_nan())?,
        velocity: number(value, "velocity").ok()?,
        is_animated: property(value, "animated").as_bool()?,
        is_predicted: property(value, "predicted").as_bool()?,
        curve,
    })
}

fn publish(
    guide: &Rc<RefCell<Guide>>,
    transition: Option<KeyboardTransition>,
) -> Result<(), JsValue> {
    let Some(transition) = transition else {
        return Ok(());
    };
    if transition.is_predicted {
        guide.borrow_mut().verify_timer = None;
        let view = guide.borrow().view.clone();
        let due =
            transition.start + transition.curve.map_or(0.0, |curve| curve.duration_ms) + 150.0;
        let weak = Rc::downgrade(guide);
        let timer = KeyboardTask::timeout(&view, due - keyboard_now(&view)?, move || {
            if let Some(guide) = weak.upgrade() {
                guide.borrow_mut().verify_timer = None;
                let view = guide.borrow().view.clone();
                let result = (|| {
                    let inset = get_keyboard_height(&view)?;
                    if inset > 0.5 && awaits_hide(&guide.borrow()) {
                        return Ok(());
                    }
                    let transition = guide
                        .borrow_mut()
                        .model
                        .verify(Some(inset), keyboard_now(&view)?);
                    publish(&guide, transition)
                })();
                report_keyboard_error(&view, result);
            }
        })?;
        guide.borrow_mut().verify_timer = Some(timer);
    }
    let listeners: Vec<_> = guide
        .borrow()
        .listeners
        .iter()
        .map(|(id, listener)| (*id, listener.clone()))
        .collect();
    for (id, listener) in listeners {
        if guide.borrow().listeners.contains_key(&id) {
            listener(transition)
        }
    }
    Ok(())
}

fn report_height(
    guide: &Rc<RefCell<Guide>>,
    height: f64,
    time: f64,
) -> Result<Option<KeyboardTransition>, JsValue> {
    guide.borrow_mut().handoff_timer = None;
    let (view, profile, settled, inset) = {
        let guide = guide.borrow();
        (
            guide.view.clone(),
            guide.profile,
            guide.keyboard_focus_at + 150.0,
            guide.model.inset(),
        )
    };
    let active = view
        .document()
        .and_then(|document| document.active_element());
    if profile == Some(KeyboardProfile::Chromium)
        && height < 0.5
        && inset >= 0.5
        && time < settled
        && keeps_input_view(profile, active.as_ref().map(AsRef::as_ref))
    {
        let weak = Rc::downgrade(guide);
        let timer = KeyboardTask::timeout(&view, settled - time, move || {
            if let Some(guide) = weak.upgrade() {
                guide.borrow_mut().handoff_timer = None;
                let view = guide.borrow().view.clone();
                let result = (|| {
                    let height = get_keyboard_height(&view)?;
                    let transition = guide.borrow_mut().model.report(Some(height), settled);
                    publish(&guide, transition)
                })();
                report_keyboard_error(&view, result);
            }
        })?;
        guide.borrow_mut().handoff_timer = Some(timer);
        return Ok(None);
    }
    if height > 0.5 && awaits_hide(&guide.borrow()) {
        return Ok(None);
    }
    Ok(guide.borrow_mut().model.report(Some(height), time))
}

fn on_report(guide: &Rc<RefCell<Guide>>, event: KeyboardHeightEvent) -> Result<(), JsValue> {
    let transition = match event {
        KeyboardHeightEvent::Viewport { height, time } => report_height(guide, height, time)?,
        KeyboardHeightEvent::Focus {
            is_entering,
            height: _,
            time,
            target,
            related_target,
        } => {
            let profile = guide.borrow().profile;
            if is_entering && keeps_input_view(profile, target.as_ref()) {
                let mut guide = guide.borrow_mut();
                guide.keyboard_focus_at = time;
                guide.model.focused(time)
            } else if !is_entering
                && keeps_input_view(profile, target.as_ref())
                && !keeps_input_view(profile, related_target.as_ref())
            {
                guide.borrow_mut().model.blurred(time)
            } else {
                None
            }
        }
    };
    publish(guide, transition)
}
