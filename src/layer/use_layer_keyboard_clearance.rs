//! Native clearance controller from Astryx `Layer/useLayerKeyboardClearance.ts`.
//! See `THIRD_PARTY_NOTICES.md`. Geometry updates never render a component.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CssStyleDeclaration, Element, Event, HtmlElement, Window};

use crate::keyboard::keyboard_height::{
    KeyboardTask, get_keyboard_height, keyboard_now, report_keyboard_error,
};
use crate::keyboard::keyboard_layout_guide::{
    KeyboardGuideSubscription, get_keyboard_layout_guide,
};
use crate::keyboard::keyboard_model::{KeyboardProfile, KeyboardTransition};
use crate::motion::uikit::timing::timing;
use crate::utils::browser_click_wait::{BrowserClickWait, await_browser_click};
use crate::utils::input_stream::{
    InputClaim, InputListenerOptions, InputSubscription, InputSubscriptionOptions, listen_input,
    subscribe_input,
};
use crate::utils::layout_viewport::{layout_viewport_height, number, property};

pub(crate) use super::layer_keyboard_clearance::{
    LAYER_ANCHORED_ATTRIBUTE, LAYER_KEYBOARD_CLEARANCE_PX, keyboard_clearance_cap,
};
use super::layer_touch::keyboard_lift_style;
use super::settled_box::{bounding_box, settled_box};

pub(crate) const LAYER_KEYBOARD_CAP_PROPERTY: &str = "--_layer-keyboard-max-block-size";
pub(crate) const LAYER_KEYBOARD_OVERFLOW_PROPERTY: &str = "--_layer-keyboard-overflow";
pub(crate) const LAYER_KEYBOARD_INSET_PROPERTY: &str = "--_layer-keyboard-inset-block-end";

