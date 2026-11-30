use std::rc::Rc;

use dioxus::prelude::*;

use crate::SelectorChoice;

mod dom;
mod navigation;

use self::navigation::{Highlight, Navigation, Typeahead, enabled_index};

/// Which cell of the highlighted row is active.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MultiComboboxCell {
    /// The selection cell, also used in listbox mode or when no row is active.
    #[default]
    Option,
    /// The caller's action in a grid row.
    Action,
}

/// Caller-owned state and callbacks for [`use_multi_combobox`].
#[derive(Clone)]
pub struct UseMultiComboboxOptions {
    /// Choices in rendered order, including disabled choices.
    pub selectable_items: Vec<SelectorChoice>,
    /// ID of the caller's rendered listbox or grid.
    pub listbox_id: String,
    /// Current popup visibility, owned by the caller.
    pub is_open: bool,
    /// Request opening. Return `false` to leave the highlight untouched.
    pub on_open: Callback<(), bool>,
    /// Request closing, after the hook resets the highlight.
    pub on_close: EventHandler<()>,
    /// Toggle the supplied choice value, without closing the popup.
    pub on_toggle: EventHandler<String>,
    /// Reserve typing and edit keys for a query field. Defaults to `false`.
    pub has_search: bool,
    /// Whether the caller has a selection to clear. Defaults to `false`.
    pub has_value: bool,
    /// Ignore control interactions. Defaults to `false`.
    pub is_disabled: bool,
    /// Allow navigation between option and action cells. Defaults to `false`.
    pub is_grid: bool,
    /// Clear the selection on Delete or Backspace when closed and nonsearchable.
    pub on_clear: Option<EventHandler<()>>,
    /// Whether a grid row at this index has an action.
    pub row_has_action: Option<Callback<usize, bool>>,
    /// Activate a row's action without toggling its selection.
    pub on_activate_action: Option<EventHandler<usize>>,
}

impl UseMultiComboboxOptions {
    /// Configure the required caller-owned inputs in default listbox mode.
    pub fn new(
        selectable_items: Vec<SelectorChoice>,
        listbox_id: String,
        is_open: bool,
        on_open: Callback<(), bool>,
        on_close: EventHandler<()>,
        on_toggle: EventHandler<String>,
    ) -> Self {
        Self {
            selectable_items,
            listbox_id,
            is_open,
            on_open,
            on_close,
            on_toggle,
            has_search: false,
            has_value: false,
            is_disabled: false,
            is_grid: false,
            on_clear: None,
            row_has_action: None,
            on_activate_action: None,
        }
    }

    fn has_action(&self, index: usize) -> bool {
        self.is_grid
            && index < self.selectable_items.len()
            && self
                .row_has_action
                .is_some_and(|has_action| has_action.call(index))
    }

    fn current_highlight(&self, highlight: Highlight) -> Highlight {
        match highlight {
            Highlight::Option(index) | Highlight::Action(index)
                if index >= self.selectable_items.len() =>
            {
                Highlight::None
            }
            Highlight::Action(index) if !self.has_action(index) => Highlight::Option(index),
            _ => highlight,
        }
    }
}

/// Headless bindings. Render the control and popup yourself and keep DOM focus on the control.
#[derive(Clone)]
pub struct UseMultiCombobox {
    /// Active row index, or `-1` when nothing is highlighted.
    pub highlighted_index: isize,
    /// Active cell. Only grids can highlight an action.
    pub highlighted_cell: MultiComboboxCell,
    /// Wire this to the control's `aria-activedescendant`.
    pub active_descendant_id: Option<String>,
    /// Wire to the control's press/click handler to request toggling the popup.
    pub on_trigger_click: EventHandler<()>,
    /// Wire to the focused control's keydown handler. Search callers may keep Home/End
    /// for caret movement by not forwarding them, and use PageUp/PageDown instead.
    pub on_key_down: EventHandler<KeyboardEvent>,
    listbox_id: String,
    navigation: Navigation,
    on_hover: EventHandler<(bool, usize, MultiComboboxCell)>,
}

