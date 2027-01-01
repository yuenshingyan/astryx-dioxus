//! Native presentation, anchored readiness and retained Layer ownership.

mod geometry;
mod observation;
mod platform;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, Event, HtmlElement, Window};

use self::geometry::ClearanceObservation;
use self::observation::AnchorObservation;
use self::platform::{Frame, field};
use super::surface::RenderOptions;
use super::{Config, LayerError, Mode, set_signal};
use crate::layer::anchor_name::{add_anchor_name, remove_anchor_name};
use crate::layer::gesture_counter::browser::{
    AfterRelease, after_release, claim_context_menu_press, current_gesture,
    current_gesture_has_clicked, is_release_in_flight, listen_for_gestures,
};
use crate::layer::layer_entrance_side::{
    layer_entrance_side, read_layer_entrance_side, write_layer_entrance_side,
};
use crate::layer::layer_host::resolve_layer_portal_target;
use crate::layer::layer_slide_rules::ensure_slide_rules;
use crate::layer::layer_touch::LayerKeyboardClearance;
use crate::layer::popover_operations::{
    BrowserHide, after_popover_operations, is_browser_hide_in_flight,
    is_popover_operation_in_flight,
};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::node_type::{is_element, is_html_element, is_node};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Hidden,
    Requested,
    Open,
    Exiting,
    Disposed,
}

struct Marker {
    token: u64,
    element: Element,
}
struct Surface {
    token: u64,
    element: Element,
    has_content: bool,
    listeners: Vec<InputSubscription>,
}
struct BrowserClose {
    element: Element,
    anchor: Option<Element>,
    _lease: Option<BrowserHide>,
}
struct Dismissal {
    gesture: u64,
    anchor: Option<Element>,
    _listener: InputSubscription,
}

#[derive(Clone)]
pub(super) struct Controller(Rc<State>);

pub(super) struct State {
    id: String,
    anchor_name: String,
    config: Cell<Config>,
    phase: Cell<Phase>,
    epoch: Cell<u64>,
    exit_serial: Cell<u64>,
    exit_token: Cell<Option<u64>>,
    next_marker: Cell<u64>,
    anchor: RefCell<Option<Element>>,
    marker: RefCell<Option<Marker>>,
    surface: RefCell<Option<Surface>>,
    options: RefCell<Option<RenderOptions>>,
    is_open: Signal<bool>,
    is_requested: Signal<bool>,
    error: Signal<Option<LayerError>>,
    request_commit: Arc<dyn Fn() + Send + Sync>,
    anchor_wait: RefCell<Option<AnchorObservation>>,
    waiting_anchor: RefCell<Option<Element>>,
    waiting_had_box: Cell<bool>,
    settle_frame: RefCell<Option<Frame>>,
    anchor_intersection: RefCell<Option<AnchorObservation>>,
    clearance_observation: RefCell<Option<ClearanceObservation>>,
    keyboard: RefCell<Option<LayerKeyboardClearance>>,
    after_release: RefCell<Option<AfterRelease>>,
    is_replay_queued: Cell<bool>,
    is_anchor_detach_queued: Cell<bool>,
    close_keeps_shown: Cell<bool>,
    browser_close: RefCell<Option<BrowserClose>>,
    dismissal: RefCell<Option<Dismissal>>,
    forget_timer: RefCell<Option<ForgetTimer>>,
}

struct ForgetTimer {
    view: Window,
    id: i32,
    _callback: Closure<dyn FnMut()>,
}
impl Drop for ForgetTimer {
    fn drop(&mut self) {
        self.view.clear_timeout_with_handle(self.id);
    }
}

impl Controller {
    pub fn new(
        id: String,
        anchor_name: String,
        config: Config,
        is_open: Signal<bool>,
        is_requested: Signal<bool>,
        error: Signal<Option<LayerError>>,
        request_commit: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self(Rc::new(State {
            id,
            anchor_name,
            config: Cell::new(config),
            phase: Cell::new(Phase::Hidden),
            epoch: Cell::new(0),
            exit_serial: Cell::new(0),
            exit_token: Cell::new(None),
            next_marker: Cell::new(0),
            anchor: RefCell::new(None),
            marker: RefCell::new(None),
            surface: RefCell::new(None),
            options: RefCell::new(None),
            is_open,
            is_requested,
            error,
            request_commit,
            anchor_wait: RefCell::new(None),
            waiting_anchor: RefCell::new(None),
            waiting_had_box: Cell::new(false),
            settle_frame: RefCell::new(None),
            anchor_intersection: RefCell::new(None),
            clearance_observation: RefCell::new(None),
            keyboard: RefCell::new(None),
            after_release: RefCell::new(None),
            is_replay_queued: Cell::new(false),
            is_anchor_detach_queued: Cell::new(false),
            close_keeps_shown: Cell::new(false),
            browser_close: RefCell::new(None),
            dismissal: RefCell::new(None),
            forget_timer: RefCell::new(None),
        }))
    }

