use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::EventHandler;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::{
    Document, Element, Event, EventTarget, KeyboardEvent, MediaQueryList, MouseEvent, PointerEvent,
    Window,
};

use crate::dropdown_menu::dropdown_submenus::{SubMenus, VISIBILITY};
use crate::dropdown_menu::menu_item_roles::{
    ACTION_ROW, BRANCH, activate_action, disabled, focus, focus_on_hover, is_activation, level_of,
    owns, row_of, rows,
};
use crate::dropdown_menu::menu_platform::{
    InertPeers, Observation, Timer, attr, computed, contains, field, flag, hide, html, is_open,
    listen, matches, mouse_point, now, point_within, query, rect, show, style, supports,
    supports_popover, target,
};
use crate::utils::input_stream::InputSubscription;

const HOLD_MS: i32 = 500;

#[wasm_bindgen]
extern "C" {
    type TouchEvent;
    #[wasm_bindgen(method, structural, getter)]
    fn touches(this: &TouchEvent) -> TouchList;
    #[wasm_bindgen(method, structural, getter, js_name = changedTouches)]
    fn changed_touches(this: &TouchEvent) -> TouchList;

    type TouchList;
    #[wasm_bindgen(method, structural, getter)]
    fn length(this: &TouchList) -> u32;
    #[wasm_bindgen(method, structural)]
    fn item(this: &TouchList, index: u32) -> Option<Touch>;

    type Touch;
    #[wasm_bindgen(method, structural, getter)]
    fn identifier(this: &Touch) -> i32;
    #[wasm_bindgen(method, structural, getter, js_name = clientX)]
    fn client_x(this: &Touch) -> f64;
    #[wasm_bindgen(method, structural, getter, js_name = clientY)]
    fn client_y(this: &Touch) -> f64;
}

struct Press {
    id: i32,
    x: f64,
    y: f64,
    start: f64,
    is_opened: bool,
    _timer: Option<Timer>,
}

struct State {
    menu: Element,
    rows: Element,
    title: Element,
    handle: Element,
    document: Document,
    view: Window,
    coarse: Option<MediaQueryList>,
    submenus: SubMenus,
    notify: EventHandler<bool>,
    press: RefCell<Option<Press>>,
    suppress_until: Cell<Option<f64>>,
    return_focus: RefCell<Option<Element>>,
    cursor: Cell<Option<(f64, f64)>>,
    trigger: RefCell<Option<Element>>,
    inert: RefCell<InertPeers>,
}

pub(super) struct Controller {
    state: Rc<State>,
    listeners: Vec<InputSubscription>,
    observers: Vec<Observation>,
}

