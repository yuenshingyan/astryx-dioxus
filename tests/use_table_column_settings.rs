use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    ColumnSettingsOption, SelectorChoice, TableColumnSettings, UseTableColumnSettingsConfig,
    use_table_column_settings,
};

fn keys(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[derive(Default)]
struct Probe {
    active: RefCell<Vec<String>>,
    defaults: RefCell<Option<Vec<String>>>,
    requests: RefCell<Vec<Vec<String>>>,
    settings: RefCell<Option<TableColumnSettings>>,
}

impl Probe {
    fn mount(active: &[&str], defaults: Option<&[&str]>) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(Self {
            active: RefCell::new(keys(active)),
            defaults: RefCell::new(defaults.map(keys)),
            ..Self::default()
        });
        let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn settings(&self) -> TableColumnSettings {
        self.settings.borrow().clone().expect("settings rendered")
    }
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let owner = Rc::clone(&probe);
    let settings = use_table_column_settings(UseTableColumnSettingsConfig {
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
            ColumnSettingsOption::new("role", "Duplicate"),
            ColumnSettingsOption::new(" ", "Blank"),
        ],
        active_column_keys: probe.active.borrow().clone(),
        on_change_active_column_keys: EventHandler::new(move |next| {
            owner.requests.borrow_mut().push(next);
        }),
        default_column_keys: probe.defaults.borrow().clone(),
    });
    probe.settings.replace(Some(settings));
    rsx! {}
}

#[test]
fn transform_follows_only_the_controlled_keys_and_preserves_caller_columns() {
    let (probe, mut dom) = Probe::mount(&["role", "missing", "name", "role"], None);
    let columns = [("name", 1), ("email", 2), ("role", 3)];
    let settings = probe.settings();
    assert_eq!(
        settings.filter_columns(&columns, |column| column.0),
        [&columns[2], &columns[0]],
    );
    settings.set_active_column_keys(keys(&["email", "missing", "role", "email"]));
    assert_eq!(*probe.requests.borrow(), [keys(&["email", "role", "name"])]);
    assert_eq!(
        probe.settings().active_column_keys(),
        keys(&["role", "missing", "name", "role"])
    );

    // Accept a different order from the request to verify the owner is authoritative.
    probe.active.replace(keys(&["role", "name", "email"]));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert_eq!(
        probe.settings().filter_columns(&columns, |column| column.0),
        [&columns[2], &columns[0], &columns[1]],
    );

    probe.active.replace(vec![]);
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(
        probe
            .settings()
            .filter_columns(&columns, |column| column.0)
            .is_empty()
    );
}

#[test]
fn toggles_remove_or_append_and_do_not_request_essential_or_unknown_keys() {
    let (probe, _dom) = Probe::mount(&["name", "email"], None);
    let settings = probe.settings();
    assert!(settings.is_column_active("email"));
    assert!(!settings.is_column_active("role"));
    assert!(settings.is_column_toggleable("email"));
    assert!(!settings.is_column_toggleable("name"));
    assert!(!settings.is_column_toggleable("unknown"));
    settings.toggle_column("name");
    settings.toggle_column("unknown");
    assert!(probe.requests.borrow().is_empty());
    settings.toggle_column("email");
    settings.toggle_column("role");
    assert_eq!(
        *probe.requests.borrow(),
        [keys(&["name"]), keys(&["name", "email", "role"])]
    );
}

#[test]
fn reset_requests_explicit_defaults_or_all_columns_without_mutating_active_keys() {
    for (defaults, expected) in [
        (Some(&["role", "name"][..]), &["role", "name"][..]),
        (Some(&[][..]), &["name"][..]),
        (
            Some(&["role", "missing", "role", "email"][..]),
            &["role", "email", "name"][..],
        ),
        (None, &["name", "email", "role"][..]),
    ] {
        let (probe, _dom) = Probe::mount(&["name", "email"], defaults);
        let settings = probe.settings();
        settings.reset_to_default();
        assert_eq!(*probe.requests.borrow(), [keys(expected)]);
        assert_eq!(settings.active_column_keys(), keys(&["name", "email"]));
    }
}

#[test]
fn headless_settings_render_no_picker_or_style_and_emit_no_initial_request() {
    let (probe, dom) = Probe::mount(&["name", "role"], None);
    assert_eq!(dioxus_ssr::render(&dom), "");
    assert!(probe.requests.borrow().is_empty());
}

#[test]
fn toggle_and_reset_read_the_new_controlled_inputs_after_owner_rerenders() {
    let (probe, mut dom) = Probe::mount(&["name", "email"], Some(&["email"]));
    probe.active.replace(keys(&["role", "name"]));
    probe.defaults.replace(Some(keys(&["role", "email"])));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();

    let settings = probe.settings();
    assert!(settings.is_column_active("role"));
    assert!(!settings.is_column_active("email"));
    settings.toggle_column("email");
    settings.toggle_column("role");
    settings.reset_to_default();
    assert_eq!(
        *probe.requests.borrow(),
        [
            keys(&["role", "name", "email"]),
            keys(&["name"]),
            keys(&["role", "email", "name"]),
        ]
    );
    assert_eq!(settings.active_column_keys(), keys(&["role", "name"]));
}

#[test]
fn picker_options_preserve_labels_and_disable_essential_columns() {
    let (probe, _dom) = Probe::mount(&["name"], None);
    let settings = probe.settings();
    assert_eq!(settings.columns().len(), 3);
    assert_eq!(settings.columns()[0].group.as_deref(), Some("Identity"));
    assert_eq!(settings.columns()[1].group.as_deref(), Some("Identity"));
    assert_eq!(settings.columns()[2].group, None);
    assert_eq!(
        settings.multi_selector_options(),
        [
            SelectorChoice {
                value: "name".into(),
                label: "Name".into(),
                is_disabled: true
            },
            SelectorChoice {
                value: "email".into(),
                label: "Email address".into(),
                is_disabled: false
            },
            SelectorChoice {
                value: "role".into(),
                label: "Role".into(),
                is_disabled: false
            },
        ]
    );
}