    pub fn configure(&self, config: Config) -> Result<(), LayerError> {
        if self.0.phase.get() == Phase::Disposed {
            return Ok(());
        }
        let previous = self.0.config.replace(config);
        if self.0.phase.get() == Phase::Open
            && previous.keeps_anchor_clear != config.keeps_anchor_clear
        {
            self.0
                .observe_clearance()
                .map_err(|_| LayerError::BrowserOperation)?;
        }
        let anchor = self.0.anchor.borrow().clone();
        if anchor.as_ref().is_some_and(|anchor| !anchor.is_connected()) {
            self.clear_anchor();
        }
        if self.0.anchor_wait.borrow().is_some() {
            self.0
                .check_anchor(true)
                .map_err(|_| LayerError::BrowserOperation)?;
        }
        Ok(())
    }

    pub fn next_marker(&self) -> u64 {
        let next = self.0.next_marker.get().saturating_add(1);
        self.0.next_marker.set(next);
        next
    }

    pub fn mount_marker(&self, token: u64, event: MountedEvent) -> Result<(), LayerError> {
        let element = event
            .data()
            .downcast::<Element>()
            .cloned()
            .ok_or(LayerError::InvalidSurface)?;
        if element.local_name() != "template" {
            return Err(LayerError::InvalidSurface);
        }
        let doc = element.owner_document().ok_or(LayerError::InvalidSurface)?;
        ensure_slide_rules(&doc).map_err(|_| LayerError::BrowserOperation)?;
        listen_for_gestures(&doc).map_err(|_| LayerError::BrowserOperation)?;
        self.0.marker.replace(Some(Marker { token, element }));
        Ok(())
    }

    pub fn remove_marker(&self, token: u64) {
        if self
            .0
            .marker
            .borrow()
            .as_ref()
            .is_some_and(|marker| marker.token == token)
        {
            self.0.marker.replace(None);
        }
    }

    pub fn mount_surface(&self, token: u64, event: MountedEvent) -> Result<(), LayerError> {
        let element = event
            .data()
            .downcast::<Element>()
            .cloned()
            .ok_or(LayerError::InvalidSurface)?;
        if self.0.phase.get() == Phase::Disposed {
            return Err(LayerError::Disposed);
        }
        if element.id() != self.0.id || !is_html_element(element.as_ref()) {
            return Err(LayerError::InvalidSurface);
        }
        self.0.retire_surface();
        self.0
            .host_surface(&element)
            .map_err(|_| LayerError::BrowserOperation)?;
        if platform::method(&element, "showPopover").is_none() {
            platform::style(&element)
                .and_then(|style| style.set_property("display", "none"))
                .map_err(|_| LayerError::BrowserOperation)?;
        }
        if let Some(doc) = element.owner_document() {
            listen_for_gestures(&doc).map_err(|_| LayerError::BrowserOperation)?;
        }
        let mut listeners = Vec::new();
        for name in ["beforetoggle", "toggle"] {
            let weak = Rc::downgrade(&self.0);
            listeners.push(
                listen_input(
                    element.as_ref(),
                    name,
                    move |event| {
                        if let Some(state) = weak.upgrade() {
                            state.toggle(token, event)?;
                        }
                        Ok(())
                    },
                    InputListenerOptions::default(),
                )
                .map_err(|_| LayerError::BrowserOperation)?,
            );
        }
        self.0.surface.replace(Some(Surface {
            token,
            element,
            has_content: false,
            listeners,
        }));
        Ok(())
    }

