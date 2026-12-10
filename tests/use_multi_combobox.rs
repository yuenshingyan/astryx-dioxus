use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    MultiComboboxCell, SelectorChoice, UseMultiCombobox, UseMultiComboboxOptions,
    use_multi_combobox,
};

struct TestKey(Key);

impl ModifiersInteraction for TestKey {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl HasKeyboardData for TestKey {
    fn key(&self) -> Key {
        self.0.clone()
    }

    fn code(&self) -> Code {
        Code::Unidentified
    }

    fn location(&self) -> Location {
        Location::Standard
    }

    fn is_auto_repeating(&self) -> bool {
        false
    }

    fn is_composing(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn choices() -> Vec<SelectorChoice> {
    ["Archived", "Apple", "Apricot", "Banana"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| SelectorChoice {
            value: label.to_lowercase(),
            label: label.into(),
            is_disabled: index == 0,
        })
        .collect()
}

#[derive(Default)]
struct Probe {
    binding: RefCell<Option<UseMultiCombobox>>,
    should_refuse: Cell<bool>,
    should_keep_closed: Cell<bool>,
    should_probe_close: bool,
    visibility: RefCell<Option<Signal<bool>>>,
    items: RefCell<Option<Vec<SelectorChoice>>>,
    has_search: bool,
    has_value: bool,
    should_omit_clear: bool,
    is_disabled: bool,
    is_grid: bool,
    opens: Cell<usize>,
    closes: Cell<usize>,
    clears: Cell<usize>,
    toggles: RefCell<Vec<String>>,
    actions: RefCell<Vec<usize>>,
}

impl Probe {
    fn binding(&self) -> UseMultiCombobox {
        self.binding.borrow().clone().expect("hook mounted")
    }

    fn key(&self, key: Key) -> bool {
        let event = Event::new(Rc::new(KeyboardData::new(TestKey(key))), true);
        self.binding().on_key_down.call(event.clone());
        event.default_action_enabled()
    }

    fn mount(self) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(self);
        let mut dom = VirtualDom::new_with_props(fixture, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }
}

fn fixture(probe: Rc<Probe>) -> Element {
    let mut is_open = use_signal(|| false);
    probe.visibility.replace(Some(is_open));
    let probe_open = Rc::clone(&probe);
    let on_open = use_callback(move |_| {
        probe_open.opens.set(probe_open.opens.get() + 1);
        if probe_open.should_refuse.get() {
            return false;
        }
        if !probe_open.should_keep_closed.get() {
            is_open.set(true);
        }
        true
    });
    let probe_close = Rc::clone(&probe);
    let on_close = use_callback(move |_| {
        // Reentrant activation observes the live highlight before the next render.
        // If close reset happened after this callback, it would toggle the old row.
        if probe_close.should_probe_close {
            probe_close.key(Key::Enter);
        }
        is_open.set(false);
        probe_close.closes.set(probe_close.closes.get() + 1);
    });
    let probe_toggle = Rc::clone(&probe);
    let on_toggle = use_callback(move |value| probe_toggle.toggles.borrow_mut().push(value));
    let probe_clear = Rc::clone(&probe);
    let on_clear = use_callback(move |_| probe_clear.clears.set(probe_clear.clears.get() + 1));
    let probe_action = Rc::clone(&probe);
    let on_action = use_callback(move |index| probe_action.actions.borrow_mut().push(index));
    let row_has_action = use_callback(|index| index < 2);
    let mut options = UseMultiComboboxOptions::new(
        probe.items.borrow().clone().unwrap_or_else(choices),
        "test-list".into(),
        is_open(),
        on_open,
        on_close,
        on_toggle,
    );
    assert!(!options.has_search);
    assert!(!options.has_value);
    assert!(!options.is_disabled);
    assert!(!options.is_grid);
    options.has_search = probe.has_search;
    options.has_value = probe.has_value;
    options.is_disabled = probe.is_disabled;
    options.is_grid = probe.is_grid;
    if !probe.should_omit_clear {
        options.on_clear = Some(on_clear);
    }
    options.on_activate_action = Some(on_action);
    options.row_has_action = Some(row_has_action);
    probe.binding.replace(Some(use_multi_combobox(options)));
    rsx! { input { id: "caller-control" } }
}

#[test]
fn active_descendant_requires_open_and_highlight_and_toggles_keep_both() {
    let (probe, mut dom) = Probe {
        has_search: true,
        ..Probe::default()
    }
    .mount();
    let mut visibility = probe
        .visibility
        .borrow()
        .expect("caller visibility mounted");
    for is_open in [false, true] {
        visibility.set(is_open);
        for index in [-1, 1] {
            probe.binding().set_highlighted_index(index);
            dom.render_immediate_to_vec();
            assert_eq!(probe.binding().highlighted_index, index);
            assert_eq!(
                probe.binding().active_descendant_id.as_deref(),
                (is_open && index == 1).then_some("test-list-item-1")
            );
        }
    }

    for count in 1..=3 {
        assert!(!probe.key(Key::Enter));
        dom.render_immediate_to_vec();
        assert!(
            *visibility.peek(),
            "toggle must not close caller visibility"
        );
        assert_eq!(probe.closes.get(), 0);
        assert_eq!(probe.binding().highlighted_index, 1);
        assert_eq!(
            probe.binding().active_descendant_id.as_deref(),
            Some("test-list-item-1")
        );
        assert_eq!(probe.toggles.borrow().as_slice(), vec!["apple"; count]);
    }

    assert!(!probe.key(Key::Escape));
    dom.render_immediate_to_vec();
    assert!(!*visibility.peek());
    assert_eq!(probe.binding().highlighted_index, -1);
    assert_eq!(probe.binding().active_descendant_id, None);
    assert_eq!(probe.closes.get(), 1);
}

#[test]
fn opening_refusal_preserves_highlight_and_hook_close_resets_it() {
    let (probe, mut dom) = Probe::default().mount();
    assert_eq!(probe.binding().highlighted_index, -1);
    assert_eq!(probe.binding().active_descendant_id, None);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("id=\"caller-control\""));
    assert!(!html.contains("aria-"));

    probe.binding().set_highlighted_index(2);
    probe.should_refuse.set(true);
    assert!(!probe.key(Key::ArrowDown));
    dom.render_immediate_to_vec();
    assert_eq!(probe.opens.get(), 1);
    assert_eq!(probe.binding().highlighted_index, 2);
    assert_eq!(probe.binding().active_descendant_id, None);

    probe.should_refuse.set(false);
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    assert_eq!(
        probe.binding().active_descendant_id.as_deref(),
        Some("test-list-item-1")
    );
    assert!(probe.key(Key::Tab));
    dom.render_immediate_to_vec();
    assert_eq!(probe.closes.get(), 1);
    assert_eq!(probe.binding().highlighted_index, -1);
    assert_eq!(probe.binding().active_descendant_id, None);
}

#[test]
fn caller_visibility_and_rendered_order_drive_bindings_and_selection() {
    let (probe, mut dom) = Probe {
        should_keep_closed: Cell::new(true),
        items: RefCell::new(Some(choices().into_iter().rev().collect())),
        ..Probe::default()
    }
    .mount();
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    assert_eq!(probe.opens.get(), 1);
    assert_eq!(probe.binding().highlighted_index, 0);
    assert_eq!(probe.binding().active_descendant_id, None);
    assert_eq!(probe.binding().get_item_id(0), "test-list-item-0");
    assert_eq!(
        probe.binding().get_action_cell_id(0),
        "test-list-item-0-action"
    );

    let mut visibility = probe
        .visibility
        .borrow()
        .expect("caller visibility mounted");
    visibility.set(true);
    dom.render_immediate_to_vec();
    assert_eq!(probe.opens.get(), 1);
    assert_eq!(
        probe.binding().active_descendant_id.as_deref(),
        Some("test-list-item-0")
    );
    assert!(!probe.key(Key::Enter));
    assert_eq!(probe.toggles.borrow().as_slice(), ["banana"]);
    assert!(!probe.key(Key::ArrowDown));
    dom.render_immediate_to_vec();
    assert!(!probe.key(Key::Enter));
    assert_eq!(probe.toggles.borrow().as_slice(), ["banana", "apricot"]);
    assert_eq!(probe.closes.get(), 0);

    visibility.set(false);
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().active_descendant_id, None);
    assert_eq!(probe.closes.get(), 0);
}

#[test]
fn close_resets_highlight_before_calling_the_caller() {
    let (probe, mut dom) = Probe {
        should_probe_close: true,
        is_grid: true,
        ..Probe::default()
    }
    .mount();
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    assert!(!probe.key(Key::ArrowRight));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_cell, MultiComboboxCell::Action);
    // Close through the click callback so on_close can synchronously invoke
    // the distinct keyboard callback without recursively borrowing it.
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    assert_eq!(probe.closes.get(), 1);
    assert!(probe.toggles.borrow().is_empty());
    assert!(probe.actions.borrow().is_empty());
    assert_eq!(probe.binding().highlighted_index, -1);
    assert_eq!(probe.binding().highlighted_cell, MultiComboboxCell::Option);
    assert_eq!(probe.binding().active_descendant_id, None);
}