const OWNED_PROPERTIES: [&str; 5] = [
    LAYER_KEYBOARD_CAP_PROPERTY,
    LAYER_KEYBOARD_OVERFLOW_PROPERTY,
    LAYER_KEYBOARD_INSET_PROPERTY,
    "inset-block-start",
    "inset-block-end",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct KeyboardClearance {
    pub(crate) cap: Option<f64>,
    pub(crate) lift: Option<f64>,
    pub(crate) inset: Option<f64>,
}

#[derive(Clone)]
struct OriginalStyles(Vec<(String, String)>);

impl OriginalStyles {
    fn read(style: &CssStyleDeclaration) -> Result<Self, JsValue> {
        Ok(Self(
            OWNED_PROPERTIES
                .iter()
                .map(|name| {
                    Ok((
                        style.get_property_value(name)?,
                        style.get_property_priority(name),
                    ))
                })
                .collect::<Result<_, JsValue>>()?,
        ))
    }

    fn restore_one(&self, style: &CssStyleDeclaration, index: usize) -> Result<(), JsValue> {
        let (value, priority) = &self.0[index];
        if value.is_empty() {
            style.remove_property(OWNED_PROPERTIES[index])?;
        } else {
            style.set_property_with_priority(OWNED_PROPERTIES[index], value, priority)?;
        }
        Ok(())
    }

    fn restore(&self, style: &CssStyleDeclaration) -> Result<(), JsValue> {
        // Attempt all restorations, even if one browser operation fails.
        let mut result = Ok(());
        for index in 0..OWNED_PROPERTIES.len() {
            let restored = self.restore_one(style, index);
            if result.is_ok() {
                result = restored
            }
        }
        result
    }
}

struct State {
    view: Window,
    layer: HtmlElement,
    original: OriginalStyles,
    author_style: Vec<(String, String, String)>,
    values: KeyboardClearance,
    is_closed: bool,
    person_inputs: u64,
    pressed: BTreeSet<i32>,
    layer_stops: Vec<InputSubscription>,
    release_stops: Vec<InputSubscription>,
    guide_stop: Option<KeyboardGuideSubscription>,
    pending: Option<KeyboardTask>,
    swapped: Option<KeyboardTask>,
    reveal: Option<KeyboardTask>,
    waiting: Option<BrowserClickWait>,
    deferred: Option<f64>,
    profile: Option<KeyboardProfile>,
}

/// One open layer's keyboard geometry and native subscriptions.
/// Create after showing the element. Close (or drop) before ending that open.
/// A replacement in the same document is followed without resetting held inset.
pub(crate) struct LayerKeyboardClearance(Rc<RefCell<State>>);

impl LayerKeyboardClearance {
    pub(crate) fn new(layer: &HtmlElement) -> Result<Self, JsValue> {
        let view = layer
            .owner_document()
            .and_then(|document| document.default_view())
            .ok_or_else(|| JsValue::from_str("Keyboard clearance needs a layer in a window"))?;
        let original = OriginalStyles::read(&layer.style())?;
        let guide = get_keyboard_layout_guide(&view)?;
        let controller = Self(Rc::new(RefCell::new(State {
            view: view.clone(),
            layer: layer.clone(),
            original,
            author_style: Vec::new(),
            values: KeyboardClearance::default(),
            is_closed: false,
            person_inputs: 0,
            pressed: BTreeSet::new(),
            layer_stops: Vec::new(),
            release_stops: Vec::new(),
            guide_stop: None,
            pending: None,
            swapped: None,
            reveal: None,
            waiting: None,
            deferred: None,
            profile: guide.profile(),
        })));
        apply_values(&controller.0, KeyboardClearance::default())?;
        controller.0.borrow_mut().layer_stops = layer_listeners(&controller.0, layer)?;
        let weak = Rc::downgrade(&controller.0);
        let stop = guide.subscribe(move |transition| {
            if let Some(state) = weak.upgrade() {
                let view = state.borrow().view.clone();
                report_keyboard_error(&view, on_transition(&state, transition));
            }
        })?;
        controller.0.borrow_mut().guide_stop = Some(stop);
        // Native styles can be committed synchronously: no render/flush boundary
        // is needed, and the first painted open frame is already capped.
        let inset = get_keyboard_height(&view)?;
        if inset > 0.0 {
            avoid(&controller.0, inset)?
        }
        Ok(controller)
    }

    pub(crate) fn clearance(&self) -> KeyboardClearance {
        self.0.borrow().values
    }

    pub(crate) fn set_author_style(&self, css: &str) -> Result<(), JsValue> {
        let document = self
            .0
            .borrow()
            .layer
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Layer has no document for style composition"))?;
        let scratch = document.create_element("span")?;
        let style = scratch.unchecked_ref::<HtmlElement>().style();
        style.set_css_text(css);
        let declarations = (0..style.length())
            .map(|index| {
                let name = style.item(index);
                Ok((
                    name.clone(),
                    style.get_property_value(&name)?,
                    style.get_property_priority(&name),
                ))
            })
            .collect::<Result<Vec<_>, JsValue>>()?;
        {
            let mut state = self.0.borrow_mut();
            state.original = OriginalStyles::read(&style)?;
            state.author_style = declarations;
        }
        apply_values(&self.0, self.clearance())
    }

    pub(crate) fn follow_layer_element(&self, layer: &HtmlElement) -> Result<(), JsValue> {
        {
            let state = self.0.borrow();
            if state.is_closed {
                return Err(JsValue::from_str("Keyboard clearance is closed"));
            }
            if state.layer == *layer {
                return Ok(());
            }
            if state.layer.owner_document() != layer.owner_document() {
                return Err(JsValue::from_str(
                    "A replacement layer must belong to the same document",
                ));
            }
        }
        let original = OriginalStyles::read(&layer.style())?;
        let stops = layer_listeners(&self.0, layer)?;
        let (old_layer, old_original, values, view) = {
            let mut state = self.0.borrow_mut();
            let old_layer = state.layer.clone();
            let old_original = state.original.clone();
            state.layer_stops.clear();
            state.layer = layer.clone();
            state.original = original;
            state.layer_stops = stops;
            (old_layer, old_original, state.values, state.view.clone())
        };
        let restored = old_original.restore(&old_layer.style());
        let applied = apply_values(&self.0, values);
        restored.and(applied)?;
        if self.0.borrow().swapped.is_some() || get_keyboard_height(&view)? <= 0.0 {
            return Ok(());
        }
        let weak = Rc::downgrade(&self.0);
        let frame = KeyboardTask::frame(&view, move || {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().swapped = None;
                if state.borrow().is_closed || state.borrow().pending.is_some() {
                    return;
                }
                let view = state.borrow().view.clone();
                let result =
                    get_keyboard_height(&view).and_then(|inset| avoid_or_defer(&state, inset));
                report_keyboard_error(&view, result);
            }
        })?;
        self.0.borrow_mut().swapped = Some(frame);
        Ok(())
    }

    /// Idempotent: restores private styles and releases every listener and task.
    pub(crate) fn close(&mut self) -> Result<(), JsValue> {
        let (layer, original) = {
            let mut state = self.0.borrow_mut();
            if state.is_closed {
                return Ok(());
            }
            state.is_closed = true;
            state.layer_stops.clear();
            state.release_stops.clear();
            state.guide_stop = None;
            state.pending = None;
            state.swapped = None;
            state.reveal = None;
            state.waiting = None;
            state.deferred = None;
            state.pressed.clear();
            state.values = KeyboardClearance::default();
            (state.layer.clone(), state.original.clone())
        };
        original.restore(&layer.style())
    }
}

