use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    ColumnSettingsOption, TableColumnSettingsState, UseTableColumnSettingsStateConfig,
    use_table_column_settings, use_table_column_settings_state,
};

fn keys(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[derive(Default)]
struct Probe {
    active: RefCell<Vec<String>>,
    defaults: Option<Vec<String>>,
    requests: RefCell<Vec<Vec<String>>>,
    state: RefCell<Option<TableColumnSettingsState>>,
}

impl Probe {
    fn mount(active: &[&str], defaults: Option<&[&str]>) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(Self {
            active: RefCell::new(keys(active)),
            defaults: defaults.map(keys),
            ..Self::default()
        });
        let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn state(&self) -> TableColumnSettingsState {
        self.state
            .borrow()
            .clone()
            .expect("settings state rendered")
    }
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let owner = Rc::clone(&probe);
    let config = UseTableColumnSettingsStateConfig {
        columns: vec![
            ColumnSettingsOption {
                is_always_visible: true,
                group: Some("Identity".into()),
                ..ColumnSettingsOption::new("name", "Name")
            },
            ColumnSettingsOption {
                group: Some("Identity".into()),
                ..ColumnSettingsOption::new("email", "Email address")
            },
            ColumnSettingsOption::new("role", "Role"),
            ColumnSettingsOption {
                is_always_visible: true,
                ..ColumnSettingsOption::new("id", "ID")
            },
        ],
        active_column_keys: probe.active.borrow().clone(),
        on_change_active_column_keys: EventHandler::new(move |next| {
            owner.requests.borrow_mut().push(next);
        }),
        default_column_keys: probe.defaults.clone(),
    };
    let state = use_table_column_settings_state(config.clone());
    assert!(state.column_settings_config() == &config);
    probe.state.replace(Some(state));
    rsx! {}
}

#[test]
fn config_plugs_into_the_column_transform_without_rewriting_controlled_keys() {
    let (probe, _dom) = Probe::mount(&["role", "name", "unknown"], Some(&["name", "id"]));
    let state = probe.state();
    let config = state.column_settings_config();
    assert_eq!(config.columns[1].label, "Email address");
    assert_eq!(config.columns[1].group.as_deref(), Some("Identity"));
    assert_eq!(config.default_column_keys, Some(keys(&["name", "id"])));
    assert_eq!(
        state.active_column_keys(),
        keys(&["role", "name", "unknown"])
    );

    let settings = use_table_column_settings(config.clone());
    assert_eq!(
        settings.filter_columns(&["name", "email", "role", "id"], |key| key),
        [&"role", &"name"]
    );
}

#[test]
fn toggle_uses_the_latest_rendered_keys_and_leaves_always_visible_keys_alone() {
    let (probe, mut dom) = Probe::mount(&["name", "email", "id"], None);
    let state = probe.state();
    assert!(state.is_column_active("email"));
    assert!(!state.is_column_active("role"));
    assert!(state.is_column_toggleable("email"));
    assert!(!state.is_column_toggleable("name"));
    state.toggle_column("name");
    assert!(probe.requests.borrow().is_empty());

    state.toggle_column("email");
    assert_eq!(*probe.requests.borrow(), [keys(&["name", "id"])]);
    assert!(state.is_column_active("email"));

    // The owner can accept, ignore, or replace a request before rendering again.
    probe.active.replace(keys(&["id", "role", "name"]));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    let state = probe.state();
    assert!(!state.is_column_active("email"));
    assert!(state.is_column_active("role"));
    state.toggle_column("email");
    assert_eq!(
        *probe.requests.borrow(),
        [
            keys(&["name", "id"]),
            keys(&["id", "role", "name", "email"])
        ]
    );
}

#[test]
fn show_all_and_reset_distinguish_definition_order_and_explicit_defaults() {
    let all = ["name", "email", "role", "id"];
    for defaults in [Some(&["role", "name", "id"][..]), Some(&[][..]), None] {
        let (probe, _dom) = Probe::mount(&["name", "id"], defaults);
        let state = probe.state();
        state.show_all_columns();
        state.reset_to_default();
        assert_eq!(
            *probe.requests.borrow(),
            [keys(&all), keys(defaults.unwrap_or(&all))]
        );
        assert_eq!(state.active_column_keys(), keys(&["name", "id"]));
    }
}

#[test]
fn setting_keys_keeps_the_requested_order_and_appends_only_missing_essential_keys() {
    let (probe, _dom) = Probe::mount(&["name", "id"], None);
    let state = probe.state();
    state.set_active_column_keys(keys(&["role", "id", "future", "email", "role"]));
    state.set_active_column_keys(vec![]);
    assert_eq!(
        *probe.requests.borrow(),
        [
            keys(&["role", "id", "future", "email", "name"]),
            keys(&["name", "id"]),
        ]
    );
    assert_eq!(state.active_column_keys(), keys(&["name", "id"]));
}