impl UseMultiCombobox {
    /// Set the active row, resetting the cell to the option. A negative index clears it.
    pub fn set_highlighted_index(&self, index: isize) {
        self.navigation.set_index(usize::try_from(index).ok());
    }

    /// ID to render on the option or selection cell at `index`.
    pub fn get_item_id(&self, index: usize) -> String {
        item_id(&self.listbox_id, index)
    }

    /// ID to render on the grid action cell at `index`.
    pub fn get_action_cell_id(&self, index: usize) -> String {
        action_id(&self.listbox_id, index)
    }

    /// Highlight a hovered option or action without scrolling or moving DOM focus.
    pub fn on_item_mouse_enter(
        &self,
        item: &SelectorChoice,
        index: usize,
        cell: Option<MultiComboboxCell>,
    ) {
        self.on_hover
            .call((item.is_disabled, index, cell.unwrap_or_default()));
    }
}

/// Track and navigate a multi-select combobox without rendering or setting DOM attributes.
///
/// Use [`UseMultiCombobox::get_item_id`] and [`UseMultiCombobox::get_action_cell_id`]
/// for the rendered IDs. Search results and their [`use_announce`](crate::use_announce)
/// messages belong to the caller, as do popup visibility and selection.
pub fn use_multi_combobox(options: UseMultiComboboxOptions) -> UseMultiCombobox {
    let navigation = Navigation::new();
    let typeahead = use_signal(Typeahead::default);
    let highlight = options.current_highlight(navigation.highlight());
    let index = highlight.index();
    let is_action = matches!(highlight, Highlight::Action(_));
    let active_descendant_id = index.filter(|_| options.is_open).map(|index| {
        if is_action {
            action_id(&options.listbox_id, index)
        } else {
            item_id(&options.listbox_id, index)
        }
    });
    let scroll_id = index
        .filter(|_| options.is_open && navigation.should_scroll())
        .map(|index| item_id(&options.listbox_id, index));
    use_effect(use_reactive!(|scroll_id| {
        if let Some(id) = scroll_id.as_deref() {
            dom::scroll_to_option(id);
        }
    }));

    let listbox_id = options.listbox_id.clone();
    let options = Rc::new(options);
    let trigger_options = Rc::clone(&options);
    let on_trigger_click = use_callback(move |_| {
        if trigger_options.is_disabled {
            return;
        }
        if trigger_options.is_open {
            close(&trigger_options, navigation, typeahead);
        } else {
            let index = enabled_index(&trigger_options.selectable_items, None, false);
            open(
                &trigger_options,
                navigation,
                index,
                !trigger_options.has_search,
            );
        }
    });
    let keyboard_options = Rc::clone(&options);
    let on_key_down = use_callback(move |event| {
        handle_key(&keyboard_options, navigation, typeahead, event);
    });
    let on_hover = use_callback(move |hover: (bool, usize, MultiComboboxCell)| {
        let (is_disabled, index, cell) = hover;
        if options.is_disabled || !options.is_open {
            return;
        }
        let Some(item) = options.selectable_items.get(index) else {
            return;
        };
        match cell {
            MultiComboboxCell::Option if !is_disabled && !item.is_disabled => {
                navigation.hover(Highlight::Option(index));
            }
            // The action is independent of the option's disabled state.
            MultiComboboxCell::Action if options.has_action(index) => {
                navigation.hover(Highlight::Action(index));
            }
            _ => {}
        }
    });

    UseMultiCombobox {
        highlighted_index: index.map_or(-1, |index| index as isize),
        highlighted_cell: if is_action {
            MultiComboboxCell::Action
        } else {
            MultiComboboxCell::Option
        },
        active_descendant_id,
        on_trigger_click,
        on_key_down,
        listbox_id,
        navigation,
        on_hover,
    }
}

fn item_id(listbox_id: &str, index: usize) -> String {
    format!("{listbox_id}-item-{index}")
}

fn action_id(listbox_id: &str, index: usize) -> String {
    format!("{listbox_id}-item-{index}-action")
}