impl Drop for LayerKeyboardClearance {
    fn drop(&mut self) {
        let view = self.0.borrow().view.clone();
        report_keyboard_error(&view, self.close());
    }
}

fn apply_values(state: &Rc<RefCell<State>>, values: KeyboardClearance) -> Result<(), JsValue> {
    let (layer, original, author_style) = {
        let state = state.borrow();
        if state.is_closed {
            return Ok(());
        }
        (
            state.layer.clone(),
            state.original.clone(),
            state.author_style.clone(),
        )
    };
    let style = layer.style();
    style.set_property(
        LAYER_KEYBOARD_CAP_PROPERTY,
        &values
            .cap
            .map_or_else(|| "100vh".to_owned(), |cap| format!("{cap}px")),
    )?;
    style.set_property(
        LAYER_KEYBOARD_OVERFLOW_PROPERTY,
        if values.cap.is_some() {
            "auto"
        } else {
            "visible"
        },
    )?;
    if let Some(inset) = values.inset {
        style.set_property(LAYER_KEYBOARD_INSET_PROPERTY, &format!("{inset}px"))?;
    } else {
        style.remove_property(LAYER_KEYBOARD_INSET_PROPERTY)?;
    }
    if let Some((start, end)) = keyboard_lift_style(values.lift) {
        style.set_property("inset-block-start", &format!("{start}px"))?;
        style.set_property("inset-block-end", &format!("{end}px"))?;
    } else {
        original.restore_one(&style, 3)?;
        original.restore_one(&style, 4)?;
    }
    // The public render contract merges caller declarations last, including
    // physical insets and shorthands that overlap the generated logical lift.
    for (name, value, priority) in author_style {
        style.set_property_with_priority(&name, &value, &priority)?;
    }
    state.borrow_mut().values = values;
    Ok(())
}

fn commit(
    state: &Rc<RefCell<State>>,
    cap: Option<f64>,
    inset: Option<f64>,
    lift: Option<f64>,
) -> Result<(), JsValue> {
    let values = KeyboardClearance { cap, lift, inset };
    if state.borrow().values != values {
        apply_values(state, values)?
    }
    Ok(())
}

fn commit_cap(state: &Rc<RefCell<State>>, cap: Option<f64>) -> Result<(), JsValue> {
    let inset = state.borrow().values.inset;
    commit(state, cap, inset, None)
}

