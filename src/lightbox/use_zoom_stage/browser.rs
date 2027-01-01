mod dom;
mod gestures;

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    Element, Event, EventTarget, FocusOptions, HtmlElement, KeyboardEvent, MouseEvent, Window,
};

use self::Input::{Click, DoubleClick, End, Key, Load, Move, Start, Wheel};
use self::dom::{
    MediaObservation, StageImage, StageWheelEvent, bounds, fires_touch_events, is_rtl,
    natural_size, point, target_element, target_node,
};
use self::gestures::{Pointers, SLOP, TAP_INTERVAL};
use super::super::use_zoom_core::{DismissCompletion, ZoomCore};
use super::super::zoom_stage::{Point, Pose};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

const CONTROLS: &str = "button, a, input, select, textarea, figcaption, [role=\"status\"]";
const KEY_TARGETS: &str = "video, input, textarea, select, [contenteditable], figcaption";

pub(super) fn use_stage_mount(
    on_navigate: EventHandler<isize>,
    on_dismiss: EventHandler<()>,
    dismissal_answer: u64,
) -> impl Fn(MountedEvent) {
    let on_navigate = use_callback(move |step| on_navigate.call(step));
    let on_dismiss = use_callback(move |()| on_dismiss.call(()));
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let answered = controller.clone();
    use_effect(use_reactive(&dismissal_answer, move |answer| {
        if answer == 0 {
            return;
        }
        let state = answered
            .borrow()
            .as_ref()
            .map(|controller| controller.state.clone());
        if let Some(state) = state {
            let mut state = state.borrow_mut();
            if let Err(error) = state.core.reset_answered_dismissal() {
                state.pending_error = Some(error);
            }
            state.refresh_pose();
            state.report_error();
        }
    }));
    let cleanup = controller.clone();
    use_drop(move || clear(&cleanup));
    move |event| {
        clear(&controller);
        let mounted = event
            .data()
            .downcast::<Element>()
            .and_then(|stage| Controller::mount(stage.clone(), on_navigate, on_dismiss).ok());
        *controller.borrow_mut() = mounted;
    }
}

fn clear(controller: &RefCell<Option<Controller>>) {
    let previous = controller.borrow_mut().take();
    drop(previous);
}

struct Controller {
    state: Rc<RefCell<State>>,
    listeners: Vec<InputSubscription>,
    media_observer: Option<MediaObservation>,
    resize_observer: Option<ResizeObservation>,
}

impl Controller {
    fn mount(
        stage: Element,
        on_navigate: EventHandler<isize>,
        on_dismiss: EventHandler<()>,
    ) -> Result<Self, JsValue> {
        let dialog = stage
            .closest("dialog")?
            .ok_or_else(|| JsValue::from_str("Lightbox stage has no containing dialog"))?;
        let view = stage
            .owner_document()
            .and_then(|document| document.default_view())
            .ok_or_else(|| JsValue::from_str("Lightbox stage has no owner view"))?;
        let core = ZoomCore::new(&stage)?;
        let state: Rc<RefCell<State>> = Rc::new_cyclic(|weak| {
            RefCell::new(State {
                dismiss_completed: dismissal_dispatch(weak.clone(), view.clone()),
                stage: stage.clone(),
                dialog: dialog.clone(),
                core,
                pending_error: None,
                view: view.clone(),
                on_navigate,
                on_dismiss,
                media: None,
                media_key: None,
                pose: Pose::default(),
                pointers: Pointers::default(),
            })
        });
        let mut controller = Self {
            state,
            listeners: Vec::new(),
            media_observer: None,
            resize_observer: None,
        };
        let weak = Rc::downgrade(&controller.state);
        controller.media_observer = Some(MediaObservation::new(&view, &stage, move || {
            if let Some(state) = weak.upgrade() {
                state.borrow_mut().sync_media();
            }
        })?);
        let weak = Rc::downgrade(&controller.state);
        let resize = ResizeObservation::new(&view, move |_| {
            if let Some(state) = weak.upgrade() {
                let mut state = state.borrow_mut();
                if let Err(error) = state.core.resize() {
                    state.pending_error = Some(error);
                }
                state.refresh_pose();
                state.report_error();
            }
        })
        .ok_or_else(|| JsValue::from_str("Lightbox stage could not observe its size"))?;
        resize.observe(&stage, ResizeBox::Content);
        controller.resize_observer = Some(resize);

        for (target, name, input, is_capture) in [
            (&dialog, "pointerdown", Start, false),
            (&dialog, "pointermove", Move, false),
            (&dialog, "pointerup", End, false),
            (&dialog, "pointercancel", End, false),
            (&dialog, "lostpointercapture", End, false),
            (&dialog, "click", Click, true),
            (&dialog, "keydown", Key, false),
            (&stage, "dblclick", DoubleClick, false),
            (&stage, "load", Load, true),
            (&stage, "wheel", Wheel, false),
        ] {
            controller.listen(target, name, input, is_capture)?;
        }
        controller.state.borrow_mut().sync_media();
        Ok(controller)
    }