#[test]
fn activation_respects_disabled_choices_and_leaves_the_popup_open() {
    let (probe, mut dom) = Probe {
        has_value: true,
        ..Probe::default()
    }
    .mount();
    assert!(!probe.key(Key::Backspace));
    assert_eq!(probe.clears.get(), 1);
    for opening_key in [Key::Enter, Key::Character(" ".into())] {
        assert!(!probe.key(opening_key));
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, 1);
        probe.binding().set_highlighted_index(0);
        assert!(!probe.key(Key::Enter));
        assert!(probe.toggles.borrow().is_empty());
        assert!(probe.key(Key::Delete));
        assert_eq!(probe.clears.get(), 1);
        assert!(!probe.key(Key::Home));
        assert!(!probe.key(Key::Enter));
        dom.render_immediate_to_vec();
        assert_eq!(probe.toggles.borrow().as_slice(), ["apple"]);
        assert_eq!(probe.binding().highlighted_index, 1);
        assert!(probe.binding().active_descendant_id.is_some());
        assert!(!probe.key(Key::Escape));
        dom.render_immediate_to_vec();
        probe.toggles.borrow_mut().clear();
    }
}

#[test]
fn typeahead_opens_on_a_match_and_space_toggles_it() {
    let (probe, mut dom) = Probe::default().mount();
    assert!(!probe.key(Key::Character("b".into())));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, 3);
    assert!(!probe.key(Key::Character(" ".into())));
    assert_eq!(probe.toggles.borrow().as_slice(), ["banana"]);
    assert_eq!(probe.closes.get(), 0);
    assert!(!probe.key(Key::Escape));
    dom.render_immediate_to_vec();
    assert!(!probe.key(Key::Character("a".into())));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, 1);
}