fn open(
    options: &UseMultiComboboxOptions,
    navigation: Navigation,
    index: Option<usize>,
    should_highlight: bool,
) {
    if options.on_open.call(()) && should_highlight {
        navigation.set_index(index);
    }
}

fn close(
    options: &UseMultiComboboxOptions,
    navigation: Navigation,
    mut typeahead: Signal<Typeahead>,
) {
    typeahead.set(Typeahead::default());
    navigation.set_index(None);
    options.on_close.call(());
}

fn handle_key(
    options: &UseMultiComboboxOptions,
    navigation: Navigation,
    mut typeahead: Signal<Typeahead>,
    event: KeyboardEvent,
) {
    if options.is_disabled || event.is_composing() || !event.default_action_enabled() {
        return;
    }
    let highlight = options.current_highlight(navigation.peek());
    let index = highlight.index();
    let items = &options.selectable_items;
    match event.key() {
        key @ (Key::ArrowUp | Key::ArrowDown) => {
            event.prevent_default();
            let from_end = key == Key::ArrowUp;
            if options.is_open {
                let next = enabled_index(items, index, from_end && index.is_some())
                    .or_else(|| enabled_index(items, None, !from_end));
                navigation.set_index(next);
            } else {
                open(
                    options,
                    navigation,
                    enabled_index(items, None, from_end),
                    true,
                );
            }
        }
        key @ (Key::Home | Key::End | Key::PageUp | Key::PageDown) => {
            event.prevent_default();
            if options.is_open
                && let Some(index) =
                    enabled_index(items, None, matches!(key, Key::End | Key::PageDown))
            {
                navigation.set_index(Some(index));
            }
        }
        key @ (Key::ArrowLeft | Key::ArrowRight) if options.is_open && options.is_grid => {
            let is_inline_end = (key == Key::ArrowRight) != dom::is_rtl(&event);
            match highlight {
                Highlight::Option(index) if is_inline_end && options.has_action(index) => {
                    event.prevent_default();
                    navigation.select(Highlight::Action(index));
                }
                Highlight::Action(index) if !is_inline_end => {
                    event.prevent_default();
                    navigation.set_index(Some(index));
                }
                _ => {}
            }
        }
        Key::Enter => activate(options, navigation, highlight, &event),
        Key::Character(key) if key == " " && !options.has_search => {
            activate(options, navigation, highlight, &event);
        }
        Key::Escape | Key::Tab if options.is_open => {
            if event.key() == Key::Escape {
                event.prevent_default();
            }
            close(options, navigation, typeahead);
        }
        Key::Delete | Key::Backspace
            if !options.has_search && !options.is_open && options.has_value =>
        {
            if let Some(on_clear) = options.on_clear {
                event.prevent_default();
                on_clear.call(());
            }
        }
        Key::Character(key)
            if !options.has_search
                && key != " "
                && key.chars().count() == 1
                && !items.is_empty()
                && !event
                    .modifiers()
                    .intersects(Modifiers::CONTROL | Modifiers::META) =>
        {
            event.prevent_default();
            let current = if options.is_open { index } else { None };
            let next = typeahead.write().find(items, current, &key, dom::now_ms());
            if let Some(index) = next {
                if options.is_open {
                    navigation.set_index(Some(index));
                } else {
                    open(options, navigation, Some(index), true);
                }
            }
        }
        _ => {}
    }
}

fn activate(
    options: &UseMultiComboboxOptions,
    navigation: Navigation,
    highlight: Highlight,
    event: &KeyboardEvent,
) {
    event.prevent_default();
    if !options.is_open {
        let index = enabled_index(&options.selectable_items, None, false);
        open(options, navigation, index, !options.has_search);
    } else if let Highlight::Action(index) = highlight {
        if let Some(on_activate) = options.on_activate_action {
            on_activate.call(index);
        }
    } else if let Some(item) = highlight
        .index()
        .and_then(|index| options.selectable_items.get(index))
        && !item.is_disabled
    {
        options.on_toggle.call(item.value.clone());
    }
}
