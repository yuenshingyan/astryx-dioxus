use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::EventHandler;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function};
use web_sys::{
    Document, Element, Event, EventTarget, KeyboardEvent, MediaQueryList, MouseEvent, PointerEvent,
    Window,
};

use crate::utils::input_stream::InputSubscription;

use super::dropdown_submenus::{SubMenus, tab_stops, tab_within};
use super::menu_item_roles::{
    ACTION_ROW, BRANCH, activate_row, disabled, focus, focus_on_hover, has_command_modifier,
    is_activation, level_of, move_within, owns, plain_label, release_click, row_of, rows,
};
use super::menu_platform::{
    InertPeers, Observation, Timer, attr, computed, contains, field, flag, hide, hit_test, html,
    is_open, listen, matches, mouse_point, now, point_within, show, style, supports,
    supports_popover, target,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Preview,
    Pointer,
    First,
    Last,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Presentation {
    Default,
    Popover,
    Adaptive,
    Sheet,
}

struct Anchor {
    control: Element,
    name: String,
    previous: String,
    priority: String,
}

impl Anchor {
    fn new(control: Element, name: String) -> Option<Self> {
        let style = html(&control)?.style();
        let previous = style.get_property_value("anchor-name").ok()?;
        let priority = style.get_property_priority("anchor-name");
        style.set_property("anchor-name", &name).ok()?;
        Some(Self {
            control,
            name,
            previous,
            priority,
        })
    }
}

impl Drop for Anchor {
    fn drop(&mut self) {
        if let Some(control) = html(&self.control) {
            let style = control.style();
            if style.get_property_value("anchor-name").ok().as_ref() == Some(&self.name) {
                let _ =
                    style.set_property_with_priority("anchor-name", &self.previous, &self.priority);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PointerModel {
    Mouse,
    HeldPopover,
    Handoff,
}

impl PointerModel {
    fn follows_surface(self) -> bool {
        self != Self::Handoff
    }
}

struct Press {
    id: i32,
    phase: PressPhase,
}

enum PressPhase {
    Closing,
    Waiting {
        model: PointerModel,
        origin: (f64, f64),
        _timer: Option<Timer>,
    },
    Opened {
        model: PointerModel,
        since: f64,
        tracking: Tracking,
    },
}

enum Tracking {
    AwaitingMove,
    Handoff((f64, f64)),
    Active { start_row: Option<Element> },
}

struct State {
    surface: Element,
    document: Document,
    view: Window,
    compact: Option<MediaQueryList>,
    submenus: SubMenus,
    notify: EventHandler<bool>,
    sheet_changed: EventHandler<bool>,
    press: RefCell<Option<Press>>,
    held_row: RefCell<Option<Element>>,
    ignore_until: Rc<Cell<Option<f64>>>,
    pending_open: Cell<Option<Entry>>,
    pending_frame: RefCell<Option<Timer>>,
    requested_close: Cell<bool>,
    initialized: Cell<bool>,
    last_sheet: Cell<Option<bool>>,
    last_presentation: Cell<Option<Presentation>>,
    last_controlled: Cell<Option<bool>>,
    last_diagnostic: RefCell<Option<String>>,
    anchor: RefCell<Option<Anchor>>,
    inert: RefCell<InertPeers>,
}

pub(super) struct Controller {
    state: Rc<State>,
    listeners: Vec<InputSubscription>,
    observers: Vec<Observation>,
}

impl Controller {
    pub(super) fn mount(
        surface: Element,
        notify: EventHandler<bool>,
        sheet_changed: EventHandler<bool>,
    ) -> Option<Self> {
        if !supports_popover(&surface) {
            return None;
        }
        let document = surface.owner_document()?;
        let view = document.default_view()?;
        let compact = view
            .match_media("(max-width: 639px) and (pointer: coarse)")
            .ok()
            .flatten();
        let ignore_until = Rc::new(Cell::new(None));
        let guard = ignore_until.clone();
        let clock = view.clone();
        // Suppress compatibility clicks before submenu capture sees them.
        let capture_click = listen(document.as_ref(), "click", true, false, move |event| {
            let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
                return;
            };
            if mouse.detail() > 0 && guard.get().is_some_and(|until| now(&clock) <= until) {
                guard.set(None);
                event.prevent_default();
                event.stop_immediate_propagation();
            }
        });
        let root_surface = surface.clone();
        let trigger_surface = surface.clone();
        let submenus = SubMenus::mount(
            surface.clone(),
            move || root(&root_surface),
            move || trigger(&trigger_surface),
        )?;
        let state = Rc::new(State {
            surface,
            document,
            view,
            compact,
            submenus,
            notify,
            sheet_changed,
            press: Default::default(),
            held_row: Default::default(),
            ignore_until,
            pending_open: Cell::new(None),
            pending_frame: Default::default(),
            requested_close: Cell::new(false),
            initialized: Cell::new(false),
            last_sheet: Cell::new(None),
            last_presentation: Cell::new(None),
            last_controlled: Cell::new(None),
            last_diagnostic: Default::default(),
            anchor: Default::default(),
            inert: Default::default(),
        });
        let mut controller = Self {
            state: state.clone(),
            listeners: capture_click.into_iter().collect(),
            observers: Vec::new(),
        };
        let doc = state.document.as_ref();
        let surface = state.surface.as_ref();
        if let Some(compact) = &state.compact {
            controller.listen(compact.as_ref(), "change", false, State::sync_event);
        }
        controller.listen(doc, "click", false, |state, event| state.click(event));
        controller.listen(doc, "auxclick", false, |state, event| {
            state.aux_click(event)
        });
        controller.listen(surface, "pointermove", true, |state, event| {
            state.row_hover(event)
        });
        controller.listen(doc, "keydown", false, |state, event| state.key(event));
        controller.listen(doc, "pointerdown", true, |state, _| {
            state.ignore_until.set(None)
        });
        controller.listen(doc, "pointerdown", false, State::down);
        controller.listen(doc, "pointermove", false, |state, event| {
            state.move_pointer(event)
        });
        for name in ["pointerup", "pointercancel"] {
            controller.listen(doc, name, false, |state, event| state.end_press(event));
        }
        controller.listen(state.view.as_ref(), "blur", false, |state, _| {
            state.clear_press()
        });
        controller.listen(doc, "touchmove", false, |state, event| {
            if state.press.borrow().as_ref().is_some_and(|press| matches!(press.phase, PressPhase::Opened { model, .. } if model != PointerModel::Mouse)) && is_open(&state.surface) && event.cancelable() { event.prevent_default(); }
        });
        controller.listen(doc, "contextmenu", false, |state, event| {
            if state
                .press
                .borrow()
                .as_ref()
                .is_some_and(|press| matches!(press.phase, PressPhase::Opened { .. }))
                && trigger(&state.surface)
                    .is_some_and(|control| contains(&control, target(&event).as_ref()))
            {
                event.prevent_default();
            }
        });
        controller.listen(surface, "focusin", false, |state, _| {
            if is_open(&state.surface) {
                state.engage_modal();
            }
        });
        controller.listen(surface, "toggle", false, |state, event| {
            if target(&event).as_ref() == Some(&state.surface) && !is_open(&state.surface) {
                state.release_modal();
                state.disclose();
            }
        });
        let weak = Rc::downgrade(&state);
        if let Some(observer) = Observation::new(&state.view, move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        }) {
            observer.watch(
                &state.surface,
                false,
                false,
                &[
                    "data-menu-controlled",
                    "data-menu-list",
                    "data-menu-presentation",
                    "data-menu-regions",
                    "data-menu-width",
                    "data-menu-max-height",
                    "data-menu-diagnostic",
                ],
            );
            controller.observers.push(observer);
        }
        let weak = Rc::downgrade(&state);
        if let Some(observer) = Observation::new(&state.view, move || {
            if let Some(state) = weak.upgrade() {
                let changed = state.anchor.borrow().as_ref().map(|anchor| &anchor.control)
                    != trigger(&state.surface).as_ref();
                if changed {
                    state.sync();
                }
            }
        }) {
            observer.watch(&state.document, true, true, &["id"]);
            controller.observers.push(observer);
        }
        state.sync();
        Some(controller)
    }

    fn listen(
        &mut self,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
        callback: impl Fn(&Rc<State>, Event) + 'static,
    ) {
        let weak = Rc::downgrade(&self.state);
        self.listeners
            .extend(listen(target, name, is_capture, false, move |event| {
                if let Some(state) = weak.upgrade().filter(|state| state.surface.is_connected()) {
                    callback(&state, event);
                }
            }));
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        self.observers.clear();
        self.state.pending_frame.borrow_mut().take();
        self.state.clear_press();
        self.state.submenus.close_levels();
        self.state.release_modal();
        self.state.anchor.borrow_mut().take();
        hide(&self.state.surface);
    }
}

fn root(surface: &Element) -> Option<Element> {
    surface
        .owner_document()?
        .get_element_by_id(&surface.get_attribute("data-menu-list")?)
}

fn trigger(surface: &Element) -> Option<Element> {
    surface
        .owner_document()?
        .get_element_by_id(&format!("{}-trigger", surface.id()))
}

impl State {
    fn is_sheet(&self) -> bool {
        self.surface.has_attribute("data-menu-sheet")
    }
    fn is_modal(&self) -> bool {
        self.surface.get_attribute("role").as_deref() == Some("dialog")
    }

    fn presentation(&self) -> Presentation {
        match self
            .surface
            .get_attribute("data-menu-presentation")
            .as_deref()
        {
            Some("adaptive") => Presentation::Adaptive,
            Some("sheet") => Presentation::Sheet,
            Some("popover") => Presentation::Popover,
            _ => Presentation::Default,
        }
    }

    fn focus_entry(&self, list: &Element, mode: Entry) {
        let row = match mode {
            Entry::First => rows(list, true).into_iter().find(|row| !disabled(row)),
            Entry::Last => rows(list, true).into_iter().rfind(|row| !disabled(row)),
            Entry::Pointer | Entry::Preview => None,
        };
        focus(row.as_ref().map_or(list, |row| row.as_ref()));
    }

    fn engage_modal(&self) {
        if self.is_modal() {
            self.inert
                .borrow_mut()
                .engage(&self.surface, &self.document);
        }
    }

    fn release_modal(&self) {
        drop(self.inert.take());
    }

    fn disclose(&self) {
        let (Some(control), Some(root)) = (trigger(&self.surface), root(&self.surface)) else {
            return;
        };
        let (popup, id) = if self.is_modal() {
            ("dialog", self.surface.id())
        } else {
            ("menu", root.id())
        };
        attr(&control, "aria-haspopup", Some(popup));
        attr(&control, "aria-controls", Some(&id));
        attr(
            &control,
            "aria-expanded",
            Some(if is_open(&self.surface) {
                "true"
            } else {
                "false"
            }),
        );
    }

    fn show(&self, mode: Entry) {
        let Some(control) = trigger(&self.surface) else {
            return;
        };
        if is_open(&self.surface) {
            return;
        }
        self.submenus.menu_opened();
        let active = self.document.active_element();
        if !show(&self.surface, &control) {
            return;
        }
        self.disclose();
        if mode == Entry::Preview {
            let current = self.document.active_element();
            if current != active {
                self.release_modal();
                if self.is_body(active.as_ref()) {
                    if let Some(current) = current.as_ref().and_then(html) {
                        let _ = current.blur();
                    }
                } else if let Some(active) = active {
                    focus(&active);
                }
            }
        } else {
            if let Some(list) = root(&self.surface) {
                self.focus_entry(&list, mode);
            }
            self.engage_modal();
        }
    }

    fn is_body(&self, active: Option<&Element>) -> bool {
        self.document.body().as_ref().map(|body| body.as_ref()) == active
    }

    fn hide(&self) {
        if !is_open(&self.surface) {
            return;
        }
        let active = self.document.active_element();
        self.submenus.close_levels();
        if !self
            .press
            .borrow()
            .as_ref()
            .is_some_and(|press| matches!(press.phase, PressPhase::Closing))
        {
            self.clear_press();
        }
        self.release_modal();
        hide(&self.surface);
        self.disclose();
        if (self.is_body(active.as_ref()) || contains(&self.surface, active.as_ref()))
            && let Some(control) = trigger(&self.surface)
        {
            focus(&control);
        }
    }

    fn request(self: &Rc<Self>, next: bool, mode: Entry) {
        if next == is_open(&self.surface) {
            return;
        }
        if self.surface.has_attribute("data-menu-controlled") {
            if next {
                self.pending_open.set(Some(mode));
                let weak = Rc::downgrade(self);
                *self.pending_frame.borrow_mut() = Timer::frame(&self.view, move || {
                    let Some(state) = weak.upgrade() else {
                        return;
                    };
                    let weak = Rc::downgrade(&state);
                    *state.pending_frame.borrow_mut() = Timer::frame(&state.view, move || {
                        if let Some(state) = weak.upgrade() {
                            state.pending_open.set(None);
                        }
                    });
                });
            } else {
                self.requested_close.set(true);
            }
        } else if next {
            self.show(mode);
        } else {
            self.hide();
        }
        self.notify.call(next);
    }

    fn sync_event(state: &Rc<Self>, _: Event) {
        state.sync();
    }

    fn sync(&self) {
        let control = trigger(&self.surface);
        let has_new_control =
            self.anchor.borrow().as_ref().map(|anchor| &anchor.control) != control.as_ref();
        if has_new_control {
            self.clear_press();
            self.ignore_until.set(None);
            self.pending_frame.borrow_mut().take();
            self.pending_open.set(None);
            self.anchor.borrow_mut().take();
            *self.anchor.borrow_mut() = control
                .clone()
                .and_then(|control| Anchor::new(control, format!("--{}", self.surface.id())));
        }
        let diagnostic = self.surface.get_attribute("data-menu-diagnostic");
        if diagnostic != *self.last_diagnostic.borrow() {
            if let Some(issue) = &diagnostic {
                let console = field(self.view.as_ref(), "console");
                if let Ok(warn) = field(&console, "warn").dyn_into::<Function>() {
                    let _ = warn.apply(
                        &console,
                        &Array::of1(&JsValue::from_str(&format!("DropdownMenu: {issue}"))),
                    );
                }
            }
            *self.last_diagnostic.borrow_mut() = diagnostic;
        }
        let presentation = self.presentation();
        let sheet = presentation == Presentation::Sheet
            || (presentation == Presentation::Adaptive
                && self.compact.as_ref().is_some_and(MediaQueryList::matches));
        let modal =
            sheet || self.surface.get_attribute("data-menu-regions").as_deref() == Some("true");
        let was_modal = self.is_modal();
        let last_sheet = self.last_sheet.replace(Some(sheet));
        let last_presentation = self.last_presentation.replace(Some(presentation));
        let changed = last_sheet.is_some_and(|previous| previous != sheet);
        if changed {
            self.submenus.close_levels();
        }
        flag(&self.surface, "data-menu-sheet", sheet);
        let list = root(&self.surface);
        attr(
            &self.surface,
            "role",
            Some(if modal {
                "dialog"
            } else if list.as_ref() == Some(&self.surface) {
                "menu"
            } else {
                "none"
            }),
        );
        attr(&self.surface, "aria-modal", modal.then_some("true"));
        if was_modal && !modal {
            self.release_modal();
        }
        if (changed || was_modal != modal)
            && is_open(&self.surface)
            && contains(&self.surface, self.document.active_element().as_ref())
        {
            if changed && let Some(list) = &list {
                self.focus_entry(list, Entry::First);
            }
            self.engage_modal();
        }
        if presentation == Presentation::Adaptive
            && (last_sheet != Some(sheet) || last_presentation != Some(presentation))
        {
            self.sheet_changed.call(sheet);
        }
        let width = self.surface.get_attribute("data-menu-width");
        style(&self.surface, "inline-size", None);
        style(&self.surface, "--_menu-width", None);
        if !sheet
            && let Some(width) = width
                .as_deref()
                .map(str::trim)
                .filter(|width| !width.is_empty() && supports(&self.view, "inline-size", width))
        {
            if supports(
                &self.view,
                "min-inline-size",
                &format!("min({width}, 100dvi)"),
            ) {
                style(&self.surface, "--_menu-width", Some(width));
            } else {
                style(&self.surface, "inline-size", Some(width));
                style(&self.surface, "--_menu-width", Some("0px"));
            }
        }
        let height = self.surface.get_attribute("data-menu-max-height");
        style(
            &self.surface,
            "--_menu-max-height",
            Some(height.as_deref().unwrap_or("300px")),
        );
        let controlled = self
            .surface
            .get_attribute("data-menu-controlled")
            .and_then(|value| value.parse().ok());
        let previous = self.last_controlled.replace(controlled);
        if previous != controlled {
            match controlled {
                Some(true) => self.show(if self.initialized.get() {
                    self.pending_open.get().unwrap_or(Entry::First)
                } else {
                    Entry::Preview
                }),
                Some(false) => {
                    let notify = is_open(&self.surface)
                        && previous == Some(true)
                        && !self.requested_close.get();
                    self.hide();
                    if notify {
                        self.notify.call(false);
                    }
                }
                None => {}
            }
            self.pending_open.set(None);
            self.requested_close.set(false);
        } else if has_new_control
            && controlled == Some(true)
            && !is_open(&self.surface)
            && control.is_some()
        {
            self.show(Entry::Preview);
        }
        self.initialized.set(true);
        self.disclose();
    }

    fn clear_press(&self) {
        self.press.borrow_mut().take();
        self.light(None);
    }

    fn light(&self, row: Option<Element>) {
        let mut held = self.held_row.borrow_mut();
        if *held == row {
            return;
        }
        if let Some(previous) = held.take() {
            flag(&previous, "data-menu-held", false);
        }
        if let Some(row) = &row {
            flag(row, "data-menu-held", true);
        }
        *held = row;
    }

    fn inside(&self, node: Option<&Element>, (x, y): (f64, f64)) -> bool {
        contains(&self.surface, node)
            && (node != Some(&self.surface)
                || !self.is_modal()
                || point_within(&self.surface, x, y))
    }

    fn click(self: &Rc<Self>, event: Event) {
        let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        if mouse.button() != 0 {
            return;
        }
        let node = target(&event);
        if let Some(control) =
            trigger(&self.surface).filter(|control| contains(control, node.as_ref()))
        {
            if !event.default_prevented() && !disabled(&control) {
                self.request(
                    !is_open(&self.surface),
                    if mouse.detail() == 0 {
                        Entry::First
                    } else {
                        Entry::Pointer
                    },
                );
            }
            return;
        }
        if !is_open(&self.surface) || !self.inside(node.as_ref(), mouse_point(mouse)) {
            return;
        }
        let Some(row) = node.and_then(|node| row_of(&self.surface, &node)) else {
            return;
        };
        if disabled(&row)
            || (event.default_prevented() && !matches(&row, ACTION_ROW))
            || matches(&row, BRANCH)
            || self.submenus.handle_back(&row)
        {
            return;
        }
        if !row.has_attribute("data-astryx-menu-keep-open") {
            self.request(false, Entry::First);
        }
    }

    fn aux_click(self: &Rc<Self>, event: Event) {
        let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let node = target(&event);
        if !is_open(&self.surface)
            || mouse.button() != 1
            || !self.inside(node.as_ref(), mouse_point(mouse))
        {
            return;
        }
        if node
            .and_then(|node| row_of(&self.surface, &node))
            .is_some_and(|row| {
                !disabled(&row)
                    && matches(&row, ACTION_ROW)
                    && matches(&row, "a[href]:not([data-astryx-menu-keep-open])")
            })
        {
            self.request(false, Entry::First);
        }
    }

    fn row_hover(&self, event: Event) {
        if self.press.borrow().is_some() || !is_open(&self.surface) {
            return;
        }
        if let (Some(pointer), Some(row)) = (
            event.dyn_ref::<PointerEvent>(),
            target(&event).and_then(|node| row_of(&self.surface, &node)),
        ) && (matches(&row, ACTION_ROW)
            || matches(&row, "[role=menuitemcheckbox],[role=menuitemradio]"))
        {
            focus_on_hover(&row, pointer);
        }
    }

    fn down(self: &Rc<Self>, event: Event) {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        let id = pointer.pointer_id();
        if !pointer.is_primary() {
            if self
                .press
                .borrow()
                .as_ref()
                .is_some_and(|press| press.id != id)
            {
                self.clear_press();
            }
            return;
        }
        if pointer.button() != 0 {
            return;
        }
        self.clear_press();
        self.pending_open.set(None);
        self.requested_close.set(false);
        let node = target(&event);
        let is_mouse = pointer.pointer_type() == "mouse";
        let modified =
            pointer.shift_key() || pointer.ctrl_key() || pointer.alt_key() || pointer.meta_key();
        let Some(control) =
            trigger(&self.surface).filter(|control| contains(control, node.as_ref()))
        else {
            if !is_open(&self.surface) {
                return;
            }
            if !self.inside(node.as_ref(), mouse_point(pointer)) {
                self.request(false, Entry::First);
            } else if !event.default_prevented()
                && is_mouse
                && !modified
                && let Some(row) = node.and_then(|node| row_of(&self.surface, &node))
            {
                let lit = (!disabled(&row)).then(|| row.clone());
                *self.press.borrow_mut() = Some(Press {
                    id,
                    phase: PressPhase::Opened {
                        model: PointerModel::Mouse,
                        since: now(&self.view),
                        tracking: Tracking::Active {
                            start_row: Some(row),
                        },
                    },
                });
                self.light(lit);
            }
            return;
        };
        if event.default_prevented()
            || disabled(&control)
            || self.is_sheet()
            || (is_mouse && modified)
        {
            return;
        }
        if is_open(&self.surface) {
            if is_mouse {
                self.request(false, Entry::First);
                *self.press.borrow_mut() = Some(Press {
                    id,
                    phase: PressPhase::Closing,
                });
                event.prevent_default();
            }
            return;
        }
        let (model, delay) = if is_mouse {
            (PointerModel::Mouse, 0)
        } else if self.presentation() == Presentation::Popover {
            (PointerModel::HeldPopover, 500)
        } else {
            (
                PointerModel::Handoff,
                if in_scroller(&control) { 150 } else { 0 },
            )
        };
        let weak = Rc::downgrade(self);
        let timer = (delay > 0)
            .then(|| {
                Timer::new(&self.view, delay, move || {
                    if let Some(state) = weak.upgrade() {
                        state.open_from_press(id);
                    }
                })
            })
            .flatten();
        *self.press.borrow_mut() = Some(Press {
            id,
            phase: PressPhase::Waiting {
                model,
                origin: mouse_point(pointer),
                _timer: timer,
            },
        });
        if delay == 0 {
            self.open_from_press(id);
        }
        if is_mouse {
            event.prevent_default();
        }
    }

    fn open_from_press(self: &Rc<Self>, id: i32) {
        if !self.surface.is_connected() {
            return;
        }
        {
            let mut pressed = self.press.borrow_mut();
            let Some(press) = pressed.as_mut().filter(|press| press.id == id) else {
                return;
            };
            let PressPhase::Waiting { model, .. } = press.phase else {
                return;
            };
            press.phase = PressPhase::Opened {
                model,
                since: now(&self.view),
                tracking: Tracking::AwaitingMove,
            };
        }
        self.request(true, Entry::Pointer);
    }

    fn move_pointer(&self, event: Event) {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        let point = mouse_point(pointer);
        let node = {
            let mut pressed = self.press.borrow_mut();
            let Some(press) = pressed
                .as_mut()
                .filter(|press| press.id == pointer.pointer_id())
            else {
                return;
            };
            match &mut press.phase {
                PressPhase::Closing => return,
                PressPhase::Waiting { origin, .. } => {
                    if distance(*origin, point) > 13.0 {
                        drop(pressed);
                        self.clear_press();
                    }
                    return;
                }
                PressPhase::Opened {
                    model, tracking, ..
                } => {
                    let node = hit_test(&self.document, pointer);
                    let active = match tracking {
                        Tracking::Active { .. } => true,
                        _ if model.follows_surface() => self.inside(node.as_ref(), point),
                        Tracking::Handoff(start) => distance(*start, point) >= 10.0,
                        Tracking::AwaitingMove => {
                            // Measure from the first position delivered after opening.
                            *tracking = Tracking::Handoff(point);
                            false
                        }
                    };
                    if active && !matches!(tracking, Tracking::Active { .. }) {
                        *tracking = Tracking::Active { start_row: None };
                    }
                    if !active {
                        return;
                    }
                    node
                }
            }
        };
        if is_open(&self.surface) {
            let enabled = node
                .and_then(|node| row_of(&self.surface, &node))
                .filter(|row| !disabled(row));
            self.light(enabled.clone());
            if let Some(next) = enabled.or_else(|| self.submenus.active_list()) {
                focus(&next);
            }
        }
    }

    fn end_press(self: &Rc<Self>, event: Event) {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        let press = {
            let mut press = self.press.borrow_mut();
            if press
                .as_ref()
                .is_none_or(|press| press.id != pointer.pointer_id())
            {
                return;
            }
            press.take()
        };
        self.light(None);
        let Some(press) = press else {
            return;
        };
        if event.type_() != "pointerup" {
            return;
        }
        let time = now(&self.view);
        match press.phase {
            PressPhase::Closing => self.ignore_until.set(Some(time + 500.0)),
            PressPhase::Waiting { .. } => {}
            PressPhase::Opened {
                model,
                since,
                tracking,
            } => {
                let node = hit_test(&self.document, pointer);
                let (x, y) = mouse_point(pointer);
                let row = node.as_ref().and_then(|node| row_of(&self.surface, node));
                if let Tracking::Active {
                    start_row: Some(start),
                } = &tracking
                    && row.as_ref() == Some(start)
                {
                    return;
                }
                let can_pick = is_open(&self.surface)
                    && (matches!(tracking, Tracking::Active { .. })
                        || (model.follows_surface() && time - since >= 300.0));
                self.ignore_until.set(Some(time + 500.0));
                if !can_pick {
                    return;
                }
                if let Some(row) = row.filter(|row| !disabled(row)) {
                    release_click(&row, pointer, true);
                } else if model == PointerModel::Mouse
                    && !self.inside(node.as_ref(), (x, y))
                    && !trigger(&self.surface).is_some_and(|control| point_within(&control, x, y))
                {
                    self.request(false, Entry::First);
                }
            }
        }
    }

    fn key(self: &Rc<Self>, event: Event) {
        let (Some(key), Some(target), Some(control)) = (
            event.dyn_ref::<KeyboardEvent>(),
            target(&event),
            trigger(&self.surface),
        ) else {
            return;
        };
        if event.default_prevented() || key.is_composing() {
            return;
        }
        let name = key.key();
        if contains(&control, Some(&target))
            && !disabled(&control)
            && matches!(name.as_str(), "ArrowDown" | "ArrowUp" | "Enter" | " ")
        {
            if has_command_modifier(key) {
                return;
            }
            event.prevent_default();
            if key.repeat() {
                return;
            }
            let mode = if name == "ArrowUp" {
                Entry::Last
            } else {
                Entry::First
            };
            if is_open(&self.surface) && name.starts_with("Arrow") {
                if let Some(list) = self.submenus.active_list() {
                    self.focus_entry(&list, mode);
                }
            } else {
                self.request(!is_open(&self.surface), mode);
            }
            return;
        }
        if !is_open(&self.surface)
            || (!contains(&self.surface, Some(&target)) && !contains(&control, Some(&target)))
            || self.submenus.handle_key(key)
        {
            return;
        }
        match name.as_str() {
            "Escape" => {
                event.prevent_default();
                self.request(false, Entry::First);
            }
            "Tab" if self.is_modal() => {
                let (Some(root), Some(stop)) = (root(&self.surface), self.submenus.active_list())
                else {
                    return;
                };
                let stops = tab_stops(&self.surface, &stop, "[data-menu-region=");
                let from_menu = contains(&root, Some(&target));
                event.prevent_default();
                self.submenus.close_flyouts();
                let active = self.document.active_element();
                tab_within(
                    key,
                    &target,
                    &stops,
                    &stop,
                    from_menu,
                    contains(&stop, active.as_ref()),
                );
                if !contains(&self.surface, self.document.active_element().as_ref()) {
                    focus(&stop);
                }
            }
            "Tab" => self.request(false, Entry::First),
            _ => {
                let Some(list) = level_of(&target).filter(|level| owns(&self.surface, level))
                else {
                    return;
                };
                let row = row_of(&self.surface, &target);
                if is_activation(key) {
                    activate_row(row.as_ref(), key);
                } else {
                    move_within(key, &list, row.as_ref(), plain_label);
                }
            }
        }
    }
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn in_scroller(node: &Element) -> bool {
    std::iter::successors(node.parent_element(), |parent| parent.parent_element()).any(|parent| {
        let scrolls = |axis| {
            computed(&parent, axis)
                .is_some_and(|value| value.contains("auto") || value.contains("scroll"))
        };
        (scrolls("overflow-y") && parent.scroll_height() > parent.client_height())
            || (scrolls("overflow-x") && parent.scroll_width() > parent.client_width())
    })
}