#[test]
fn search_leaves_editing_alone_and_disabled_control_ignores_requests() {
    let (probe, mut dom) = Probe {
        has_search: true,
        has_value: true,
        ..Probe::default()
    }
    .mount();
    for key in [
        Key::Delete,
        Key::Backspace,
        Key::Character("a".into()),
        Key::Character(" ".into()),
    ] {
        assert!(probe.key(key));
    }
    assert_eq!(probe.clears.get(), 0);
    assert_eq!(probe.opens.get(), 0);
    assert!(!probe.key(Key::Enter));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, -1);
    assert!(!probe.key(Key::ArrowUp));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, 1);
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    assert!(!probe.key(Key::ArrowUp));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, 3);

    let (disabled, mut disabled_dom) = Probe {
        is_disabled: true,
        has_value: true,
        is_grid: true,
        ..Probe::default()
    }
    .mount();
    let mut visibility = disabled
        .visibility
        .borrow()
        .expect("caller visibility mounted");
    for is_open in [false, true] {
        visibility.set(is_open);
        disabled_dom.render_immediate_to_vec();
        disabled.binding().on_trigger_click.call(());
        for key in [
            Key::ArrowDown,
            Key::ArrowUp,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::Home,
            Key::End,
            Key::PageUp,
            Key::PageDown,
            Key::Enter,
            Key::Escape,
            Key::Tab,
            Key::Delete,
            Key::Backspace,
            Key::Character(" ".into()),
            Key::Character("b".into()),
        ] {
            assert!(disabled.key(key));
        }
        disabled_dom.render_immediate_to_vec();
        assert_eq!(disabled.opens.get(), 0);
        assert_eq!(disabled.closes.get(), 0);
        assert_eq!(disabled.clears.get(), 0);
        assert!(disabled.toggles.borrow().is_empty());
        assert!(disabled.actions.borrow().is_empty());
        assert_eq!(disabled.binding().highlighted_index, -1);
    }
}

