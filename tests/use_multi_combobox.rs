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
    has_search: bool,
    has_value: bool,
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
    let probe_open = Rc::clone(&probe);
    let on_open = use_callback(move |_| {
        probe_open.opens.set(probe_open.opens.get() + 1);
        if probe_open.should_refuse.get() {
            return false;
        }
        is_open.set(true);
        true
    });
    let probe_close = Rc::clone(&probe);
    let on_close = use_callback(move |_| {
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
        choices(),
        "test-list".into(),
        is_open(),
        on_open,
        on_close,
        on_toggle,
    );
    options.has_search = probe.has_search;
    options.has_value = probe.has_value;
    options.is_disabled = probe.is_disabled;
    options.is_grid = probe.is_grid;
    options.on_clear = Some(on_clear);
    options.on_activate_action = Some(on_action);
    options.row_has_action = Some(row_has_action);
    probe.binding.replace(Some(use_multi_combobox(options)));
    rsx! { input { id: "caller-control" } }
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

    let (disabled, _dom) = Probe {
        is_disabled: true,
        has_value: true,
        ..Probe::default()
    }
    .mount();
    disabled.binding().on_trigger_click.call(());
    assert!(disabled.key(Key::ArrowDown));
    assert!(disabled.key(Key::Delete));
    assert_eq!(disabled.opens.get(), 0);
    assert_eq!(disabled.clears.get(), 0);
    assert_eq!(disabled.binding().highlighted_index, -1);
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