fn cap_for(state: &Rc<RefCell<State>>, inset: f64) -> Result<bool, JsValue> {
    let held = state
        .borrow()
        .values
        .inset
        .unwrap_or(0.0)
        .max(if inset > 0.0 {
            inset + LAYER_KEYBOARD_CLEARANCE_PX
        } else {
            0.0
        });
    commit(state, None, (held > 0.0).then_some(held), None)?;
    if inset <= 0.0 {
        return Ok(false);
    }
    let (layer, view) = {
        let state = state.borrow();
        (state.layer.clone(), state.view.clone())
    };
    let viewport = layout_viewport_height(&view)?;
    let box_ = settled_box(&layer)?;
    let Some(height) = keyboard_clearance_cap(box_, viewport, inset) else {
        return Ok(false);
    };
    commit_cap(state, Some(height))?;
    let placed = settled_box(&layer)?;
    if placed.top > box_.top + 1.0 && (placed.bottom() - box_.bottom()).abs() > 1.0 {
        let held = state.borrow().values.inset;
        commit(state, Some(height), held, Some(placed.top - box_.top))?;
        if (settled_box(&layer)?.top - box_.top).abs() > 1.0 {
            commit_cap(state, Some(height))?;
            if let Some(again) = keyboard_clearance_cap(placed, viewport, inset) {
                commit_cap(state, Some(again))?;
            }
        }
    }
    if settled_box(&layer)?.bottom() > viewport - inset - LAYER_KEYBOARD_CLEARANCE_PX + 1.0 {
        commit_cap(state, None)?;
        return Ok(false);
    }
    Ok(true)
}

fn avoid(state: &Rc<RefCell<State>>, inset: f64) -> Result<(), JsValue> {
    if state.borrow().is_closed {
        return Ok(());
    }
    state.borrow_mut().reveal = None;
    let layer = state.borrow().layer.clone();
    if !layer.has_attribute(LAYER_ANCHORED_ATTRIBUTE) {
        return commit(state, None, None, None);
    }
    if !cap_for(state, inset)? {
        return Ok(());
    }
    let Some(focused) = layer
        .owner_document()
        .and_then(|document| document.active_element())
        .filter(|focused| !Element::eq(focused, &layer) && layer.contains(Some(focused)))
    else {
        return Ok(());
    };
    let (view, inputs) = {
        let state = state.borrow();
        (state.view.clone(), state.person_inputs)
    };
    let weak = Rc::downgrade(state);
    let first = KeyboardTask::frame(&view, move || {
        let Some(state) = weak.upgrade() else { return };
        state.borrow_mut().reveal = None;
        if state.borrow().is_closed {
            return;
        }
        let view = state.borrow().view.clone();
        let weak = Rc::downgrade(&state);
        let second = KeyboardTask::frame(&view, move || {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().reveal = None;
                let (is_current, layer, view) = {
                    let state = state.borrow();
                    (
                        !state.is_closed && state.person_inputs == inputs,
                        state.layer.clone(),
                        state.view.clone(),
                    )
                };
                if is_current && layer.contains(Some(&focused)) {
                    report_keyboard_error(&view, keep_in_view(&layer, &focused));
                }
            }
        });
        match second {
            Ok(task) => state.borrow_mut().reveal = Some(task),
            Err(error) => report_keyboard_error(&view, Err(error)),
        }
    })?;
    state.borrow_mut().reveal = Some(first);
    Ok(())
}

fn keep_in_view(layer: &HtmlElement, target: &Element) -> Result<(), JsValue> {
    let Some(view) = layer
        .owner_document()
        .and_then(|document| document.default_view())
    else {
        return Ok(());
    };
    let mut next = target.parent_element();
    while let Some(element) = next {
        let overflow = view
            .get_computed_style(&element)?
            .map(|style| style.get_property_value("overflow-y"))
            .transpose()?
            .unwrap_or_default();
        if element.scroll_height() > element.client_height() + 1
            && matches!(overflow.as_str(), "auto" | "scroll")
        {
            let outer = bounding_box(&element)?;
            let inner = bounding_box(target)?;
            let delta = if inner.bottom() > outer.bottom() {
                inner.bottom() - outer.bottom()
            } else if inner.top < outer.top {
                inner.top - outer.top
            } else {
                0.0
            };
            // Reflect preserves subpixel scroll offsets; Element.scroll_top is i32.
            let top = number(element.as_ref(), "scrollTop")?;
            web_sys::js_sys::Reflect::set(
                element.as_ref(),
                &"scrollTop".into(),
                &(top + delta).into(),
            )?;
            return Ok(());
        }
        next = if Element::eq(&element, layer) {
            None
        } else {
            element.parent_element()
        };
    }
    Ok(())
}

