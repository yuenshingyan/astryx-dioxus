use std::collections::HashSet;

use dioxus::prelude::*;

use astryx_dioxus::{Table, TableDataRow, UseTableGroupedRowsConfig, use_table_grouped_rows};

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

fn keys(rows: &[TableDataRow], key: fn(&TableDataRow) -> &str) -> Vec<&str> {
    rows.iter().map(key).collect()
}
