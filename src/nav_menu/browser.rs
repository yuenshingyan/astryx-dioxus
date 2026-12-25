use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Reflect, WeakSet};
use web_sys::{
    Document, Element, Event, EventTarget, KeyboardEvent, MouseEvent, PointerEvent, Window,
};

use crate::dropdown_menu::menu_item_roles::{
    ACTION_ROW, disabled, focus, has_command_modifier, is_activation, level_of, plain_label,
    release_click, rows,
};
use crate::dropdown_menu::menu_platform::{
    children, closest, field, flag, hit_test, html, listen, matches, now, target,
};
use crate::hooks::use_list_focus::menu_destination;
use crate::utils::input_stream::InputSubscription;

const NAV_ROW: &str = ".astryx-nav-heading-menu-item[role=menuitem]";
const HIGHLIGHT: &str = "data-astryx-nav-menu-highlight";
const HELD: &str = "data-astryx-nav-menu-held";

struct Held {
    id: i32,
    row: Option<Element>,
}

struct State {
    root: Element,
    document: Document,
    view: Window,
    cancelled: WeakSet,
    held: RefCell<Option<Held>>,
    release: Cell<Option<(i32, f64)>>,
}

pub(super) struct Controller {
    state: Rc<State>,
    listeners: Vec<InputSubscription>,
}

impl Controller {
    pub(super) fn mount(root: Element) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let state = Rc::new(State {
            root,
            document,
            view,
            cancelled: WeakSet::new(),
            held: Default::default(),
            release: Cell::new(None),
        });
        let mut controller = Self {
            state,
            listeners: Vec::new(),
        };
        let state = controller.state.clone();
        controller.listen(state.root.as_ref(), "keydown", true, |state, event| {
            if event.default_prevented() {
                state.cancelled.add(event.unchecked_ref());
            }
        });
        controller.listen(state.document.as_ref(), "keydown", false, State::key);
        controller.listen(state.view.as_ref(), "pointerdown", true, |state, event| {
            state.release.set(None);
            if let Some(event) = event.dyn_ref::<PointerEvent>()
                && state
                    .held
                    .borrow()
                    .as_ref()
                    .is_some_and(|held| held.id != event.pointer_id())
            {
                state.clear();
            }
        });
        controller.listen(state.document.as_ref(), "pointerdown", false, State::down);
        controller.listen(state.view.as_ref(), "pointermove", true, |state, event| {
            if let Some(event) = event.dyn_ref::<PointerEvent>()
                && state.is_held(event)
            {
                state.paint(state.hit(event));
            }
        });
        controller.listen(state.view.as_ref(), "pointerup", true, State::up);
        controller.listen(state.view.as_ref(), "click", true, State::click);
        controller.listen(
            state.view.as_ref(),
            "pointercancel",
            true,
            |state, event| {
                if let Some(event) = event.dyn_ref::<PointerEvent>()
                    && state.is_held(event)
                {
                    state.clear();
                }
            },
        );
        controller.listen(state.view.as_ref(), "blur", false, |state, _| state.clear());
        Some(controller)
    }

    fn listen(
        &mut self,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
        callback: impl Fn(&State, Event) + 'static,
    ) {
        let state = Rc::downgrade(&self.state);
        self.listeners
            .extend(listen(target, name, is_capture, false, move |event| {
                if let Some(state) = state.upgrade().filter(|state| state.root.is_connected()) {
                    callback(&state, event);
                }
            }));
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        self.state.clear();
    }
}

