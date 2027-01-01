//! Native keyboard boundary for Astryx NavMenu/NavHeadingMenu.tsx.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::EventHandler;
use wasm_bindgen::JsCast;
use web_sys::js_sys::WeakSet;
use web_sys::{Document, Element, Event, HtmlElement, KeyboardEvent};

use crate::UseTypeahead;
use crate::dropdown_menu::menu_item_roles::{
    disabled, has_command_modifier, is_activation, level_of, rows,
};
use crate::dropdown_menu::menu_platform::{children, field, listen, matches};
use crate::dropdown_menu::use_menu_overflow::MenuOverflow;
use crate::hooks::use_list_focus::menu_destination;
use crate::utils::input_stream::InputSubscription;

struct State {
    root: Element,
    document: Document,
    cancelled: WeakSet,
    typeahead: UseTypeahead,
    close_menu: RefCell<Option<EventHandler<()>>>,
}

pub(super) struct Controller {
    state: Rc<State>,
    _listeners: Vec<InputSubscription>,
    _overflow: MenuOverflow,
}

impl Controller {
    pub(super) fn mount(
        root: Element,
        typeahead: UseTypeahead,
        close_menu: Option<EventHandler<()>>,
    ) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let state = Rc::new(State {
            root,
            document,
            cancelled: WeakSet::new(),
            typeahead,
            close_menu: RefCell::new(close_menu),
        });
        let mut listeners = Vec::new();
        let weak = Rc::downgrade(&state);
        listeners.extend(listen(
            state.root.as_ref(),
            "keydown",
            true,
            false,
            move |event| {
                if let Some(state) = weak.upgrade()
                    && event.default_prevented()
                {
                    state.cancelled.add(event.unchecked_ref());
                }
            },
        ));
        let weak = Rc::downgrade(&state);
        listeners.extend(listen(
            state.document.as_ref(),
            "keydown",
            false,
            false,
            move |event| {
                if let Some(state) = weak.upgrade().filter(|state| state.root.is_connected()) {
                    state.key(event);
                }
            },
        ));
        let weak = Rc::downgrade(&state);
        listeners.extend(listen(
            state.document.as_ref(),
            "mousedown",
            false,
            false,
            move |event| {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                let row = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .and_then(|target| {
                        target
                            .closest(".astryx-nav-heading-menu-item[role=menuitem]")
                            .ok()
                            .flatten()
                    });
                if let Some(row) = row
                    && level_of(&row).as_ref() == Some(&state.root)
                    && disabled(&row)
                {
                    event.prevent_default();
                }
            },
        ));
        let weak = Rc::downgrade(&state);
        let overflow = MenuOverflow::observe(
            &state.root,
            &view,
            Rc::new(move || {
                if let Some(state) = weak.upgrade().filter(|state| state.root.is_connected()) {
                    let has_overflow = i64::from(state.root.scroll_height())
                        > i64::from(state.root.client_height()) + 1;
                    if has_overflow {
                        let _ = state
                            .root
                            .set_attribute("data-astryx-nav-menu-overflow", "");
                    } else {
                        let _ = state.root.remove_attribute("data-astryx-nav-menu-overflow");
                    }
                }
            }),
        );
        Some(Self {
            state,
            _listeners: listeners,
            _overflow: overflow,
        })
    }

    pub(super) fn configure(&self, close_menu: Option<EventHandler<()>>) {
        *self.state.close_menu.borrow_mut() = close_menu;
    }

    pub(super) fn labels(&self) -> Vec<Option<String>> {
        self.state
            .items()
            .iter()
            .map(|row| row.text_content())
            .collect()
    }

    pub(super) fn item(&self, index: usize) -> Option<HtmlElement> {
        self.state.items().get(index).cloned()
    }

    pub(super) fn current_index(&self) -> i32 {
        let active = self.state.document.active_element();
        self.state
            .items()
            .iter()
            .position(|row| {
                active
                    .as_ref()
                    .is_some_and(|active| row.contains(Some(active)))
            })
            .and_then(|index| i32::try_from(index).ok())
            .unwrap_or(-1)
    }
}

impl State {
    fn items(&self) -> Vec<HtmlElement> {
        let mut items = rows(&self.root, false);
        if items.is_empty()
            && self.root.get_attribute("data-autofocus").as_deref() == Some("true")
            && let Some(supplied) = children(&self.root)
                .find(|child| matches(child, ".astryx-nav-heading-menu[role=menu]"))
        {
            items = rows(&supplied, false);
        }
        items
            .into_iter()
            .filter(|row| row.get_attribute("role").as_deref() == Some("menuitem"))
            .collect()
    }

    fn key(&self, event: Event) {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return;
        };
        let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
        else {
            return;
        };
        if key.is_composing() || level_of(&target).as_ref() != Some(&self.root) {
            return;
        }
        let was_prevented_by_descendant = event.default_prevented()
            && field(event.as_ref(), "astryxNavMenuPreventedBeforeBubble").as_bool() == Some(true);
        if self.cancelled.has(event.unchecked_ref())
            || (event.default_prevented() && !was_prevented_by_descendant)
        {
            return;
        }
        let items = self.items();
        let active = self.document.active_element();
        let index = items.iter().position(|row| {
            active
                .as_ref()
                .is_some_and(|active| row.contains(Some(active)))
        });
        if index.is_none() && target != self.root {
            return;
        }
        if is_activation(key) {
            if let Some(row) = active
                .and_then(|active| active.dyn_into::<HtmlElement>().ok())
                .filter(|row| row.get_attribute("role").as_deref() == Some("menuitem"))
            {
                event.prevent_default();
                if !disabled(&row) {
                    row.click();
                }
            }
            return;
        }
        if self.typeahead.on_native_key_down(key) {
            event.prevent_default();
            return;
        }
        if has_command_modifier(key) {
            return;
        }
        if key.key() == "Escape" {
            let close_menu = *self.close_menu.borrow();
            if let Some(close_menu) = close_menu {
                event.prevent_default();
                close_menu.call(());
            }
            return;
        }
        if let Some(row) = menu_destination(&self.root, &items, index, &key.key(), |row| {
            row.text_content().unwrap_or_default()
        }) {
            event.prevent_default();
            let _ = row.focus();
        }
    }
}
