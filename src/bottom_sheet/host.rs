use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Document, Element, Event, EventTarget, FocusOptions, HtmlElement, KeyboardEvent, Window,
};

use super::panel::{Panel, PanelBindings, PanelElements};
use super::sheet_gestures::Gestures;
use super::stack::Stack;
use crate::motion::resolve_motion::MoveTiming;
use crate::private_attributes::reduced_motion::theme_reduces_motion;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::node_type::is_element;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = HtmlElement, js_name = HTMLDialogElement)]
    type NativeDialog;
    #[wasm_bindgen(method, structural, catch, js_name = showModal)]
    fn show_modal(this: &NativeDialog) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn show(this: &NativeDialog) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn close(this: &NativeDialog) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show_popover(this: &NativeDialog) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide_popover(this: &NativeDialog) -> Result<(), JsValue>;

    #[wasm_bindgen(extends = Element, js_name = Element)]
    type NativeSurface;
    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &NativeSurface) -> Bounds;
    #[wasm_bindgen(method, structural, js_name = getClientRects)]
    fn rects(this: &NativeSurface) -> JsValue;
    #[wasm_bindgen(method, structural, catch)]
    fn animate(
        this: &NativeSurface,
        frames: &Array,
        options: &Object,
    ) -> Result<Animation, JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = focus)]
    fn focus_preventing_scroll(this: &NativeSurface, options: &FocusOptions)
    -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn blur(this: &NativeSurface) -> Result<(), JsValue>;

    pub(super) type Bounds;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn top(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn bottom(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    fn left(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    fn right(this: &Bounds) -> f64;
    #[wasm_bindgen(method, getter, structural)]
    pub(super) fn height(this: &Bounds) -> f64;

    #[wasm_bindgen(extends = EventTarget)]
    type Animation;
    #[wasm_bindgen(method, structural)]
    fn cancel(this: &Animation);

    #[wasm_bindgen(extends = EventTarget)]
    type CloseWatcher;
    #[wasm_bindgen(method, structural)]
    fn destroy(this: &CloseWatcher);
}

pub(super) fn use_sheet_host(
    request_close: Callback<()>,
    was_initially_requested: bool,
) -> impl Fn(MountedEvent) {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let cleanup = controller.clone();
    use_drop(move || {
        let previous = cleanup.take();
        drop(previous);
    });
    move |event| {
        if let Some(root) = event.data().downcast::<Element>() {
            let previous = controller.take();
            drop(previous);
            *controller.borrow_mut() =
                Controller::new(root.clone(), request_close, was_initially_requested).ok();
        }
    }
}

struct Controller {
    stack: Rc<Stack>,
    sheet: Rc<Sheet>,
    listeners: Vec<InputSubscription>,
    panel: Option<PanelBindings>,
}

impl Controller {
    fn new(
        root: Element,
        request_close: Callback<()>,
        was_initially_requested: bool,
    ) -> Result<Self, JsValue> {
        let doc = root
            .owner_document()
            .ok_or_else(|| JsValue::from_str("BottomSheet has no document"))?;
        let view = doc
            .default_view()
            .ok_or_else(|| JsValue::from_str("BottomSheet has no window"))?;
        let stack = Stack::for_document(&doc, &view)?;
        let elements = PanelElements::from_host(&root)?;
        let sheet = Rc::new_cyclic(|owner| Sheet {
            panel: Panel::new(elements, &view, owner),
            root,
            doc,
            view,
            gestures: Gestures::default(),
            stack: Rc::downgrade(&stack),
            owner: owner.clone(),
            request_close,
            was_initially_requested,
            has_presented: Cell::new(false),
            phase: Cell::new(Phase::Closed),
            scrim_opacity: Cell::new(1.0),
            scrim_fade: RefCell::new(None),
            opener: RefCell::new(None),
            flow_ref: RefCell::new(None),
            motion: RefCell::new(None),
            close_watcher: RefCell::new(None),
            began_outside: Cell::new(false),
        });
        let listeners = sheet.listeners()?;
        let panel = PanelBindings::attach(&sheet)?;
        stack.add(sheet.clone());
        Ok(Self {
            stack,
            sheet,
            listeners,
            panel: Some(panel),
        })
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        drop(self.panel.take());
        self.stack.remove(&self.sheet);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Presentation {
    Modal,
    Nonmodal,
    Blocked,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Closed,
    Presented(Presentation),
    Exiting(Presentation),
    Detached,
}

pub(super) struct Sheet {
    pub(super) root: Element,
    pub(super) doc: Document,
    pub(super) view: Window,
    pub(super) panel: Panel,
    pub(super) gestures: Gestures,
    stack: Weak<Stack>,
    owner: Weak<Self>,
    request_close: Callback<()>,
    pub(super) was_initially_requested: bool,
    pub(super) has_presented: Cell<bool>,
    phase: Cell<Phase>,
    scrim_opacity: Cell<f64>,
    scrim_fade: RefCell<Option<String>>,
    pub(super) opener: RefCell<Option<Element>>,
    pub(super) flow_ref: RefCell<Option<String>>,
    motion: RefCell<Option<Motion>>,
    close_watcher: RefCell<Option<Watcher>>,
    began_outside: Cell<bool>,
}

impl Sheet {
    fn native(&self) -> &NativeDialog {
        self.root.unchecked_ref()
    }

    pub(super) fn presentation(&self) -> Option<Presentation> {
        match self.phase.get() {
            Phase::Presented(mode) | Phase::Exiting(mode) => Some(mode),
            Phase::Closed | Phase::Detached => None,
        }
    }

    pub(super) fn is_exiting(&self) -> bool {
        matches!(self.phase.get(), Phase::Exiting(_))
    }

    pub(super) fn is_attached(&self) -> bool {
        self.phase.get() != Phase::Detached
    }

    pub(super) fn scrim_opacity(&self) -> f64 {
        self.scrim_opacity.get()
    }

    pub(super) fn update_scrim(&self, opacity: f64) {
        self.scrim_opacity.set(opacity);
        if let Some(stack) = self.stack.upgrade() {
            stack.sync_stack();
        }
    }

    pub(super) fn requested(&self) -> bool {
        self.root.is_connected() && self.attr_is("data-open", "true")
    }

    pub(super) fn attr_is(&self, name: &str, value: &str) -> bool {
        self.root.get_attribute(name).as_deref() == Some(value)
    }

    pub(super) fn can_interact(&self) -> bool {
        self.stack
            .upgrade()
            .is_some_and(|stack| stack.can_interact(self))
    }

    pub(super) fn allows_swipe_close(&self) -> bool {
        self.attr_is("data-purpose", "info")
    }

    pub(super) fn has_drag(&self) -> bool {
        self.allows_swipe_close()
            || self
                .root
                .get_attribute("data-snap-points")
                .is_some_and(|points| !points.is_empty())
    }

    pub(super) fn request_close(&self) {
        if self.requested() && self.can_interact() {
            self.request_close.call(());
        }
    }

    pub(super) fn reduced_motion(&self) -> bool {
        self.view
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|media| media.matches())
    }

    pub(super) fn duration(&self) -> f64 {
        let value = computed(&self.view, &self.panel.element, "--duration-medium");
        let value = value.trim();
        if let Some(ms) = value.strip_suffix("ms") {
            ms.trim().parse().unwrap_or_default()
        } else {
            value
                .strip_suffix('s')
                .unwrap_or(value)
                .trim()
                .parse::<f64>()
                .unwrap_or_default()
                * 1000.0
        }
    }

    pub(super) fn measure(&self) {
        self.gestures.measure(self);
        self.panel.update_overflow(self);
    }

    pub(super) fn schedule(&self) {
        if let Some(stack) = self.stack.upgrade() {
            stack.schedule();
        }
    }

    fn is_top_nonmodal(&self) -> bool {
        self.stack
            .upgrade()
            .is_some_and(|stack| stack.is_top_nonmodal(self))
    }

    pub(super) fn update_close_watcher(&self) {
        let can_watch = self.phase.get() == Phase::Presented(Presentation::Nonmodal)
            && self.is_top_nonmodal()
            && self
                .panel
                .owns_focus(self, self.doc.active_element().as_ref());
        if !can_watch {
            drop(self.close_watcher.take());
        } else if self.close_watcher.borrow().is_none() {
            *self.close_watcher.borrow_mut() = Watcher::new(self).ok();
        }
    }

    pub(super) fn show(&self, mode: Presentation) -> bool {
        if !self.is_attached()
            || (self.phase.get() == Phase::Presented(mode)
                && (self.root.has_attribute("open") || matches(&self.root, ":popover-open")))
        {
            return false;
        }
        if self.presentation().is_some() {
            self.hide();
        }
        self.phase.set(Phase::Presented(mode));
        let result = match mode {
            Presentation::Modal => {
                // The stack restores focus once, after all closing dialogs are hidden.
                if let Some(active) = self
                    .doc
                    .active_element()
                    .filter(|active| !self.is_document_body(active))
                {
                    let _ = active.unchecked_ref::<NativeSurface>().blur();
                }
                let shown = self.native().show_modal();
                if shown.is_ok()
                    && let Some(stack) = self.stack.upgrade()
                {
                    stack.mark_modal(&self.root);
                }
                shown
            }
            Presentation::Nonmodal if property(self.root.as_ref(), "showPopover").is_function() => {
                self.root
                    .set_attribute("popover", "manual")
                    .and_then(|()| self.native().show_popover())
            }
            Presentation::Nonmodal | Presentation::Blocked => {
                let active = self.doc.active_element();
                let shown = self.native().show();
                if mode == Presentation::Blocked && self.doc.active_element() != active {
                    focus(active.as_ref());
                }
                shown
            }
        };
        if result.is_err() {
            self.hide();
            return false;
        }
        self.measure();
        if mode != Presentation::Blocked {
            self.panel.focus_initial(self);
            if mode == Presentation::Nonmodal
                && !contains(&self.root, self.doc.active_element().as_ref())
            {
                focus(Some(&self.panel.element));
            }
        }
        self.has_presented.set(true);
        true
    }

    pub(super) fn detach(&self) {
        // The previous stack still refers to this sheet until focus is reconciled.
        self.hide();
        self.phase.set(Phase::Detached);
        self.panel.cancel_work(&self.view);
    }

    pub(super) fn hide(&self) {
        if !self.is_attached() {
            return;
        }
        self.phase.set(Phase::Closed);
        self.panel.cancel_drag_exit();
        self.clear_scrim_fade();
        drop(self.motion.take());
        self.update_close_watcher();
        let active = self.doc.active_element();
        if self.root.has_attribute("open") {
            let _ = self.native().close();
        }
        if let Some(stack) = self.stack.upgrade() {
            stack.forget_modal(&self.root);
        }
        if matches(&self.root, ":popover-open") {
            let _ = self.native().hide_popover();
        }
        if active.as_ref().is_some_and(|active| {
            !self.is_document_body(active) && !contains(&self.root, Some(active))
        }) && self.doc.active_element() != active
        {
            focus(active.as_ref());
        }
        for name in ["popover", "data-sheet-exiting", "aria-hidden"] {
            let _ = self.root.remove_attribute(name);
        }
        let _ = self.panel.element.remove_attribute("inert");
        self.began_outside.set(false);
        self.gestures.reset(self);
        self.scrim_opacity.set(1.0);
        self.panel.update_keyboard(self);
    }

    pub(super) fn is_document_body(&self, node: &Element) -> bool {
        self.doc.body().as_deref() == Some(node)
    }

    pub(super) fn enter(&self) {
        if !self.reduced_motion() && matches!(self.phase.get(), Phase::Presented(_)) {
            *self.motion.borrow_mut() = self.slide("translateY(100%)".to_owned());
        }
    }

    pub(super) fn slide(&self, from: String) -> Option<Motion> {
        Motion::new(
            &self.panel.element,
            &[Frame::transform(&from), Frame::transform("none")],
            self.duration(),
            false,
        )
    }

    pub(super) fn can_play_drag_exit(&self) -> bool {
        !self.reduced_motion()
            && !theme_reduces_motion(Some(self.panel.element.as_ref()))
            && property(self.panel.element.as_ref(), "animate").is_function()
    }

    pub(super) fn exit_drag(&self, return_from: Weak<Sheet>) -> bool {
        let Some(exit) = self.gestures.take_exit() else {
            return false;
        };
        let Some(mode) = self.presentation() else {
            return false;
        };
        let had_focus = contains(&self.root, self.doc.active_element().as_ref());
        drop(self.motion.take());
        self.phase.set(Phase::Exiting(mode));
        let _ = self.root.set_attribute("data-sheet-exiting", "");
        let _ = self.root.set_attribute("aria-hidden", "true");
        let _ = self.panel.element.set_attribute("inert", "");
        self.update_close_watcher();
        if self
            .panel
            .start_drag_exit(self, exit, had_focus, return_from.clone())
            .is_err()
        {
            self.finish_drag_exit(had_focus, return_from);
        }
        true
    }

    pub(super) fn finish_drag_exit(&self, had_focus: bool, return_from: Weak<Sheet>) {
        if !self.is_exiting() {
            return;
        }
        if let Some(stack) = self.stack.upgrade() {
            stack.finish_drag_exit(self, had_focus, return_from.upgrade().as_deref());
        } else {
            self.hide();
        }
    }

    pub(super) fn write_scrim_fade(&self, timing: &MoveTiming) -> bool {
        if !self.root.has_attribute("data-sheet-dimmer") {
            return false;
        }
        let style = self.root.unchecked_ref::<HtmlElement>().style();
        if style
            .get_property_value("--_sheet-scrim-duration")
            .ok()
            .as_deref()
            == Some("0s")
        {
            return false;
        }
        let duration = format!("{}ms", timing.duration_ms);
        self.scrim_fade.replace(Some(duration.clone()));
        let _ = style.set_property("--_sheet-scrim-duration", &duration);
        let _ = style.set_property("--_sheet-scrim-easing", &timing.easing);
        // Resolve the live opacity before clearing it, even if the release and
        // its last input sample land in the same rendering opportunity.
        let _ = self
            .view
            .get_computed_style_with_pseudo_elt(&self.root, "::backdrop");
        let _ = style.set_property("--_sheet-scrim-opacity", "0");
        true
    }

    fn clear_scrim_fade(&self) {
        let Some(written) = self.scrim_fade.take() else {
            return;
        };
        let style = self.root.unchecked_ref::<HtmlElement>().style();
        // A stack handoff's newer 0s pin is not this release's timing to clear.
        if style
            .get_property_value("--_sheet-scrim-duration")
            .ok()
            .as_deref()
            == Some(&written)
        {
            let _ = style.remove_property("--_sheet-scrim-duration");
            let _ = style.remove_property("--_sheet-scrim-easing");
        }
    }

    fn start_exit(&self, frames: &[Frame<'_>], duration: f64) {
        let Some(mode) = self.presentation() else {
            return;
        };
        drop(self.motion.take());
        self.phase.set(Phase::Exiting(mode));
        let _ = self.root.set_attribute("data-sheet-exiting", "");
        let _ = self.root.set_attribute("aria-hidden", "true");
        let _ = self.panel.element.set_attribute("inert", "");
        self.update_close_watcher();
        let motion =
            Motion::new(&self.panel.element, frames, duration, true).and_then(|mut motion| {
                let owner = self.owner.clone();
                motion.finish = Some(
                    listen_input(
                        &motion.animation,
                        "finish",
                        move |_| {
                            if let Some(sheet) = owner.upgrade() {
                                sheet.hide();
                                sheet.schedule();
                            }
                            Ok(())
                        },
                        InputListenerOptions::default(),
                    )
                    .ok()?,
                );
                Some(motion)
            });
        if let Some(motion) = motion {
            *self.motion.borrow_mut() = Some(motion);
        } else {
            self.hide();
        }
    }

    pub(super) fn exit_covered(&self) {
        let reduced = self.reduced_motion();
        let duration = self.duration();
        self.start_exit(
            &[
                Frame {
                    transform: "none",
                    opacity: Some(1.0),
                    offset: None,
                },
                Frame {
                    transform: if reduced { "none" } else { "translateY(100%)" },
                    opacity: Some(0.0),
                    offset: None,
                },
            ],
            if reduced {
                duration.min(120.0)
            } else {
                duration
            },
        );
    }

    pub(super) fn exit_to(&self, next: &Self) {
        if next
            .presentation()
            .is_none_or(|mode| mode == Presentation::Blocked)
        {
            self.hide();
            return;
        }
        drop(self.motion.take());
        let reduced = self.reduced_motion();
        let alignment = if reduced {
            0.0
        } else {
            (bounds(&next.panel.element).top() - bounds(&self.panel.element).top()).max(0.0)
        };
        let transform = format!("translateY({alignment}px)");
        let duration = self.duration();
        self.start_exit(
            &[
                Frame {
                    transform: "none",
                    opacity: Some(1.0),
                    offset: Some(0.0),
                },
                Frame {
                    transform: &transform,
                    opacity: Some(1.0),
                    offset: Some(if reduced { 0.0 } else { 0.7 }),
                },
                Frame {
                    transform: &transform,
                    opacity: Some(0.0),
                    offset: Some(1.0),
                },
            ],
            if reduced {
                duration.min(120.0)
            } else {
                duration * 1.43
            },
        );
    }

    fn listeners(&self) -> Result<Vec<InputSubscription>, JsValue> {
        let mut listeners = Vec::new();
        for kind in [
            "focusin",
            "focusout",
            "cancel",
            "close",
            "pointerdown",
            "click",
        ] {
            listeners.push(self.listen(
                &self.root,
                kind,
                InputListenerOptions::default(),
                move |sheet, event| match kind {
                    "focusin" | "focusout" => sheet.schedule(),
                    "cancel" => {
                        event.prevent_default();
                        if !sheet.attr_is("data-purpose", "required") {
                            sheet.request_close();
                        }
                    }
                    "close"
                        if sheet.presentation().is_some() && !sheet.root.has_attribute("open") =>
                    {
                        sheet.schedule()
                    }
                    "pointerdown" => sheet.began_outside.set(
                        property(event.as_ref(), "button").as_f64() == Some(0.0)
                            && sheet.is_outside(&event),
                    ),
                    "click"
                        if sheet.began_outside.replace(false)
                            && sheet.is_outside(&event)
                            && sheet.presentation() == Some(Presentation::Modal)
                            && sheet.allows_swipe_close() =>
                    {
                        sheet.request_close()
                    }
                    _ => {}
                },
            )?);
        }
        listeners.push(self.listen(
            &self.doc,
            "keydown",
            InputListenerOptions::default(),
            |sheet, event| {
                if let Some(event) = keyboard_event(&event)
                    && !event.default_prevented()
                    && !event.is_composing()
                    && event.key() == "Escape"
                    && sheet.presentation() == Some(Presentation::Nonmodal)
                    && sheet.is_top_nonmodal()
                    && sheet.panel.owns_focus(sheet, event_element(event).as_ref())
                {
                    event.prevent_default();
                    if !sheet.attr_is("data-purpose", "required") {
                        sheet.request_close();
                    }
                }
            },
        )?);
        Ok(listeners)
    }

    fn is_outside(&self, event: &Event) -> bool {
        if event_element(event).as_ref() != Some(&self.root) {
            return false;
        }
        let rect = bounds(&self.panel.element);
        let (Some(x), Some(y)) = (
            property(event.as_ref(), "clientX").as_f64(),
            property(event.as_ref(), "clientY").as_f64(),
        ) else {
            return false;
        };
        y < rect.top() || y >= rect.bottom() || x < rect.left() || x >= rect.right()
    }

    pub(super) fn listen(
        &self,
        target: &EventTarget,
        kind: &str,
        options: InputListenerOptions<'_>,
        callback: impl Fn(&Sheet, Event) + 'static,
    ) -> Result<InputSubscription, JsValue> {
        let owner = self.owner.clone();
        listen_input(
            target,
            kind,
            move |event| {
                if let Some(sheet) = owner.upgrade() {
                    callback(&sheet, event);
                }
                Ok(())
            },
            options,
        )
    }
}

struct Watcher {
    native: CloseWatcher,
    listeners: Vec<InputSubscription>,
}

impl Watcher {
    fn new(sheet: &Sheet) -> Result<Self, JsValue> {
        let constructor: Function = property(sheet.view.as_ref(), "CloseWatcher").dyn_into()?;
        let native: CloseWatcher =
            Reflect::construct(&constructor, &Array::new())?.unchecked_into();
        let mut watcher = Self {
            native,
            listeners: Vec::new(),
        };
        watcher.listeners.push(sheet.listen(
            &watcher.native,
            "cancel",
            InputListenerOptions::default(),
            |sheet, event| {
                event.prevent_default();
                if !sheet.attr_is("data-purpose", "required")
                    && sheet
                        .panel
                        .owns_focus(sheet, sheet.doc.active_element().as_ref())
                {
                    sheet.request_close();
                }
            },
        )?);
        watcher.listeners.push(sheet.listen(
            &watcher.native,
            "close",
            InputListenerOptions::default(),
            |sheet, _| {
                drop(sheet.close_watcher.take());
            },
        )?);
        Ok(watcher)
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.listeners.clear();
        self.native.destroy();
    }
}

struct Frame<'a> {
    transform: &'a str,
    opacity: Option<f64>,
    offset: Option<f64>,
}

impl<'a> Frame<'a> {
    fn transform(transform: &'a str) -> Self {
        Self {
            transform,
            opacity: None,
            offset: None,
        }
    }
}

pub(super) struct Motion {
    animation: Animation,
    finish: Option<InputSubscription>,
}

impl Motion {
    fn new(
        panel: &HtmlElement,
        frames: &[Frame<'_>],
        duration: f64,
        is_exit: bool,
    ) -> Option<Self> {
        let keyframes = Array::new();
        for frame in frames {
            let keyframe = Object::new();
            set_property(&keyframe, "transform", &frame.transform.into()).ok()?;
            for (name, value) in [("opacity", frame.opacity), ("offset", frame.offset)] {
                if let Some(value) = value {
                    set_property(&keyframe, name, &value.into()).ok()?;
                }
            }
            keyframes.push(&keyframe);
        }
        let options = Object::new();
        set_property(&options, "duration", &duration.into()).ok()?;
        if is_exit {
            set_property(&options, "fill", &"forwards".into()).ok()?;
        } else {
            set_property(&options, "easing", &"ease-out".into()).ok()?;
        }
        let animation = panel
            .unchecked_ref::<NativeSurface>()
            .animate(&keyframes, &options)
            .ok()?;
        Some(Self {
            animation,
            finish: None,
        })
    }
}

impl Drop for Motion {
    fn drop(&mut self) {
        self.finish.take();
        self.animation.cancel();
    }
}

pub(super) fn set_property(object: &Object, key: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(object, &key.into(), value).map(|_| ())
}

pub(super) fn property(value: &JsValue, key: &str) -> JsValue {
    Reflect::get(value, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

pub(super) fn number(value: &JsValue, key: &str) -> f64 {
    property(value, key).as_f64().unwrap_or_default()
}

pub(super) fn bounds(node: &Element) -> Bounds {
    node.unchecked_ref::<NativeSurface>().bounds()
}

pub(super) fn has_rects(node: &Element) -> bool {
    number(&node.unchecked_ref::<NativeSurface>().rects(), "length") > 0.0
}

pub(super) fn contains(ancestor: &Element, node: Option<&Element>) -> bool {
    ancestor.contains(node.map(|element| element.as_ref()))
}

pub(super) fn closest(node: &Element, selector: &str) -> Option<Element> {
    node.closest(selector).ok().flatten()
}

pub(super) fn matches(node: &Element, selector: &str) -> bool {
    node.matches(selector).unwrap_or(false)
}

pub(super) fn event_element(event: &Event) -> Option<Element> {
    let target = event.target()?;
    is_element(target.as_ref()).then(|| target.unchecked_into())
}

pub(super) fn keyboard_event(event: &Event) -> Option<&KeyboardEvent> {
    // Constructor checks reject valid events from another document's realm.
    property(event.as_ref(), "key")
        .is_string()
        .then(|| event.unchecked_ref())
}

pub(super) fn focus(node: Option<&Element>) {
    if let Some(node) = node.filter(|node| node.is_connected()) {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = node
            .unchecked_ref::<NativeSurface>()
            .focus_preventing_scroll(&options);
    }
}

pub(super) fn computed(view: &Window, node: &Element, name: &str) -> String {
    view.get_computed_style(node)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value(name).ok())
        .unwrap_or_default()
}