#[test]
fn default_listbox_and_grid_rows_without_actions_keep_the_option_cell() {
    for is_grid in [false, true] {
        let (probe, mut dom) = Probe {
            is_grid,
            ..Probe::default()
        }
        .mount();
        for key in [Key::Backspace, Key::Delete] {
            assert!(probe.key(key));
        }
        assert_eq!(probe.clears.get(), 0);
        probe.binding().on_trigger_click.call(());
        dom.render_immediate_to_vec();
        let index = if is_grid { 2 } else { 1 };
        probe.binding().set_highlighted_index(index as isize);
        dom.render_immediate_to_vec();
        assert!(probe.key(Key::ArrowRight));
        probe.binding().on_item_mouse_enter(
            &choices()[index],
            index,
            Some(MultiComboboxCell::Action),
        );
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_cell, MultiComboboxCell::Option);
        assert!(!probe.key(Key::Enter));
        let expected = if is_grid { "apricot" } else { "apple" };
        assert_eq!(probe.toggles.borrow().as_slice(), [expected]);
        assert!(probe.actions.borrow().is_empty());
        probe.binding().set_highlighted_index(-1);
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, -1);
        assert_eq!(probe.binding().highlighted_cell, MultiComboboxCell::Option);
        assert_eq!(probe.binding().active_descendant_id, None);
    }
}

#[test]
fn clearing_requires_callback_value_closed_and_nonsearch_for_both_keys() {
    for has_search in [false, true] {
        for has_value in [false, true] {
            for should_omit_clear in [false, true] {
                for is_open in [false, true] {
                    let (probe, mut dom) = Probe {
                        has_search,
                        has_value,
                        should_omit_clear,
                        ..Probe::default()
                    }
                    .mount();
                    let mut visibility = probe
                        .visibility
                        .borrow()
                        .expect("caller visibility mounted");
                    visibility.set(is_open);
                    dom.render_immediate_to_vec();
                    let should_clear = !has_search && has_value && !should_omit_clear && !is_open;
                    for (index, key) in [Key::Delete, Key::Backspace].into_iter().enumerate() {
                        assert_eq!(probe.key(key), !should_clear);
                        assert_eq!(probe.clears.get(), if should_clear { index + 1 } else { 0 });
                    }
                    assert_eq!(probe.opens.get(), 0);
                    assert_eq!(probe.closes.get(), 0);
                    assert!(probe.toggles.borrow().is_empty());
                }
            }
        }
    }
}

