use std::cell::RefCell;
use std::collections::HashSet;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableDataRow, UseTableGroupedRowsConfig, UseTableGroupedRowsResult,
    use_table_grouped_rows,
};

const ROWS: [(&str, &str); 5] = [
    ("Zeta", "Zara"),
    ("Beta", "Bea"),
    ("Alpha", "Ada"),
    ("Zeta", "Zoë"),
    ("Delta", "Dan"),
];

#[test]
fn groups_once_and_keeps_unlisted_sections_in_first_seen_order() {
    let html = dioxus_ssr::render_element(rsx! { OrderedGroups {} });
    let position = |text| html.find(text).unwrap();
    assert!(position("Collapse group Beta") < position("Expand group Zeta"));
    assert!(position("Expand group Zeta") < position("Collapse group Alpha"));
    assert!(position("Collapse group Alpha") < position("Collapse group Delta"));
    assert_eq!(html.matches("Collapse group Beta").count(), 1);
    assert_eq!(html.matches("Expand group Zeta").count(), 1);
    assert!(html.contains("(2)"));
    assert!(!html.contains("Zara") && !html.contains("Zoë"));
}

#[component]
fn OrderedGroups() -> Element {
    let result = use_table_grouped_rows(UseTableGroupedRowsConfig {
        data: &ROWS,
        columns: &[&|(team, name)| {
            assert_ne!(*team, "Zeta", "collapsed members should not render cells");
            rsx! { "{name}" }
        }],
        group_by: &|(team, _)| (*team).to_owned(),
        collapsed_groups: &HashSet::from(["Zeta".to_owned()]),
        on_toggle_group: use_callback(|_: String| {}),
        render_group_header: None,
        get_row_key: None,
        group_order: &["Absent".to_owned(), "Beta".to_owned(), "Beta".to_owned()],
    });
    assert_eq!(keys(&result.data.rows, result.id_key), ["1", "4", "6"]);
    rsx! { Table { data: result.data, grouped: result.plugin } }
}

#[test]
fn keeps_the_header_when_every_member_is_hidden_and_omits_it_for_empty_input() {
    let collapsed = dioxus_ssr::render_element(rsx! { CollapsedGroups { has_data: true } });
    assert!(collapsed.contains("Expand group Zeta"));
    assert!(collapsed.contains("(1)"));
    assert!(!collapsed.contains("Zara"));

    let empty = dioxus_ssr::render_element(rsx! { CollapsedGroups { has_data: false } });
    assert!(!empty.contains("astryx-table-grouped-row"));
}

#[component]
fn CollapsedGroups(has_data: bool) -> Element {
    let result = use_table_grouped_rows(UseTableGroupedRowsConfig {
        data: if has_data { &ROWS[..1] } else { &[] },
        columns: &[&|(_, name)| rsx! { "{name}" }],
        group_by: &|(team, _)| (*team).to_owned(),
        collapsed_groups: &HashSet::from(["Zeta".to_owned()]),
        on_toggle_group: use_callback(|_: String| {}),
        render_group_header: None,
        get_row_key: None,
        group_order: &[],
    });
    rsx! { Table { data: result.data, grouped: result.plugin } }
}

#[test]
fn stable_row_keys_follow_the_item_after_reordering() {
    let _html = dioxus_ssr::render_element(rsx! { KeyedGroups {} });
}

#[component]
fn KeyedGroups() -> Element {
    let on_toggle_group = use_callback(|_: String| {});
    for data in [&ROWS[..2], &[ROWS[1], ROWS[0]][..]] {
        let result = use_table_grouped_rows(UseTableGroupedRowsConfig {
            data,
            columns: &[&|(_, name)| rsx! { "{name}" }],
            group_by: &|(team, _)| (*team).to_owned(),
            collapsed_groups: &HashSet::new(),
            on_toggle_group,
            render_group_header: None,
            get_row_key: Some(&|(_, name)| (*name).to_owned()),
            group_order: &[],
        });
        assert_eq!(
            keys(&result.data.rows, result.id_key),
            data.iter().map(|(_, name)| *name).collect::<Vec<_>>()
        );
    }
    rsx! {}
}