impl Controller {
    pub(super) fn mount(menu: Element, notify: EventHandler<bool>) -> Option<Self> {
        if !supports_popover(&menu) {
            return None;
        }
        let document = menu.owner_document()?;
        let view = document.default_view()?;
        let id = menu.id();
        let rows = document.get_element_by_id(&format!("{id}-rows"))?;
        let title = document.get_element_by_id(&format!("{id}-title"))?;
        let handle = query(&menu, ".astryx-context-menu__handle")?;
        let root = rows.clone();
        let trigger = rows.clone();
        let submenus = SubMenus::mount(
            menu.clone(),
            move || Some(root.clone()),
            move || Some(trigger.clone()),
        )?;
        let coarse = view.match_media("(pointer: coarse)").ok().flatten();
        let state = Rc::new(State {
            menu,
            rows,
            title,
            handle,
            document: document.clone(),
            view,
            coarse,
            submenus,
            notify,
            press: Default::default(),
            suppress_until: Cell::new(None),
            return_focus: Default::default(),
            cursor: Cell::new(None),
            trigger: RefCell::new(document.get_element_by_id(&format!("{id}-trigger"))),
            inert: Default::default(),
        });
        let mut controller = Self {
            state: state.clone(),
            listeners: Vec::new(),
            observers: Vec::new(),
        };
        let doc = state.document.as_ref();
        let menu = state.menu.as_ref();
        if let Some(coarse) = &state.coarse {
            controller.listen(coarse.as_ref(), "change", false, false, |state, _| {
                state.sync()
            });
        }
        controller.listen(state.view.as_ref(), "resize", false, false, |state, _| {
            state.sync()
        });
        controller.listen(doc, "scroll", true, true, |state, _| {
            if is_open(&state.menu) {
                state.place();
            }
        });
        controller.listen(doc, "contextmenu", false, false, |state, event| {
            state.context(event)
        });
        controller.listen(doc, "touchstart", false, true, State::touch_start);
        controller.listen(doc, "touchmove", false, true, |state, event| {
            state.touch_move(event)
        });
        for name in ["touchend", "touchcancel"] {
            controller.listen(doc, name, false, false, |state, event| {
                state.touch_end(event)
            });
        }
        controller.listen(doc, "pointerdown", true, false, |state, event| {
            state.pointer_down(event)
        });
        controller.listen(doc, "click", true, false, |state, event| {
            state.capture_click(event)
        });
        controller.listen(menu, "contextmenu", false, false, |_, event| {
            event.prevent_default()
        });
        controller.listen(menu, "keydown", false, false, |state, event| {
            state.row_activation(event)
        });
        controller.listen(menu, "beforetoggle", false, false, |state, event| {
            state.before_toggle(event)
        });
        controller.listen(menu, VISIBILITY, true, false, |state, _| {
            state.update_title()
        });
        controller.listen(doc, "keydown", false, false, |state, event| {
            state.key(event)
        });
        for name in ["click", "auxclick"] {
            controller.listen(doc, name, false, false, |state, event| state.select(event));
        }
        controller.listen(menu, "pointermove", true, false, |state, event| {
            if !state.is_sheet()
                && is_open(&state.menu)
                && let (Some(pointer), Some(row)) = (
                    event.dyn_ref::<PointerEvent>(),
                    target(&event)
                        .and_then(|node| row_of(&state.menu, &node))
                        .filter(|row| matches(row, ACTION_ROW)),
                )
            {
                focus_on_hover(&row, pointer);
            }
        });
        let weak = Rc::downgrade(&state);
        if let Some(observer) = Observation::new(&state.view, move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        }) {
            observer.watch(
                &state.menu,
                false,
                false,
                &[
                    "data-menu-disabled",
                    "data-menu-presentation",
                    "data-menu-width",
                ],
            );
            observer.watch(&state.rows, false, false, &["aria-label"]);
            controller.observers.push(observer);
        }
        let weak = Rc::downgrade(&state);
        if let Some(observer) = Observation::new(&state.view, move || {
            if let Some(state) = weak.upgrade() {
                let current = state.trigger();
                if *state.trigger.borrow() != current {
                    state.clear_press();
                    state.suppress_until.set(None);
                    if !current.as_ref().is_some_and(|trigger| {
                        contains(trigger, state.return_focus.borrow().as_ref())
                    }) {
                        state.return_focus.borrow_mut().take();
                    }
                    *state.trigger.borrow_mut() = current;
                    if is_open(&state.menu) {
                        state.place();
                    }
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
        is_passive: bool,
        callback: impl Fn(&Rc<State>, Event) + 'static,
    ) {
        let weak = Rc::downgrade(&self.state);
        self.listeners
            .extend(listen(target, name, is_capture, is_passive, move |event| {
                if let Some(state) = weak.upgrade().filter(|state| state.menu.is_connected()) {
                    callback(&state, event);
                }
            }));
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        self.observers.clear();
        self.state.clear_press();
        self.state.submenus.close_levels();
        drop(self.state.inert.take());
        hide(&self.state.menu);
    }
}

impl State {
    fn trigger(&self) -> Option<Element> {
        self.document
            .get_element_by_id(&format!("{}-trigger", self.menu.id()))
    }
    fn is_disabled(&self) -> bool {
        self.menu.get_attribute("data-menu-disabled").as_deref() == Some("true")
    }
    fn is_sheet(&self) -> bool {
        self.menu.has_attribute("data-menu-sheet")
    }

    fn focus_entry(&self) {
        let first = rows(&self.rows, false).into_iter().next();
        focus(first.as_ref().map_or(&self.rows, |row| row.as_ref()));
    }

    fn resolves_to_sheet(&self) -> bool {
        match self.menu.get_attribute("data-menu-presentation").as_deref() {
            Some("sheet") => true,
            Some("adaptive") if self.coarse.as_ref().is_some_and(MediaQueryList::matches) => {
                let value = computed(&self.menu, "--astryx-breakpoint-md").unwrap_or_default();
                let value = value.trim();
                let width = if is_positive_pixel_length(value) {
                    value
                } else {
                    "768px"
                };
                self.view
                    .match_media(&format!("(width < {width}), (height < 500px)"))
                    .ok()
                    .flatten()
                    .is_some_and(|media| media.matches())
            }
            _ => false,
        }
    }

    fn place(&self) {
        let (Some((x, y)), Some(control), Some(viewport)) = (
            self.cursor.get(),
            self.trigger(),
            self.document.document_element(),
        ) else {
            return;
        };
        if self.is_sheet() {
            return;
        }
        let bounds = rect(&control);
        let menu = rect(&self.menu);
        let (x, y) = (bounds.left() + x, bounds.top() + y);
        let (width, height) = (
            f64::from(viewport.client_width()),
            f64::from(viewport.client_height()),
        );
        let left = if x + menu.width() > width {
            x - menu.width()
        } else {
            x
        };
        let top = if y + menu.height() > height {
            y - menu.height()
        } else {
            y
        };
        style(
            &self.menu,
            "left",
            Some(&format!("{}px", left.min(width - menu.width()).max(0.0))),
        );
        style(
            &self.menu,
            "top",
            Some(&format!("{}px", top.min(height - menu.height()).max(0.0))),
        );
    }

    fn update_title(&self) {
        if !self.is_sheet() {
            return;
        }
        let branch = self.submenus.active_list().and_then(|list| {
            self.document
                .get_element_by_id(&list.get_attribute("aria-labelledby")?)
        });
        let label = branch
            .and_then(|branch| {
                query(&branch, ".astryx-item__label")
                    .unwrap_or(branch)
                    .text_content()
            })
            .or_else(|| self.rows.get_attribute("aria-label"));
        if self.title.text_content() != label {
            self.title.set_text_content(label.as_deref());
        }
    }

    fn sync(&self) {
        if self.is_disabled() {
            self.clear_press();
            hide(&self.menu);
        }
        let sheet = self.resolves_to_sheet();
        let changed = sheet != self.is_sheet();
        if changed {
            self.submenus.close_levels();
            drop(self.inert.take());
            style(&self.menu, "left", None);
            style(&self.menu, "top", None);
            flag(&self.menu, "data-menu-sheet", sheet);
            attr(&self.menu, "role", sheet.then_some("dialog"));
            attr(&self.menu, "aria-modal", sheet.then_some("true"));
            attr(
                &self.menu,
                "aria-labelledby",
                sheet.then(|| self.title.id()).as_deref(),
            );
            for element in [&self.title, &self.handle] {
                if let Some(element) = html(element) {
                    element.set_hidden(!sheet);
                }
            }
        }
        self.update_title();
        let width = (!sheet)
            .then(|| self.menu.get_attribute("data-menu-width"))
            .flatten();
        let bounded = width.as_deref().filter(|width| {
            !width.is_empty()
                && supports(
                    &self.view,
                    "min-inline-size",
                    &format!("min({width}, 100dvi)"),
                )
        });
        style(&self.menu, "--_context-menu-width", bounded);
        style(
            &self.menu,
            "min-inline-size",
            width.as_deref().filter(|width| {
                bounded.is_none()
                    && !width.is_empty()
                    && supports(&self.view, "min-inline-size", width)
            }),
        );
        if is_open(&self.menu) {
            self.place();
            if changed {
                self.focus_entry();
                if sheet {
                    self.inert.borrow_mut().engage(&self.menu, &self.document);
                }
            }
        }
    }

    fn open(&self, x: f64, y: f64, origin: Option<Element>) -> bool {
        let Some(control) = self.trigger().filter(|_| !self.is_disabled()) else {
            return false;
        };
        let bounds = rect(&control);
        self.cursor.set(Some((x - bounds.left(), y - bounds.top())));
        self.sync();
        if is_open(&self.menu) {
            self.submenus.close_levels();
            self.focus_entry();
            return true;
        }
        *self.return_focus.borrow_mut() = origin
            .filter(|node| html(node).is_some())
            .or(Some(control.clone()));
        self.submenus.menu_opened();
        if !show(&self.menu, &control) {
            self.return_focus.borrow_mut().take();
            return false;
        }
        self.place();
        self.focus_entry();
        if self.is_sheet() {
            self.inert.borrow_mut().engage(&self.menu, &self.document);
        }
        self.notify.call(true);
        true
    }

    fn context(&self, event: Event) {
        let (Some(mouse), Some(control)) = (
            event.dyn_ref::<MouseEvent>(),
            self.trigger()
                .filter(|control| contains(control, target(&event).as_ref())),
        ) else {
            return;
        };
        if event.default_prevented() || self.is_disabled() {
            return;
        }
        event.prevent_default();
        let pointer_type = field(event.as_ref(), "pointerType")
            .as_string()
            .unwrap_or_default();
        if pointer_type == "touch"
            || self.press.borrow().is_some()
            || self
                .suppress_until
                .get()
                .is_some_and(|until| now(&self.view) < until)
        {
            return;
        }
        let origin = self
            .document
            .active_element()
            .filter(|active| contains(&control, Some(active)))
            .unwrap_or(control);
        let bounds = rect(&origin);
        let point = mouse_point(mouse);
        let keyboard = point == (0.0, 0.0) && mouse.detail() == 0 && pointer_type.is_empty();
        let (x, y) = if keyboard {
            (bounds.left(), bounds.bottom())
        } else {
            point
        };
        self.open(x, y, Some(origin));
    }

    fn clear_press(&self) {
        self.press.borrow_mut().take();
    }

    fn fire_hold(&self) {
        if !self.menu.is_connected() {
            return;
        }
        let pending = self
            .press
            .borrow()
            .as_ref()
            .filter(|press| !press.is_opened)
            .map(|press| (press.id, press.x, press.y));
        if let Some((id, x, y)) = pending {
            let opened = self.open(x, y, self.trigger());
            if let Some(press) = self
                .press
                .borrow_mut()
                .as_mut()
                .filter(|press| press.id == id)
            {
                press.is_opened = opened;
            }
        }
    }

    fn touch_start(self: &Rc<Self>, event: Event) {
        self.clear_press();
        let touches = event.unchecked_ref::<TouchEvent>().touches();
        if self.is_disabled()
            || event.default_prevented()
            || touches.length() != 1
            || !self
                .trigger()
                .is_some_and(|control| contains(&control, target(&event).as_ref()))
        {
            return;
        }
        let Some(touch) = touches.item(0) else {
            return;
        };
        let weak = Rc::downgrade(self);
        let timer = Timer::new(&self.view, HOLD_MS, move || {
            if let Some(state) = weak.upgrade() {
                state.fire_hold();
            }
        });
        *self.press.borrow_mut() = Some(Press {
            id: touch.identifier(),
            x: touch.client_x(),
            y: touch.client_y(),
            start: event.time_stamp(),
            is_opened: false,
            _timer: timer,
        });
    }

    fn touch_move(&self, event: Event) {
        let cancels = self
            .press
            .borrow()
            .as_ref()
            .filter(|press| !press.is_opened)
            .is_some_and(|press| {
                let touches = event.unchecked_ref::<TouchEvent>().touches();
                (0..touches.length())
                    .filter_map(|index| touches.item(index))
                    .find(|touch| touch.identifier() == press.id)
                    .is_none_or(|touch| {
                        (touch.client_x() - press.x).abs() > 10.0
                            || (touch.client_y() - press.y).abs() > 10.0
                    })
            });
        if cancels {
            self.clear_press();
        }
    }

    fn touch_end(&self, event: Event) {
        let pending = self
            .press
            .borrow()
            .as_ref()
            .map(|press| (press.id, press.start));
        let Some((id, start)) = pending else {
            return;
        };
        let touches = event.unchecked_ref::<TouchEvent>().changed_touches();
        if !(0..touches.length())
            .filter_map(|index| touches.item(index))
            .any(|touch| touch.identifier() == id)
        {
            return;
        }
        if event.type_() == "touchend" && event.time_stamp() - start >= f64::from(HOLD_MS) {
            self.fire_hold();
        }
        if self
            .press
            .borrow()
            .as_ref()
            .is_some_and(|press| press.is_opened)
        {
            self.suppress_until
                .set(Some(now(&self.view) + f64::from(HOLD_MS)));
            if event.cancelable() {
                event.prevent_default();
            }
        }
        self.clear_press();
    }

    fn before_toggle(&self, event: Event) {
        if field(event.as_ref(), "newState").as_string().as_deref() != Some("closed") {
            return;
        }
        let active = self.document.active_element();
        let restores = contains(&self.menu, active.as_ref())
            || self.document.body().as_ref().map(|body| body.as_ref()) == active.as_ref();
        self.submenus.close_levels();
        drop(self.inert.take());
        let origin = self.return_focus.borrow_mut().take();
        if restores
            && let Some(origin) = origin
                .filter(|node| node.is_connected())
                .or_else(|| self.trigger())
        {
            focus(&origin);
        }
        self.notify.call(false);
    }

    fn key(&self, event: Event) {
        let (Some(key), Some(target)) = (event.dyn_ref::<KeyboardEvent>(), target(&event)) else {
            return;
        };
        if event.default_prevented() || key.is_composing() {
            return;
        }
        let name = key.key();
        if !self.is_disabled()
            && self
                .trigger()
                .is_some_and(|control| contains(&control, Some(&target)))
            && (name == "ContextMenu" || (key.shift_key() && name == "F10"))
        {
            event.prevent_default();
            if !key.repeat() {
                let bounds = rect(&target);
                self.open(bounds.left(), bounds.bottom(), Some(target));
            }
        } else if is_open(&self.menu) && owns(&self.menu, &target) && !self.submenus.handle_key(key)
        {
            match name.as_str() {
                "Escape" => {
                    event.prevent_default();
                    hide(&self.menu);
                }
                "Tab" if self.is_sheet() => event.prevent_default(),
                "Tab" => hide(&self.menu),
                _ => {}
            }
        }
    }

    fn row_activation(&self, event: Event) {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return;
        };
        if !is_open(&self.menu)
            || !is_activation(key)
            || key.default_prevented()
            || key.is_composing()
        {
            return;
        }
        let Some(row) = target(&event)
            .and_then(|node| row_of(&self.menu, &node))
            .filter(|row| level_of(row).as_ref() == Some(&self.rows))
        else {
            return;
        };
        if key.repeat() {
            event.prevent_default();
        } else if matches(&row, ACTION_ROW) {
            activate_action(&row, key);
        }
    }

    fn select(&self, event: Event) {
        let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        if !is_open(&self.menu) {
            return;
        }
        let Some(row) = target(&event).and_then(|node| row_of(&self.menu, &node)) else {
            return;
        };
        if matches(&row, BRANCH) || self.submenus.handle_back(&row) {
            return;
        }
        let is_action = matches(&row, ACTION_ROW);
        if event.type_() == "auxclick" {
            if !is_action || mouse.button() != 1 || !matches(&row, "a[href]") {
                return;
            }
        } else if mouse.button() != 0 || (!is_action && event.default_prevented()) {
            return;
        }
        if !disabled(&row) && !row.has_attribute("data-astryx-menu-keep-open") {
            hide(&self.menu);
        }
    }

    fn pointer_down(&self, event: Event) {
        self.suppress_until.set(None);
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        if !is_open(&self.menu)
            || self
                .press
                .borrow()
                .as_ref()
                .is_some_and(|press| press.is_opened)
        {
            return;
        }
        let node = target(&event);
        if !self.is_sheet()
            && pointer.button() == 2
            && self
                .trigger()
                .is_some_and(|control| contains(&control, node.as_ref()))
        {
            return;
        }
        let (x, y) = mouse_point(pointer);
        let backdrop =
            self.is_sheet() && node.as_ref() == Some(&self.menu) && !point_within(&self.menu, x, y);
        if backdrop || !contains(&self.menu, node.as_ref()) {
            hide(&self.menu);
        }
    }

    fn capture_click(&self, event: Event) {
        if event
            .dyn_ref::<MouseEvent>()
            .is_some_and(|mouse| mouse.detail() != 0)
            && (self
                .press
                .borrow()
                .as_ref()
                .is_some_and(|press| press.is_opened)
                || self
                    .suppress_until
                    .get()
                    .is_some_and(|until| now(&self.view) < until))
        {
            event.prevent_default();
            event.stop_immediate_propagation();
        }
    }
}

fn is_positive_pixel_length(value: &str) -> bool {
    let Some(number) = value.strip_suffix("px") else {
        return false;
    };
    let digits = |value: &str| value.bytes().all(|byte| byte.is_ascii_digit());
    let valid = if let Some((whole, fraction)) = number.split_once('.') {
        digits(whole) && !fraction.is_empty() && digits(fraction)
    } else {
        !number.is_empty() && digits(number)
    };
    valid && number.parse::<f64>().is_ok_and(|number| number > 0.0)
}