fn on_transition(
    state: &Rc<RefCell<State>>,
    transition: KeyboardTransition,
) -> Result<(), JsValue> {
    if state.borrow().is_closed {
        return Ok(());
    }
    state.borrow_mut().pending = None;
    if transition.is_animated && transition.to > transition.from {
        let (view, profile) = {
            let state = state.borrow();
            (state.view.clone(), state.profile)
        };
        let duration = if profile == Some(KeyboardProfile::Chromium) {
            transition.curve.map(|curve| curve.duration_ms)
        } else {
            None
        };
        let duration = if let Some(duration) = duration {
            duration
        } else {
            let table = timing().map_err(|error| JsValue::from_str(&error.to_string()))?;
            number(table.as_ref(), "keyboardNotificationMs")?
        };
        let weak = Rc::downgrade(state);
        let task = KeyboardTask::timeout(
            &view,
            transition.start + duration - keyboard_now(&view)?,
            move || {
                if let Some(state) = weak.upgrade() {
                    state.borrow_mut().pending = None;
                    let view = state.borrow().view.clone();
                    report_keyboard_error(&view, avoid(&state, transition.to));
                }
            },
        )?;
        state.borrow_mut().pending = Some(task);
        return Ok(());
    }
    avoid_or_defer(state, transition.to)
}

fn avoid_or_defer(state: &Rc<RefCell<State>>, inset: f64) -> Result<(), JsValue> {
    if state.borrow().pressed.is_empty() {
        avoid(state, inset)
    } else {
        state.borrow_mut().deferred = Some(inset);
        Ok(())
    }
}

fn layer_listeners(
    state: &Rc<RefCell<State>>,
    layer: &HtmlElement,
) -> Result<Vec<InputSubscription>, JsValue> {
    let mut stops = Vec::new();
    for name in ["pointerdown", "touchstart", "wheel"] {
        let weak = Rc::downgrade(state);
        stops.push(listen_input(
            layer.as_ref(),
            name,
            move |event| {
                let Some(state) = weak.upgrade() else {
                    return Ok(());
                };
                if state.borrow().is_closed {
                    return Ok(());
                }
                state.borrow_mut().person_inputs += 1;
                if name == "pointerdown" {
                    handle_press(&state, &event)?
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                is_passive: true,
                ..InputListenerOptions::default()
            },
        )?);
    }
    Ok(stops)
}

fn handle_press(state: &Rc<RefCell<State>>, event: &Event) -> Result<(), JsValue> {
    let Some(id) = property(event.as_ref(), "pointerId").as_f64() else {
        return Ok(());
    };
    if state.borrow().pressed.is_empty() {
        let view = state.borrow().view.clone();
        let mut stops = Vec::new();
        for name in ["pointerup", "pointercancel"] {
            let weak = Rc::downgrade(state);
            stops.push(subscribe_input(
                &view,
                name,
                move |event| {
                    if let Some(state) = weak.upgrade() {
                        handle_release(&state, &event)?
                    }
                    Ok(InputClaim::Continue)
                },
                InputSubscriptionOptions::default(),
            )?);
        }
        state.borrow_mut().release_stops = stops;
    }
    state.borrow_mut().pressed.insert(id as i32);
    Ok(())
}

fn handle_release(state: &Rc<RefCell<State>>, event: &Event) -> Result<(), JsValue> {
    let Some(id) = property(event.as_ref(), "pointerId").as_f64() else {
        return Ok(());
    };
    if !state.borrow().pressed.contains(&(id as i32)) {
        return Ok(());
    }
    if event.type_() == "pointercancel" {
        return run_deferred(state);
    }
    if state.borrow().waiting.is_some() {
        return Ok(());
    }
    let layer = state.borrow().layer.clone();
    let weak = Rc::downgrade(state);
    let waiting = await_browser_click(&layer, move |_| {
        if let Some(state) = weak.upgrade() {
            let view = state.borrow().view.clone();
            report_keyboard_error(&view, run_deferred(&state));
        }
    })?;
    state.borrow_mut().waiting = Some(waiting);
    Ok(())
}

fn run_deferred(state: &Rc<RefCell<State>>) -> Result<(), JsValue> {
    let deferred = {
        let mut state = state.borrow_mut();
        state.waiting = None;
        state.pressed.clear();
        state.release_stops.clear();
        state.deferred.take()
    };
    if let Some(inset) = deferred {
        avoid(state, inset)?
    }
    Ok(())
}