    pub fn content_committed(&self, token: u64, options: RenderOptions) -> Result<(), LayerError> {
        let element = {
            let mut surface = self.0.surface.borrow_mut();
            let Some(surface) = surface.as_mut().filter(|surface| surface.token == token) else {
                return Ok(());
            };
            surface.has_content = true;
            surface.element.clone()
        };
        let options_changed = self.0.options.borrow().as_ref() != Some(&options);
        self.0.options.replace(Some(options));
        let keyboard_style_was_reset = self.0.keyboard.borrow().is_some()
            && platform::style(&element).is_ok_and(|style| {
                style
                    .get_property_value("--_layer-keyboard-overflow")
                    .is_ok_and(|value| value.is_empty())
            });
        if (options_changed || keyboard_style_was_reset)
            && self.0.phase.get() == Phase::Open
            && platform::is_open(&element)
        {
            self.0
                .sync_keyboard()
                .map_err(|_| LayerError::BrowserOperation)?;
        }
        if self.0.phase.get() == Phase::Open && !platform::is_open(&element) {
            self.0
                .reopen_surface()
                .map_err(|_| LayerError::BrowserOperation)?;
        } else if self.0.phase.get() == Phase::Requested {
            self.show()?;
        }
        Ok(())
    }

    pub fn remove_surface(&self, token: u64) {
        if self
            .0
            .surface
            .borrow()
            .as_ref()
            .is_some_and(|surface| surface.token == token)
        {
            self.0.retire_surface();
        }
    }

    pub fn mount_anchor(&self, event: MountedEvent) -> Result<(), LayerError> {
        let element = event
            .data()
            .downcast::<Element>()
            .cloned()
            .ok_or(LayerError::InvalidAnchor)?;
        self.set_anchor(Some(element))
    }

    pub fn set_anchor(&self, element: Option<Element>) -> Result<(), LayerError> {
        let Some(element) = element else {
            self.clear_anchor();
            return Ok(());
        };
        if !is_element(element.as_ref()) {
            return Err(LayerError::InvalidAnchor);
        }
        if self.0.phase.get() == Phase::Disposed {
            return Err(LayerError::Disposed);
        }
        if let Some(doc) = element.owner_document() {
            listen_for_gestures(&doc).map_err(|_| LayerError::BrowserOperation)?;
        }
        let previous = self.0.anchor.borrow().clone();
        self.0.is_anchor_detach_queued.set(false);
        if previous.as_ref() == Some(&element) {
            return Ok(());
        }
        if let Some(previous) = previous {
            self.0.remove_anchor_name(&previous);
        }
        if self.0.phase.get() == Phase::Open || self.0.exit_token.get().is_some() {
            add_anchor_name(
                &platform::style(&element).map_err(|_| LayerError::BrowserOperation)?,
                &self.0.anchor_name,
            )
            .map_err(|_| LayerError::BrowserOperation)?;
        }
        self.0.anchor.replace(Some(element));
        self.0.anchor_intersection.borrow_mut().take();
        if self.0.phase.get() == Phase::Open {
            self.0
                .observe_anchor()
                .map_err(|_| LayerError::BrowserOperation)?;
            if self.0.config.get().keeps_anchor_clear
                && let (Some(surface), Some(anchor)) =
                    (self.0.current_surface(), self.0.anchor.borrow().clone())
            {
                geometry::keep_anchor_clear(surface.unchecked_ref(), &anchor)
                    .map_err(|_| LayerError::BrowserOperation)?;
            }
            self.0
                .observe_clearance()
                .map_err(|_| LayerError::BrowserOperation)?;
        }
        if self.0.phase.get() == Phase::Requested {
            self.0.bump_epoch();
            self.0.cancel_waits();
            self.0.queue_show();
        }
        Ok(())
    }

    pub fn clear_anchor(&self) {
        if self.0.is_anchor_detach_queued.replace(true) {
            return;
        }
        let previous = self.0.anchor.borrow().clone();
        let Some(previous) = previous else {
            self.0.is_anchor_detach_queued.set(false);
            return;
        };
        let Some(view) = previous.owner_document().and_then(|doc| doc.default_view()) else {
            return;
        };
        let weak = Rc::downgrade(&self.0);
        let callback = Closure::<dyn FnMut()>::once_aborting(move || {
            if let Some(state) = weak.upgrade()
                && state.is_anchor_detach_queued.replace(false)
                && state.anchor.borrow().as_ref() == Some(&previous)
            {
                state.remove_anchor_name(&previous);
                state.anchor.replace(None);
                state.cancel_waits();
                state.anchor_intersection.borrow_mut().take();
                state.clearance_observation.borrow_mut().take();
            }
        });
        view.queue_microtask(callback.into_js_value().unchecked_ref());
    }

    pub fn show(&self) -> Result<(), LayerError> {
        self.0.show().map_err(|_| LayerError::BrowserOperation)
    }

    pub fn hide(&self) -> Result<(), LayerError> {
        self.0.hide().map_err(|_| LayerError::BrowserOperation)
    }