#[test]
fn custom_header_receives_each_key_full_count_and_controlled_collapse_state() {
    for is_collapsed in [false, true] {
        let html = dioxus_ssr::render_element(rsx! { CustomGroups { is_collapsed } });
        let button = html.find("astryx-table-grouped-row__disclosure").unwrap();
        let content = html.find("custom-Zeta-2").unwrap();
        assert!(button < content, "custom content follows the chevron");
        assert!(!html.contains("astryx-table-grouped-row__label"));
        assert_eq!(html.contains("Zara"), !is_collapsed);
        assert_eq!(html.contains("Zoë"), !is_collapsed);
        assert!(html.contains("Bea"), "other groups remain expanded");
    }
}

#[component]
fn CustomGroups(is_collapsed: bool) -> Element {
    let calls = RefCell::new(Vec::new());
    let render_header = |key: &str, count: usize, collapsed: bool| {
        calls.borrow_mut().push((key.to_owned(), count, collapsed));
        rsx! { span { "custom-{key}-{count}" } }
    };
    let collapsed_groups = if is_collapsed {
        HashSet::from(["Zeta".to_owned()])
    } else {
        HashSet::new()
    };
    let result = use_table_grouped_rows(UseTableGroupedRowsConfig {
        data: &ROWS,
        columns: &[&|(_, name)| rsx! { "{name}" }],
        group_by: &|(team, _)| (*team).to_owned(),
        collapsed_groups: &collapsed_groups,
        on_toggle_group: use_callback(|_: String| {}),
        render_group_header: Some(&render_header),
        get_row_key: None,
        group_order: &[],
    });
    assert_eq!(
        *calls.borrow(),
        vec![
            ("Zeta".to_owned(), 2, is_collapsed),
            ("Beta".to_owned(), 1, false),
            ("Alpha".to_owned(), 1, false),
            ("Delta".to_owned(), 1, false),
        ]
    );
    if is_collapsed {
        assert_eq!(keys(&result.data.rows, result.id_key), ["2", "4", "6"]);
    } else {
        assert_eq!(
            keys(&result.data.rows, result.id_key),
            ["1", "2", "4", "6", "8"]
        );
    }
    rsx! { Table { data: result.data, grouped: result.plugin } }
}

#[test]
fn returned_data_plugin_and_id_key_render_only_the_supplied_prefix() {
    for loaded in 0..=3 {
        let html = dioxus_ssr::render_element(rsx! { SuppliedPrefix { loaded } });
        assert_eq!(html.contains("Zara"), loaded > 0);
        assert_eq!(html.contains("Zoë"), loaded > 1);
        assert_eq!(html.contains("Bea"), loaded > 2);
        assert_eq!(html.contains("Collapse group Zeta"), loaded > 0);
        assert_eq!(html.contains("Collapse group Beta"), loaded > 2);
        if loaded > 0 {
            let count = loaded.min(2);
            assert!(html.contains(&format!("({count})")));
        }
    }
}

#[component]
fn SuppliedPrefix(loaded: usize) -> Element {
    // The hook groups exactly the caller's slice, without sorting by key or name.
    let ordered = [ROWS[0], ROWS[3], ROWS[1]];
    let UseTableGroupedRowsResult {
        data,
        plugin,
        id_key,
    } = use_table_grouped_rows(UseTableGroupedRowsConfig {
        data: &ordered[..loaded],
        columns: &[&|(_, name)| rsx! { "{name}" }],
        group_by: &|(team, _)| (*team).to_owned(),
        collapsed_groups: &HashSet::new(),
        on_toggle_group: use_callback(|_: String| {}),
        render_group_header: None,
        get_row_key: Some(&|(_, name)| (*name).to_owned()),
        group_order: &[],
    });
    assert_eq!(
        keys(&data.rows, id_key),
        ordered[..loaded]
            .iter()
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
    );
    rsx! { Table { data, grouped: plugin } }
}

fn keys(rows: &[TableDataRow], key: fn(&TableDataRow) -> &str) -> Vec<&str> {
    rows.iter().map(key).collect()
}