    fn listen(
        &mut self,
        target: &EventTarget,
        name: &str,
        input: Input,
        is_capture: bool,
    ) -> Result<(), JsValue> {
        let weak = Rc::downgrade(&self.state);
        self.listeners.push(listen_input(
            target,
            name,
            move |event| {
                let Some(state) = weak.upgrade() else {
                    return Ok(());
                };
                let action = input.handle(&mut state.borrow_mut(), &event)?;
                if let Some(action) = action {
                    deliver(&state, action);
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture,
                is_passive: false,
                ..InputListenerOptions::default()
            },
        )?);
        Ok(())
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        drop(self.media_observer.take());
        drop(self.resize_observer.take());
        self.state.borrow_mut().reset_interaction();
    }
}

#[derive(Clone, Copy)]
enum Input {
    Start,
    Move,
    End,
    Click,
    Key,
    DoubleClick,
    Load,
    Wheel,
}

impl Input {
    fn handle(self, state: &mut State, event: &Event) -> Result<Option<Action>, JsValue> {
        state.core.check_error()?;
        if state.core.is_leaving() {
            return Ok(None);
        }
        state.refresh_pose();
        match self {
            Self::Start => state.pointer_down(event.unchecked_ref())?,
            Self::Move => state.pointer_move(event.unchecked_ref()),
            Self::End => {
                let action = state.pointer_end(event.unchecked_ref());
                return state.finish_input(action);
            }
            Self::Click => return Ok(state.click(event.unchecked_ref())),
            Self::Key => {
                let action = state.key_down(event.unchecked_ref());
                return state.finish_input(action);
            }
            Self::DoubleClick => state.double_click(event.unchecked_ref()),
            Self::Load => {
                state.core.resize()?;
                state.refresh_pose();
            }
            Self::Wheel => state.wheel(event.unchecked_ref()),
        }
        state.finish_input(None)
    }
}

#[derive(Clone, Copy)]
enum Action {
    Dismiss,
    Previous,
    Next,
    FocusStage,
}

fn deliver(state: &Rc<RefCell<State>>, action: Action) {
    if matches!(action, Action::FocusStage) {
        let stage = state.borrow().stage.clone();
        let focus = FocusOptions::new();
        focus.set_prevent_scroll(true);
        let _ = stage
            .unchecked_ref::<HtmlElement>()
            .focus_with_options(&focus);
        return;
    }
    // Preserve asynchronous requests without keeping an unmounted stage alive.
    let weak = Rc::downgrade(state);
    let task = Closure::once_into_js(move || {
        let Some(state) = weak.upgrade() else { return };
        let (on_navigate, on_dismiss) = {
            let state = state.borrow();
            (state.on_navigate, state.on_dismiss)
        };
        match action {
            Action::Dismiss => on_dismiss.call(()),
            Action::Previous => on_navigate.call(-1),
            Action::Next => on_navigate.call(1),
            Action::FocusStage => {}
        }
    });
    state.borrow().view.queue_microtask(task.unchecked_ref());
}

fn dismissal_dispatch(weak: Weak<RefCell<State>>, view: Window) -> Rc<dyn Fn(DismissCompletion)> {
    Rc::new(move |completion| {
        let weak = weak.clone();
        let task = Closure::once_into_js(move || {
            if !completion.is_current() {
                return;
            }
            let Some(state) = weak.upgrade() else {
                return;
            };
            let notify = {
                let mut state = state.borrow_mut();
                // A preceding microtask may have replaced the DOM before its
                // mutation observer has invalidated this completion generation.
                if Media::find(&state.stage) != state.media
                    || state.stage.get_attribute("data-media-key") != state.media_key
                {
                    state.sync_media();
                    return;
                }
                if !completion.is_current() {
                    return;
                }
                state.on_dismiss
            };
            notify.call(());
        });
        view.queue_microtask(task.unchecked_ref());
    })
}

#[derive(PartialEq)]
enum Media {
    Image(StageImage),
    Video(Element),
}

impl Media {
    fn find(stage: &Element) -> Option<Self> {
        let element = stage.query_selector("img, video").ok().flatten()?;
        if element.namespace_uri().as_deref() != Some("http://www.w3.org/1999/xhtml") {
            return None;
        }
        match element.local_name().as_str() {
            "img" => Some(Self::Image(element.unchecked_into())),
            "video" => Some(Self::Video(element)),
            _ => None,
        }
    }
}

struct State {
    stage: Element,
    dialog: Element,
    view: Window,
    core: ZoomCore,
    pending_error: Option<JsValue>,
    dismiss_completed: Rc<dyn Fn(DismissCompletion)>,
    on_navigate: EventHandler<isize>,
    on_dismiss: EventHandler<()>,
    media: Option<Media>,
    media_key: Option<String>,
    pose: Pose,
    pointers: Pointers,
}

impl State {
    fn zoomable(&self) -> bool {
        matches!(self.media, Some(Media::Image(_))) && flag(&self.stage, "data-zoom")
    }