impl State {
    fn key(&self, event: Event) {
        let (Some(key), Some(target)) = (event.dyn_ref::<KeyboardEvent>(), target(&event)) else {
            return;
        };
        if key.is_composing()
            || has_command_modifier(key)
            || level_of(&target).as_ref() != Some(&self.root)
        {
            return;
        }
        let was_prevented_by_row = matches(&target, NAV_ROW)
            && field(event.as_ref(), "astryxNavMenuPreventedBeforeBubble").as_bool() == Some(true);
        if self.cancelled.has(event.unchecked_ref())
            || (event.default_prevented() && !was_prevented_by_row)
        {
            return;
        }
        let mut items = rows(&self.root, false);
        if items.is_empty()
            && target == self.root
            && self.root.get_attribute("data-autofocus").as_deref() == Some("true")
            && let Some(supplied) = children(&self.root)
                .find(|child| matches(child, ".astryx-nav-heading-menu[role=menu]"))
        {
            items = rows(&supplied, false);
        }
        let index = items.iter().position(|row| **row == target);
        if index.is_none() && target != self.root {
            return;
        }
        if is_activation(key) {
            if let Some(row) = index.and_then(|index| items.get(index)) {
                if matches(&self.root, ".astryx-context-menu") && matches(row, ACTION_ROW) {
                    return;
                }
                event.prevent_default();
                if !disabled(row) {
                    row.click();
                }
            }
        } else if let Some(row) =
            menu_destination(&self.root, &items, index, &key.key(), plain_label)
        {
            event.prevent_default();
            let _ = row.focus();
        }
    }

    fn enabled_row(&self, target: &Element) -> Option<Element> {
        closest(target, NAV_ROW)
            .filter(|row| level_of(row).as_ref() == Some(&self.root) && !disabled(row))
    }

    fn hit(&self, event: &PointerEvent) -> Option<Element> {
        self.enabled_row(&hit_test(&self.document, event)?)
    }

    fn is_held(&self, event: &PointerEvent) -> bool {
        self.held
            .borrow()
            .as_ref()
            .is_some_and(|held| held.id == event.pointer_id())
    }

    fn paint(&self, row: Option<Element>) {
        {
            let mut held = self.held.borrow_mut();
            let Some(held) = held.as_mut() else {
                return;
            };
            if held.row == row {
                return;
            }
            if let Some(previous) = held.row.take() {
                flag(&previous, HIGHLIGHT, false);
            }
            held.row.clone_from(&row);
        }
        if let Some(row) = row {
            flag(&row, HIGHLIGHT, true);
            focus(&row);
        }
    }

    fn clear(&self) {
        if let Some(held) = self.held.borrow_mut().take() {
            if let Some(row) = held.row {
                flag(&row, HIGHLIGHT, false);
            }
            flag(&self.root, HELD, false);
        }
    }

    fn down(&self, event: Event) {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        if event.default_prevented() || !pointer.is_primary() || pointer.button() != 0 {
            return;
        }
        if let Some(row) = target(&event).and_then(|target| self.enabled_row(&target)) {
            self.clear();
            *self.held.borrow_mut() = Some(Held {
                id: pointer.pointer_id(),
                row: None,
            });
            flag(&self.root, HELD, true);
            self.paint(Some(row));
        }
    }

    fn up(&self, event: Event) {
        let Some(pointer) = event
            .dyn_ref::<PointerEvent>()
            .filter(|pointer| self.is_held(pointer))
        else {
            return;
        };
        let row = (pointer.button() == 0).then(|| self.hit(pointer)).flatten();
        self.clear();
        self.release
            .set(Some((pointer.pointer_id(), now(&self.view) + 500.0)));
        if let Some(row) = row {
            focus(&row);
            release_click(&row, pointer, false);
        } else if let Some(active) = self
            .document
            .active_element()
            .filter(|active| self.enabled_row(active).is_some())
            && let Some(active) = html(&active)
        {
            let _ = active.blur();
        }
    }

    fn click(&self, event: Event) {
        let (Some((id, until)), Some(mouse)) = (self.release.get(), event.dyn_ref::<MouseEvent>())
        else {
            return;
        };
        if !event.is_trusted() || mouse.detail() == 0 || now(&self.view) > until {
            return;
        }
        if Reflect::has(event.as_ref(), &JsValue::from_str("pointerId")).unwrap_or(false)
            && field(event.as_ref(), "pointerId").as_f64() != Some(f64::from(id))
        {
            return;
        }
        self.release.set(None);
        event.prevent_default();
        event.stop_immediate_propagation();
    }
}