#[test]
fn hover_selects_option_or_action_ids_without_adding_dom_attributes() {
    let (probe, mut dom) = Probe {
        is_grid: true,
        ..Probe::default()
    }
    .mount();
    let unwired_html = dioxus_ssr::render(&dom);
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    for (index, cell, expected_cell) in [
        (
            1,
            Some(MultiComboboxCell::Action),
            MultiComboboxCell::Action,
        ),
        (1, None, MultiComboboxCell::Option),
        (
            0,
            Some(MultiComboboxCell::Action),
            MultiComboboxCell::Action,
        ),
        (
            1,
            Some(MultiComboboxCell::Option),
            MultiComboboxCell::Option,
        ),
    ] {
        probe
            .binding()
            .on_item_mouse_enter(&choices()[index], index, cell);
        dom.render_immediate_to_vec();
        let binding = probe.binding();
        assert_eq!(binding.highlighted_index, index as isize);
        assert_eq!(binding.highlighted_cell, expected_cell);
        let expected_id = match expected_cell {
            MultiComboboxCell::Option => binding.get_item_id(index),
            MultiComboboxCell::Action => binding.get_action_cell_id(index),
        };
        assert_eq!(
            binding.active_descendant_id.as_deref(),
            Some(expected_id.as_str())
        );
        // Computing bindings must not add attributes to an unwired caller's input.
        assert_eq!(dioxus_ssr::render(&dom), unwired_html);
    }
    assert!(probe.toggles.borrow().is_empty());
    assert!(probe.actions.borrow().is_empty());
}

fn choices_with_disabled_edges_and_middle() -> Vec<SelectorChoice> {
    ["Archived", "Apple", "Apricot", "Banana", "Closed"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| SelectorChoice {
            value: label.to_lowercase(),
            label: label.into(),
            is_disabled: matches!(index, 0 | 2 | 4),
        })
        .collect()
}

#[test]
fn opening_modes_choose_enabled_edges_or_leave_search_unhighlighted() {
    for has_search in [false, true] {
        // None represents a trigger press rather than a keyboard event.
        for opening in [
            None,
            Some(Key::Enter),
            Some(Key::ArrowDown),
            Some(Key::ArrowUp),
            Some(Key::Character(" ".into())),
        ] {
            let (probe, mut dom) = Probe {
                has_search,
                items: RefCell::new(Some(choices_with_disabled_edges_and_middle())),
                ..Probe::default()
            }
            .mount();
            let expected = match &opening {
                Some(Key::Character(_)) if has_search => None,
                Some(Key::ArrowUp) => Some(3),
                Some(Key::ArrowDown) => Some(1),
                _ if has_search => Some(-1),
                _ => Some(1),
            };
            if let Some(key) = opening {
                assert_eq!(probe.key(key), expected.is_none());
            } else {
                probe.binding().on_trigger_click.call(());
            }
            dom.render_immediate_to_vec();
            assert_eq!(probe.opens.get(), usize::from(expected.is_some()));
            assert_eq!(probe.binding().highlighted_index, expected.unwrap_or(-1));
            assert!(probe.toggles.borrow().is_empty());
            assert_eq!(probe.closes.get(), 0);
        }
    }
}

#[test]
fn navigation_skips_disabled_rows_and_activation_never_closes() {
    let (probe, mut dom) = Probe {
        items: RefCell::new(Some(choices_with_disabled_edges_and_middle())),
        ..Probe::default()
    }
    .mount();
    assert!(!probe.key(Key::ArrowDown));
    dom.render_immediate_to_vec();
    for (key, expected) in [
        (Key::ArrowDown, 3),
        (Key::ArrowDown, 3),
        (Key::ArrowUp, 1),
        (Key::ArrowUp, 1),
        (Key::End, 3),
        (Key::Home, 1),
        (Key::PageDown, 3),
        (Key::PageUp, 1),
    ] {
        assert!(!probe.key(key));
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, expected);
    }
    for index in [0, 2, 4] {
        probe.binding().set_highlighted_index(index);
        for key in [Key::Enter, Key::Character(" ".into())] {
            assert!(!probe.key(key));
        }
    }
    assert!(probe.toggles.borrow().is_empty());
    probe.binding().set_highlighted_index(3);
    for key in [Key::Enter, Key::Character(" ".into())] {
        assert!(!probe.key(key));
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, 3);
        assert_eq!(
            probe.binding().active_descendant_id.as_deref(),
            Some("test-list-item-3")
        );
        assert_eq!(probe.closes.get(), 0);
    }
    assert_eq!(probe.toggles.borrow().as_slice(), ["banana", "banana"]);
    for key in [Key::Escape, Key::Tab] {
        assert_eq!(probe.key(key.clone()), key == Key::Tab);
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, -1);
        assert_eq!(probe.binding().active_descendant_id, None);
        if key == Key::Escape {
            assert!(!probe.key(Key::ArrowUp));
            dom.render_immediate_to_vec();
        }
    }
    assert_eq!(probe.closes.get(), 2);
}