    fn gallery(&self) -> bool {
        flag(&self.stage, "data-gallery")
    }

    fn paint(&mut self) {
        let Some(Media::Image(image)) = &self.media else {
            return;
        };
        let stage = bounds(&self.stage);
        let fitted = self
            .core
            .fitted_bounds()
            .map_or_else(|| stage.fit(natural_size(image)), |bounds| bounds.size);
        self.pose.bound_pan(stage, fitted);
        if let Err(error) = self.core.write_pose(self.pose) {
            self.pending_error = Some(error);
        }
    }

    fn reset_interaction(&mut self) {
        self.stop_momentum();
        self.pointers.reset();
        self.pose = Pose::default();
    }

    fn sync_media(&mut self) {
        let next = Media::find(&self.stage);
        let media_key = self.stage.get_attribute("data-media-key");
        if next != self.media || media_key != self.media_key {
            self.reset_interaction();
            self.media = next;
            self.media_key = media_key;
            let image = match &self.media {
                Some(Media::Image(image)) => Some(image.unchecked_ref::<HtmlElement>()),
                _ => None,
            };
            if let Err(error) = self.core.attach(image) {
                self.pending_error = Some(error);
            }
        }
        // Changing only zoom availability must not repaint over a live
        // dismissal or invalidate its completion without releasing Leaving.
        if self.core.has_dismiss_interaction() {
            self.report_error();
            return;
        }
        if !self.zoomable() {
            self.stop_momentum();
            self.pose.scale = 1.0;
            let _ = self.stage.remove_attribute("aria-pressed");
            let _ = self.stage.remove_attribute("data-zoomed");
        }
        self.paint();
        self.report_error();
    }

    fn over_media(&self, event: &Event, at: Point) -> bool {
        match &self.media {
            Some(Media::Video(video)) => video.contains(target_node(event).as_ref()),
            Some(Media::Image(image)) => {
                let stage = bounds(&self.stage);
                let fitted = self
                    .core
                    .fitted_bounds()
                    .map_or_else(|| stage.fit(natural_size(image)), |bounds| bounds.size);
                self.pose.hits_image(stage, fitted, at)
            }
            None => false,
        }
    }

    fn zoom_at(&mut self, next: f64, from: Point, to: Point) {
        self.pose.zoom_at(bounds(&self.stage), next, from, to);
        self.paint();
    }

    fn toggle_zoom(&mut self, at: Point, is_touch_release: bool) {
        if let Err(error) = self.core.toggle(Some(at), is_touch_release) {
            self.pending_error = Some(error);
        }
    }

    fn pan_by(&mut self, dx: f64, dy: f64) {
        self.pose.offset.x += dx;
        self.pose.offset.y += dy;
        self.paint();
    }

    fn navigate(&self, is_forward: bool) -> Action {
        if is_forward != is_rtl(&self.view, &self.stage) {
            Action::Next
        } else {
            Action::Previous
        }
    }

    fn click(&mut self, event: &MouseEvent) -> Option<Action> {
        let start = self.pointers.background_down.take();
        if protected_target(event) {
            return None;
        }
        if let Some(Media::Video(video)) = &self.media
            && video.contains(target_node(event).as_ref())
        {
            if self.pointers.suppress_click {
                event.prevent_default();
                event.stop_propagation();
            }
            return None;
        }
        let at = point(event)?;
        if event.detail() == 0 {
            if target_element(event).as_ref() == Some(&self.stage) && self.zoomable() {
                self.toggle_zoom(bounds(&self.stage).center(), false);
            }
            return None;
        }
        if self.pointers.suppress_click {
            return None;
        }
        if self.over_media(event, at) {
            return self.zoomable().then_some(Action::FocusStage);
        }
        start
            .filter(|start| at.delta_from(*start).length() < SLOP)
            .map(|_| Action::Dismiss)
    }