    pub fn dispose(&self) {
        if self.0.phase.replace(Phase::Disposed) == Phase::Disposed {
            return;
        }
        self.0.bump_epoch();
        self.0.exit_token.set(None);
        self.0.cancel_waits();
        self.0.anchor_intersection.borrow_mut().take();
        self.0.dismissal.borrow_mut().take();
        self.0.forget_timer.borrow_mut().take();
        self.0.browser_close.borrow_mut().take();
        self.0.close_keyboard();
        self.0.clearance_observation.borrow_mut().take();
        self.0.retire_surface();
        if let Some(anchor) = self.0.anchor.borrow_mut().take() {
            self.0.remove_anchor_name(&anchor);
        }
        self.0.marker.borrow_mut().take();
    }
}

impl State {
    fn bump_epoch(&self) -> u64 {
        let epoch = self.epoch.get().saturating_add(1);
        self.epoch.set(epoch);
        epoch
    }
    fn current_surface(&self) -> Option<Element> {
        self.surface
            .borrow()
            .as_ref()
            .filter(|surface| surface.has_content)
            .map(|surface| surface.element.clone())
    }
    fn document(&self) -> Option<Document> {
        self.surface
            .borrow()
            .as_ref()
            .and_then(|surface| surface.element.owner_document())
            .or_else(|| {
                self.anchor
                    .borrow()
                    .as_ref()
                    .and_then(|element| element.owner_document())
            })
            .or_else(|| {
                self.marker
                    .borrow()
                    .as_ref()
                    .and_then(|marker| marker.element.owner_document())
            })
    }
    fn record(&self, result: Result<(), JsValue>) {
        if self.phase.get() == Phase::Disposed {
            return;
        }
        if result.is_err() {
            let mut error = self.error;
            if *error.peek() != Some(LayerError::BrowserOperation) {
                error.set(Some(LayerError::BrowserOperation));
            }
        }
    }
    fn cancel_waits(&self) {
        self.anchor_wait.borrow_mut().take();
        self.waiting_anchor.borrow_mut().take();
        self.settle_frame.borrow_mut().take();
        self.after_release.borrow_mut().take();
        self.is_replay_queued.set(false);
    }
    fn remove_anchor_name(&self, anchor: &Element) {
        if let Ok(style) = platform::style(anchor) {
            let _ = remove_anchor_name(&style, &self.anchor_name);
        }
    }
    fn host_surface(&self, surface: &Element) -> Result<(), JsValue> {
        if matches!(self.config.get().mode, Mode::Fixed) {
            return Ok(());
        }
        let marker = self.marker.borrow();
        let Some(marker) = marker.as_ref() else {
            return Ok(());
        };
        if let Some(target) = resolve_layer_portal_target(marker.element.parent_element()) {
            target.append_child(surface)?;
        }
        Ok(())
    }
    fn writing_context(&self, surface: &Element) -> Result<(), JsValue> {
        let marker = self.marker.borrow();
        let Some(marker) = marker.as_ref() else {
            return Ok(());
        };
        let Some(target) = resolve_layer_portal_target(marker.element.parent_element()) else {
            return Ok(());
        };
        let (Some(source), Some(destination)) = (
            platform::computed(&marker.element),
            platform::computed(&target),
        ) else {
            return Ok(());
        };
        let style = platform::style(surface)?;
        for property in ["direction", "writing-mode"] {
            let value = source.get_property_value(property)?;
            if value != destination.get_property_value(property)?
                && style.get_property_value(property)?.is_empty()
            {
                style.set_property(property, &value)?;
            }
        }
        Ok(())
    }
    fn retire_surface(&self) {
        self.clearance_observation.borrow_mut().take();
        self.anchor_intersection.borrow_mut().take();
        let previous = self.surface.borrow_mut().take();
        if let Some(Surface {
            element, listeners, ..
        }) = previous
        {
            drop(listeners);
            let _ = platform::hide(&element);
        }
    }
    fn queue_show(self: &Rc<Self>) {
        let Some(doc) = self.document() else {
            return;
        };
        let Some(view) = doc.default_view() else {
            return;
        };
        let weak = Rc::downgrade(self);
        let epoch = self.epoch.get();
        let callback = Closure::<dyn FnMut()>::once_aborting(move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.epoch.get() == epoch && state.phase.get() == Phase::Requested)
            {
                state.record(state.show());
            }
        });
        view.queue_microtask(callback.into_js_value().unchecked_ref());
    }
    fn show(self: &Rc<Self>) -> Result<(), JsValue> {
        if self.phase.get() == Phase::Disposed {
            return Err(JsValue::from_str("layer owner was removed"));
        }
        let anchor = self.anchor.borrow().clone();
        if self.phase.get() == Phase::Requested
            && self
                .waiting_anchor
                .borrow()
                .as_ref()
                .is_some_and(|waiting| Some(waiting) == anchor.as_ref())
        {
            return Ok(());
        }
        if let Some(doc) = self.document() {
            let was_dismissed = self.dismissal.borrow().as_ref().is_some_and(|dismissal| {
                current_gesture(&doc).ok() == Some(dismissal.gesture) && dismissal.anchor == anchor
            });
            if was_dismissed {
                return Ok(());
            }
            if self.phase.get() == Phase::Open
                && self.browser_close.borrow().as_ref().is_some_and(|close| {
                    close.anchor == anchor
                        && self.current_surface().as_ref() == Some(&close.element)
                })
            {
                return Ok(());
            }
            if self.config.get().light_dismiss
                && self.phase.get() != Phase::Open
                && is_release_in_flight(&doc)?
            {
                self.phase.set(Phase::Requested);
                set_signal(self.is_requested, true);
                self.after_release.borrow_mut().take();
                if let Some(view) = doc.default_view() {
                    let weak = Rc::downgrade(self);
                    let epoch = self.epoch.get();
                    let release = after_release(&doc, &view, move || {
                        if let Some(state) = weak.upgrade().filter(|state| {
                            state.epoch.get() == epoch && state.phase.get() == Phase::Requested
                        }) {
                            state.after_release.borrow_mut().take();
                            state.record(state.show());
                        }
                    })?;
                    self.after_release.replace(Some(release));
                }
                return Ok(());
            }
        }
        if !matches!(self.phase.get(), Phase::Open | Phase::Requested) {
            self.bump_epoch();
        }
        if self.phase.get() != Phase::Open {
            self.phase.set(Phase::Requested);
        }
        set_signal(self.is_requested, true);
        if let Some(anchor) =
            anchor.filter(|_| matches!(self.config.get().mode, Mode::Context { .. }))
            && !platform::anchor_ready(&anchor)
            && anchor
                .owner_document()
                .as_ref()
                .is_some_and(platform::layout_available)
        {
            if self.anchor_wait.borrow().is_none() {
                self.waiting_anchor.replace(Some(anchor.clone()));
                self.waiting_had_box.set(platform::has_box(&anchor));
                let weak = Rc::downgrade(self);
                let observation = AnchorObservation::wait(&anchor, move || {
                    if let Some(state) = weak.upgrade() {
                        state.record(state.check_anchor(false));
                    }
                })?;
                if self.phase.get() == Phase::Requested && self.settle_frame.borrow().is_none() {
                    self.anchor_wait.replace(Some(observation));
                }
                if platform::closed_dialog_with_box(&anchor) {
                    (self.request_commit)();
                }
            }
            return Ok(());
        }
        self.open_now()
    }
    fn check_anchor(self: &Rc<Self>, after_commit: bool) -> Result<(), JsValue> {
        if self.phase.get() != Phase::Requested || self.waiting_anchor.borrow().is_none() {
            return Ok(());
        }
        let Some(anchor) = self.anchor.borrow().clone() else {
            return Ok(());
        };
        let closed_box = platform::closed_dialog_with_box(&anchor);
        if after_commit && closed_box && self.waiting_had_box.get() {
            self.anchor_wait.borrow_mut().take();
            self.waiting_anchor.borrow_mut().take();
            return self.open_now();
        }
        if !platform::anchor_ready(&anchor) && !(after_commit && closed_box) {
            if closed_box {
                (self.request_commit)();
            }
            return Ok(());
        }
        self.anchor_wait.borrow_mut().take();
        let Some(view) = anchor.owner_document().and_then(|doc| doc.default_view()) else {
            return Ok(());
        };
        let weak = Rc::downgrade(self);
        let epoch = self.epoch.get();
        let frame = Frame::new(&view, move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.epoch.get() == epoch && state.phase.get() == Phase::Requested)
            {
                state.settle_frame.borrow_mut().take();
                state.record(state.wait_ancestor_animations(&anchor, epoch));
            }
        })?;
        self.settle_frame.replace(Some(frame));
        Ok(())
    }
    fn wait_ancestor_animations(
        self: &Rc<Self>,
        anchor: &Element,
        epoch: u64,
    ) -> Result<(), JsValue> {
        let Some(doc) = anchor.owner_document() else {
            return Ok(());
        };
        let running = platform::animations(doc.as_ref(), false)
            .iter()
            .filter(|animation| {
                let effect = field(animation, "effect");
                let target = field(&effect, "target");
                is_node(&target)
                    && target
                        .unchecked_ref::<web_sys::Node>()
                        .contains(Some(anchor))
                    && field(animation, "timeline") == field(doc.as_ref(), "timeline")
                    && platform::ends_on_its_own(animation)
            })
            .collect::<web_sys::js_sys::Array>();
        if running.length() == 0 {
            self.waiting_anchor.borrow_mut().take();
            return self.open_now();
        }
        let weak = Rc::downgrade(self);
        platform::after_animations(&running, move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.epoch.get() == epoch && state.phase.get() == Phase::Requested)
            {
                state.waiting_anchor.borrow_mut().take();
                state.record(state.open_now());
            }
        })
    }
    fn replay_operations(self: &Rc<Self>, doc: &Document) {
        if self.is_replay_queued.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        let epoch = self.epoch.get();
        after_popover_operations(doc, move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.epoch.get() == epoch && state.phase.get() != Phase::Disposed)
            {
                state.is_replay_queued.set(false);
                if matches!(state.phase.get(), Phase::Requested | Phase::Open) {
                    state.record(state.show());
                }
            }
        });
    }
    fn open_now(self: &Rc<Self>) -> Result<(), JsValue> {
        let Some(surface) = self.current_surface() else {
            return Ok(());
        };
        let Some(doc) = surface.owner_document() else {
            return Ok(());
        };
        if self.phase.get() == Phase::Open && platform::is_open(&surface) {
            return Ok(());
        }
        if is_popover_operation_in_flight(&doc) {
            self.replay_operations(&doc);
            return Ok(());
        }
        let was_open = self.phase.get() == Phase::Open;
        let anchor = self.anchor.borrow().clone();
        let moved = self
            .browser_close
            .borrow()
            .as_ref()
            .is_some_and(|close| close.anchor != anchor && close.element == surface);
        if moved {
            self.phase.set(Phase::Requested);
        }
        let holds = platform::close_keeps_shown(&surface);
        let names = platform::animation_names(&surface);
        self.writing_context(&surface)?;
        if let Some(anchor) = &anchor {
            add_anchor_name(&platform::style(anchor)?, &self.anchor_name)?;
        }
        if let Err(error) = platform::show(&surface, anchor.as_ref()) {
            if is_browser_hide_in_flight(&doc) && platform::invalid_state(&error) {
                self.replay_operations(&doc);
                if self.exit_token.get().is_none()
                    && let Some(anchor) = &anchor
                {
                    self.remove_anchor_name(anchor);
                }
                return Ok(());
            }
            if self.exit_token.get().is_none()
                && let Some(anchor) = &anchor
            {
                self.remove_anchor_name(anchor);
            }
            return Err(error);
        }
        self.close_keeps_shown
            .set(holds || (names != "none" && names != platform::animation_names(&surface)));
        if self.config.get().light_dismiss {
            claim_context_menu_press(&surface)?;
        }
        self.phase.set(Phase::Open);
        set_signal(self.is_open, true);
        self.sync_keyboard()?;
        self.write_entrance(&surface)?;
        self.observe_anchor()?;
        self.observe_clearance()?;
        self.browser_close.borrow_mut().take();
        if (!was_open || moved)
            && let Some(callback) = self.config.get().on_show
        {
            callback.call(());
        }
        Ok(())
    }
    fn reopen_surface(self: &Rc<Self>) -> Result<(), JsValue> {
        let Some(surface) = self.current_surface() else {
            return Ok(());
        };
        self.writing_context(&surface)?;
        let anchor = self.anchor.borrow().clone();
        if let Some(doc) = surface.owner_document() {
            if is_popover_operation_in_flight(&doc) {
                self.replay_operations(&doc);
                return Ok(());
            }
            if let Err(error) = platform::show(&surface, anchor.as_ref()) {
                if is_browser_hide_in_flight(&doc) && platform::invalid_state(&error) {
                    self.replay_operations(&doc);
                    return Ok(());
                }
                return Err(error);
            }
        } else {
            platform::show(&surface, anchor.as_ref())?;
        }
        self.sync_keyboard()?;
        self.write_entrance(&surface)?;
        self.observe_anchor()?;
        self.observe_clearance()
    }
    fn hide(self: &Rc<Self>) -> Result<(), JsValue> {
        if self.phase.get() == Phase::Disposed {
            return Ok(());
        }
        let was_open = self.phase.get() == Phase::Open;
        self.bump_epoch();
        self.cancel_waits();
        self.anchor_intersection.borrow_mut().take();
        self.phase.set(if self.close_keeps_shown.get() {
            Phase::Exiting
        } else {
            Phase::Hidden
        });
        set_signal(self.is_open, false);
        let surface = self
            .surface
            .borrow()
            .as_ref()
            .map(|surface| surface.element.clone());
        if let Some(surface) = &surface {
            platform::hide(surface)?;
        }
        self.close_keyboard();
        self.clearance_observation.borrow_mut().take();
        self.release_anchor(surface.as_ref())?;
        set_signal(self.is_requested, false);
        if was_open && let Some(callback) = self.config.get().on_hide {
            callback.call(());
        }
        Ok(())
    }
    fn release_anchor(self: &Rc<Self>, surface: Option<&Element>) -> Result<(), JsValue> {
        // An exit can still paint while a later show waits for an anchor. Its
        // lifetime is independent of the epoch that cancels pending shows.
        let token = self.exit_serial.get().saturating_add(1);
        self.exit_serial.set(token);
        self.exit_token.set(Some(token));
        let animations = surface
            .filter(|_| self.close_keeps_shown.get())
            .map(|surface| {
                platform::animations(surface, true)
                    .iter()
                    .filter(platform::ends_on_its_own)
                    .collect::<web_sys::js_sys::Array>()
            })
            .unwrap_or_default();
        let release = move |state: &State| {
            if state.exit_token.get() != Some(token) {
                return;
            }
            state.exit_token.set(None);
            if !matches!(state.phase.get(), Phase::Open | Phase::Disposed) {
                if let Some(anchor) = state.anchor.borrow().as_ref() {
                    state.remove_anchor_name(anchor);
                }
                if state.phase.get() == Phase::Exiting {
                    state.phase.set(Phase::Hidden);
                }
            }
        };
        if animations.length() == 0 {
            release(self);
            return Ok(());
        }
        let weak = Rc::downgrade(self);
        platform::after_animations(&animations, move || {
            if let Some(state) = weak.upgrade() {
                release(&state);
            }
        })
    }
    fn toggle(self: &Rc<Self>, token: u64, event: Event) -> Result<(), JsValue> {
        let element = self
            .surface
            .borrow()
            .as_ref()
            .filter(|surface| surface.token == token)
            .map(|surface| surface.element.clone());
        let Some(element) = element else {
            return Ok(());
        };
        if platform::toggle_state(&event).as_deref() != Some("closed") {
            return Ok(());
        }
        if event.type_() == "beforetoggle" {
            if self.phase.get() == Phase::Open {
                self.browser_close.replace(Some(BrowserClose {
                    element: element.clone(),
                    anchor: self.anchor.borrow().clone(),
                    _lease: BrowserHide::observe(&element),
                }));
            } else if !self.close_keeps_shown.get()
                && let Some(anchor) = self.anchor.borrow().as_ref()
            {
                self.remove_anchor_name(anchor);
            }
            return Ok(());
        }
        self.browser_close.borrow_mut().take();
        if self.phase.get() == Phase::Open && !platform::is_open(&element) {
            self.bump_epoch();
            self.cancel_waits();
            self.phase.set(Phase::Exiting);
            set_signal(self.is_open, false);
            set_signal(self.is_requested, false);
            self.anchor_intersection.borrow_mut().take();
            self.clearance_observation.borrow_mut().take();
            self.close_keyboard();
            if let Some(doc) = element.owner_document() {
                self.remember_dismissal(&doc)?;
            }
            self.release_anchor(Some(&element))?;
            if let Some(callback) = self.config.get().on_hide {
                callback.call(());
            }
        }
        Ok(())
    }
    fn remember_dismissal(self: &Rc<Self>, doc: &Document) -> Result<(), JsValue> {
        self.dismissal.borrow_mut().take();
        self.forget_timer.borrow_mut().take();
        if current_gesture_has_clicked(doc)? {
            return Ok(());
        }
        let Some(view) = doc.default_view() else {
            return Ok(());
        };
        let weak = Rc::downgrade(self);
        let listener = listen_input(
            doc.as_ref(),
            "click",
            move |_| {
                if let Some(state) = weak.upgrade() {
                    let weak = Rc::downgrade(&state);
                    let callback = Closure::<dyn FnMut()>::once_aborting(move || {
                        if let Some(state) = weak.upgrade() {
                            state.dismissal.borrow_mut().take();
                            state.forget_timer.borrow_mut().take();
                        }
                    });
                    let id = view.set_timeout_with_callback_and_timeout_and_arguments_0(
                        callback.as_ref().unchecked_ref(),
                        0,
                    )?;
                    state.forget_timer.replace(Some(ForgetTimer {
                        view: view.clone(),
                        id,
                        _callback: callback,
                    }));
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                is_once: true,
                ..InputListenerOptions::default()
            },
        )?;
        self.dismissal.replace(Some(Dismissal {
            gesture: current_gesture(doc)?,
            anchor: self.anchor.borrow().clone(),
            _listener: listener,
        }));
        Ok(())
    }
    fn close_keyboard(&self) {
        if let Some(mut controller) = self.keyboard.borrow_mut().take() {
            let _ = controller.close();
        }
    }
    fn sync_keyboard(&self) -> Result<(), JsValue> {
        if matches!(self.config.get().mode, Mode::Fixed) {
            return Ok(());
        }
        let Some(surface) = self.current_surface() else {
            return Ok(());
        };
        let layer = surface.unchecked_ref::<HtmlElement>();
        let previous = self.keyboard.borrow_mut().take();
        let controller = match previous {
            Some(mut controller) => match controller.follow_layer_element(layer) {
                Ok(()) => controller,
                Err(_) => {
                    controller.close()?;
                    LayerKeyboardClearance::new(layer)?
                }
            },
            None => LayerKeyboardClearance::new(layer)?,
        };
        let author = match self.options.borrow().as_ref() {
            Some(RenderOptions::Context(props)) => props.style.clone(),
            _ => String::new(),
        };
        controller.set_author_style(&author)?;
        self.keyboard.replace(Some(controller));
        Ok(())
    }
    fn write_entrance(&self, surface: &Element) -> Result<(), JsValue> {
        let layer = surface.unchecked_ref::<HtmlElement>();
        if !surface.has_attribute("data-layer-anchored") {
            return write_layer_entrance_side(layer, None);
        }
        let Some(anchor) = self.anchor.borrow().clone() else {
            return write_layer_entrance_side(layer, None);
        };
        let side = if self.config.get().keeps_anchor_clear {
            match geometry::keep_anchor_clear(layer, &anchor)? {
                Some((layer_box, anchor_box)) => layer_entrance_side(layer_box, anchor_box),
                None => read_layer_entrance_side(layer, &anchor)?,
            }
        } else {
            read_layer_entrance_side(layer, &anchor)?
        };
        write_layer_entrance_side(layer, side)
    }
    fn observe_clearance(self: &Rc<Self>) -> Result<(), JsValue> {
        self.clearance_observation.borrow_mut().take();
        if !self.config.get().keeps_anchor_clear {
            return Ok(());
        }
        let (Some(anchor), Some(surface)) = (self.anchor.borrow().clone(), self.current_surface())
        else {
            return Ok(());
        };
        let weak = Rc::downgrade(self);
        let current_anchor = anchor.clone();
        let current_surface = surface.clone();
        let observer = ClearanceObservation::new(&surface, &anchor, move || {
            if let Some(state) = weak.upgrade().filter(|state| {
                state.phase.get() == Phase::Open
                    && state.anchor.borrow().as_ref() == Some(&current_anchor)
                    && state.current_surface().as_ref() == Some(&current_surface)
            }) {
                state.record(
                    geometry::keep_anchor_clear(current_surface.unchecked_ref(), &current_anchor)
                        .map(|_| ()),
                );
            }
        })?;
        self.clearance_observation.replace(Some(observer));
        Ok(())
    }
    fn observe_anchor(self: &Rc<Self>) -> Result<(), JsValue> {
        self.anchor_intersection.borrow_mut().take();
        let (Some(anchor), Some(surface)) = (self.anchor.borrow().clone(), self.current_surface())
        else {
            return Ok(());
        };
        let weak = Rc::downgrade(self);
        let current = anchor.clone();
        let observation = AnchorObservation::visibility(&anchor, move |is_visible| {
            if weak.upgrade().is_some_and(|state| {
                state.phase.get() == Phase::Open && state.anchor.borrow().as_ref() == Some(&current)
            }) {
                if is_visible {
                    let _ = surface.remove_attribute("data-anchor-outside");
                } else {
                    let _ = surface.set_attribute("data-anchor-outside", "");
                }
            }
        })?;
        self.anchor_intersection.replace(Some(observation));
        Ok(())
    }
}