#[test]
fn repeated_letters_cycle_after_current_and_prefix_refines_without_space() {
    let (probe, mut dom) = Probe::default().mount();
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    for (letter, expected) in [("a", 2), ("a", 1), ("a", 2), ("p", 2), ("r", 2)] {
        assert!(!probe.key(Key::Character(letter.into())));
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, expected);
    }
    assert!(!probe.key(Key::Character(" ".into())));
    assert_eq!(probe.toggles.borrow().as_slice(), ["apricot"]);
    assert_eq!(probe.closes.get(), 0);
    assert!(!probe.key(Key::Escape));
    dom.render_immediate_to_vec();
    assert!(!probe.key(Key::Character("b".into())));
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, 3);
}

#[test]
fn search_edit_keys_and_letters_do_not_move_an_open_highlight() {
    let (probe, mut dom) = Probe {
        has_search: true,
        has_value: true,
        ..Probe::default()
    }
    .mount();
    assert!(!probe.key(Key::ArrowDown));
    dom.render_immediate_to_vec();
    for key in [
        Key::Character("b".into()),
        Key::Character(" ".into()),
        Key::Backspace,
        Key::Delete,
    ] {
        assert!(probe.key(key));
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, 1);
    }
    assert!(probe.toggles.borrow().is_empty());
    assert_eq!(probe.clears.get(), 0);
    assert_eq!(probe.opens.get(), 1);
    for (key, expected) in [(Key::PageDown, 3), (Key::PageUp, 1)] {
        assert!(!probe.key(key));
        dom.render_immediate_to_vec();
        assert_eq!(probe.binding().highlighted_index, expected);
    }
}

#[test]
fn grid_actions_are_independent_and_setting_the_index_resets_the_cell() {
    let (probe, mut dom) = Probe {
        is_grid: true,
        ..Probe::default()
    }
    .mount();
    assert!(probe.key(Key::Delete));
    assert_eq!(probe.clears.get(), 0);
    probe.binding().on_trigger_click.call(());
    dom.render_immediate_to_vec();
    let rows = choices();
    probe.binding().on_item_mouse_enter(&rows[0], 0, None);
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_index, 1);
    probe
        .binding()
        .on_item_mouse_enter(&rows[0], 0, Some(MultiComboboxCell::Action));
    dom.render_immediate_to_vec();
    let binding = probe.binding();
    assert_eq!(binding.highlighted_cell, MultiComboboxCell::Action);
    assert_eq!(
        binding.active_descendant_id.as_deref(),
        Some("test-list-item-0-action")
    );
    assert!(!probe.key(Key::Enter));
    assert_eq!(probe.actions.borrow().as_slice(), [0]);
    assert!(probe.toggles.borrow().is_empty());
    binding.set_highlighted_index(0);
    dom.render_immediate_to_vec();
    assert_eq!(probe.binding().highlighted_cell, MultiComboboxCell::Option);
    assert_eq!(
        probe.binding().active_descendant_id.as_deref(),
        Some("test-list-item-0")
    );
}