    fn double_click(&mut self, event: &MouseEvent) {
        if let Some(at) = point(event)
            && !self.pointers.suppress_click
            && self.zoomable()
            && self.over_media(event, at)
            && event.time_stamp() - self.pointers.last_touch > TAP_INTERVAL
            && !fires_touch_events(event)
        {
            event.prevent_default();
            self.toggle_zoom(at, false);
        }
    }

    fn wheel(&mut self, event: &StageWheelEvent) {
        if !self.zoomable() || (!event.ctrl_key() && self.pose.scale == 1.0) {
            return;
        }
        let Some(at) = point(event) else { return };
        event.prevent_default();
        self.stop_momentum();
        let unit = match event.delta_mode() {
            1 => 16.0,
            2 => f64::from(self.stage.client_height()),
            _ => 1.0,
        };
        if event.ctrl_key() {
            let next = self.pose.scale * (-event.delta_y() * unit * 0.008).exp();
            self.zoom_at(next, at, at);
        } else {
            self.pan_by(-event.delta_x() * unit, -event.delta_y() * unit);
        }
    }

    fn key_down(&mut self, event: &KeyboardEvent) -> Option<Action> {
        if event.default_prevented() || event.alt_key() || event.meta_key() || event.ctrl_key() {
            return None;
        }
        let target = target_element(event)?;
        if closest(&target, KEY_TARGETS).is_some()
            || closest(&target, "dialog").as_ref() != Some(&self.dialog)
        {
            return None;
        }
        let key = event.key();
        if self.zoomable()
            && (matches!(key.as_str(), "+" | "=" | "-" | "0")
                || (target == self.stage && matches!(key.as_str(), "Enter" | " ")))
        {
            event.prevent_default();
            if !event.repeat() {
                if key == "0" {
                    if let Err(error) = self.core.fit() {
                        self.pending_error = Some(error);
                    }
                } else if let Err(error) = self.core.toggle(None, false) {
                    self.pending_error = Some(error);
                }
            }
        } else if self.core.is_zoomed() {
            let (dx, dy) = match key.as_str() {
                "ArrowLeft" => (60.0, 0.0),
                "ArrowRight" => (-60.0, 0.0),
                "ArrowUp" => (0.0, 60.0),
                "ArrowDown" => (0.0, -60.0),
                _ => return None,
            };
            event.prevent_default();
            if let Err(error) = self.core.pan_by(dx, dy) {
                self.pending_error = Some(error);
            }
        } else if !self.core.is_zoomed()
            && self.gallery()
            && matches!(key.as_str(), "ArrowLeft" | "ArrowRight")
        {
            event.prevent_default();
            return Some(self.navigate(key == "ArrowRight"));
        }
        None
    }

    fn refresh_pose(&mut self) {
        if let Some(pose) = self.core.current_pose(self.pose.drag_y) {
            self.pose = pose;
        }
    }

    fn finish_input(&mut self, action: Option<Action>) -> Result<Option<Action>, JsValue> {
        match self.pending_error.take() {
            Some(error) => Err(error),
            None => Ok(action),
        }
    }

    fn report_error(&mut self) {
        if self.pending_error.take().is_some() {
            web_sys::console::error_1(&JsValue::from_str(
                "Lightbox could not synchronize its photo motion",
            ));
        }
    }

    fn stop_momentum(&mut self) {
        if let Err(error) = self.core.catch() {
            self.pending_error = Some(error);
        }
        self.refresh_pose();
    }

    fn start_momentum(&mut self, velocity: Point) {
        // Pointer samples use milliseconds; the canonical decay uses units/second.
        if let Err(error) = self
            .core
            .coast(Point::new(velocity.x * 1000.0, velocity.y * 1000.0))
        {
            self.pending_error = Some(error);
        }
    }
}

fn flag(element: &Element, attribute: &str) -> bool {
    element.get_attribute(attribute).as_deref() == Some("true")
}

fn closest(element: &Element, selector: &str) -> Option<Element> {
    element.closest(selector).ok().flatten()
}

fn protected_target(event: &Event) -> bool {
    target_element(event).is_some_and(|target| closest(&target, CONTROLS).is_some())
}
