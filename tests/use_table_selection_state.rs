use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    InvalidTableSelectionData, TableSelectAll, TableSelectionCallbacks, TableSelectionIdKey,
    TableSelectionProperties, TableSelectionUpdate, UseTableSelectionStateConfig,
    UseTableSelectionStateResult, use_table_selection_state,
};

#[derive(Clone, Copy)]
struct Row(&'static str);

impl TableSelectionProperties for Row {
    fn selection_property(&self, name: &str) -> Option<String> {
        (name == "id").then(|| self.0.to_owned())
    }
}

const DATA: [Row; 5] = [
    Row("a"),
    Row("b"),
    Row("locked"),
    Row("other-lock"),
    Row("summary"),
];

fn keys<const N: usize>(ids: [&str; N]) -> HashSet<String> {
    ids.into_iter().map(str::to_owned).collect()
}

type SelectionResult = Result<UseTableSelectionStateResult<Row>, InvalidTableSelectionData>;

struct Probe {
    data: &'static [Row],
    property: Option<&'static str>,
    has_rules: bool,
    selected_keys: RefCell<HashSet<String>>,
    pending: RefCell<Vec<TableSelectionUpdate>>,
    result: RefCell<Option<SelectionResult>>,
}

impl Probe {
    fn mount(
        data: &'static [Row],
        property: Option<&'static str>,
        has_rules: bool,
        initial: HashSet<String>,
    ) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(Self {
            data,
            property,
            has_rules,
            selected_keys: RefCell::new(initial),
            pending: RefCell::default(),
            result: RefCell::default(),
        });
        let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn apply_pending(&self) {
        let mut keys = self.selected_keys.borrow_mut();
        for update in self.pending.take() {
            update(&mut keys);
        }
    }
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let receiver = Rc::clone(&probe);
    let mut config = UseTableSelectionStateConfig {
        data: probe.data,
        id_key: match probe.property {
            Some(name) => TableSelectionIdKey::property(name),
            None => TableSelectionIdKey::function(|row: &Row| row.0.to_owned()),
        },
        selected_keys: probe.selected_keys.borrow().clone(),
        set_selected_keys: EventHandler::new(move |update| {
            receiver.pending.borrow_mut().push(update)
        }),
        get_is_item_selectable: None,
        get_is_item_enabled: None,
    };
    if probe.has_rules {
        config.get_is_item_selectable = Some(Box::new(|row| row.0 != "summary"));
        config.get_is_item_enabled =
            Some(Box::new(|row| !matches!(row.0, "locked" | "other-lock")));
    }
    probe
        .result
        .replace(Some(use_table_selection_state(config)));
    rsx! {}
}

#[test]
fn both_id_forms_and_omitted_predicates_admit_every_row() {
    for property in [None, Some("id")] {
        let (probe, _dom) = Probe::mount(&DATA, property, false, keys(["a"]));
        let output = probe.result.borrow();
        let config = &output.as_ref().unwrap().as_ref().unwrap().selection_config;
        assert!(config.get_is_item_selected(&DATA[0]));
        assert!(!config.get_is_item_selected(&DATA[1]));
        assert!(
            DATA.iter()
                .all(|row| config.get_is_item_selectable(row) && config.get_is_item_enabled(row))
        );
        assert!(config.get_is_indeterminate());
        config.on_select_all(true);
        assert_eq!(*probe.selected_keys.borrow(), keys(["a"]));
        probe.apply_pending();
        assert_eq!(
            *probe.selected_keys.borrow(),
            keys(["a", "b", "locked", "other-lock", "summary"])
        );
    }
}

#[test]
fn bulk_updates_only_actionable_rows_and_complete_clear_removes_every_key() {
    let initial = keys(["a", "locked", "summary", "outside"]);
    let (probe, _dom) = Probe::mount(&DATA, Some("id"), true, initial.clone());
    let output = probe.result.borrow();
    let output = output.as_ref().unwrap().as_ref().unwrap();
    let config = &output.selection_config;
    let state = &output.selection_state;
    assert_eq!(state.selected_keys(), &initial);
    assert_eq!(state.selected_count(), 4);
    assert!(state.has_selection());
    assert!(!config.get_is_item_selectable(&DATA[4]));
    assert!(!config.get_is_item_enabled(&DATA[2]));
    assert!(config.get_is_item_selected(&DATA[2]));
    assert!(!config.get_is_all_selected());
    assert!(config.get_is_indeterminate());

    config.on_select_all(true);
    probe.apply_pending();
    assert_eq!(
        *probe.selected_keys.borrow(),
        keys(["a", "b", "locked", "summary", "outside"])
    );
    config.on_select_all(false);
    probe.apply_pending();
    assert_eq!(
        *probe.selected_keys.borrow(),
        keys(["locked", "summary", "outside"])
    );

    state.clear_selection();
    probe.apply_pending();
    assert!(probe.selected_keys.borrow().is_empty());
}

#[test]
fn plugin_callbacks_only_bulk_toggle_actionable_keys_in_the_supplied_view() {
    let (probe, _dom) = Probe::mount(&DATA[1..], Some("id"), true, keys(["a", "locked"]));
    let UseTableSelectionStateResult {
        selection_config,
        selection_state,
    } = probe.result.take().unwrap().unwrap();
    let callbacks = TableSelectionCallbacks::from(selection_config);
    let is_enabled = callbacks.get_is_item_enabled.as_ref().unwrap();
    let is_selectable = callbacks.get_is_item_selectable.as_ref().unwrap();
    assert!(!(callbacks.get_is_all_selected)());
    assert!((callbacks.get_is_item_selected)(&DATA[2]));
    assert!(!is_enabled(&DATA[2]));
    assert!(!is_selectable(&DATA[4]));

    (callbacks.on_select_all)(TableSelectAll {
        is_all_selected: true,
    });
    assert_eq!(probe.pending.borrow().len(), 1);
    assert_eq!(*probe.selected_keys.borrow(), keys(["a", "locked"]));
    probe.apply_pending();
    assert_eq!(*probe.selected_keys.borrow(), keys(["a", "b", "locked"]));
    assert_eq!(selection_state.selected_keys(), &keys(["a", "locked"]));

    (callbacks.on_select_all)(TableSelectAll {
        is_all_selected: false,
    });
    probe.apply_pending();
    assert_eq!(*probe.selected_keys.borrow(), keys(["a", "locked"]));
}

#[test]
fn item_and_bulk_actions_compose_against_the_latest_owned_keys() {
    let (probe, _dom) = Probe::mount(&DATA[..2], None, false, keys(["a", "b"]));
    let output = probe.result.borrow();
    let config = &output.as_ref().unwrap().as_ref().unwrap().selection_config;
    assert!(config.get_is_all_selected());
    assert!(!config.get_is_indeterminate());
    config.on_select_all(false);
    config.on_select_item(&DATA[0], true);
    config.on_select_item(&DATA[1], true);
    config.on_select_item(&DATA[0], false);
    probe.selected_keys.borrow_mut().insert("late".into());
    probe.apply_pending();
    assert_eq!(*probe.selected_keys.borrow(), keys(["b", "late"]));
}

#[test]
fn an_empty_view_has_no_bulk_selection_even_when_the_toolbar_has_selection() {
    let (probe, _dom) = Probe::mount(&[], Some("id"), false, keys(["outside"]));
    let output = probe.result.borrow();
    let output = output.as_ref().unwrap().as_ref().unwrap();
    assert!(!output.selection_config.get_is_all_selected());
    assert!(!output.selection_config.get_is_indeterminate());
    assert!(output.selection_state.has_selection());
    output.selection_config.on_select_all(false);
    probe.apply_pending();
    assert_eq!(*probe.selected_keys.borrow(), keys(["outside"]));
}

#[test]
fn invalid_ids_are_rejected() {
    let (probe, _dom) = Probe::mount(&DATA, Some("unknown"), false, keys([]));
    assert_eq!(
        probe.result.borrow().as_ref().unwrap().as_ref().err(),
        Some(&InvalidTableSelectionData::MissingIdProperty { row_index: 0 })
    );
    let (probe, _dom) = Probe::mount(&[Row("a"), Row("a")], None, false, keys([]));
    assert_eq!(
        probe.result.borrow().as_ref().unwrap().as_ref().err(),
        Some(&InvalidTableSelectionData::DuplicateId { row_index: 1 })
    );
}
