use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableColumn, TableData, TableDataRow, UseTableStickyColumnsConfig,
    use_table_sticky_columns,
};

fn render_config(config: UseTableStickyColumnsConfig) -> String {
    let sticky_columns = use_table_sticky_columns(config);
    render_element(rsx! {
        Table {
            label: "Pinned employees",
            columns: ["name", "team", "status"].map(|key| TableColumn {
                key: key.into(), header: rsx! { "{key}" },
            }).to_vec(),
            data: TableData {
                rows: vec![TableDataRow {
                    id: "alice".into(),
                    cells: vec![rsx! { "Alice" }, rsx! { "Design" }, rsx! { "Active" }],
                }],
                ..TableData::default()
            },
            sticky_columns,
        }
    })
}

#[test]
fn empty_config_is_valid_and_preserves_native_cells_without_pinning() {
    let config = UseTableStickyColumnsConfig::default();
    assert!(config.start_keys.is_empty());
    assert!(config.end_keys.is_empty());
    let html = render_config(config);
    assert!(html.contains("<table "), "{html}");
    assert!(html.contains("aria-label=\"Pinned employees\""), "{html}");
    assert_eq!(html.matches("<th ").count(), 3, "{html}");
    assert_eq!(html.matches("<td ").count(), 3, "{html}");
    for value in ["Alice", "Design", "Active"] {
        assert!(html.contains(value), "{html}");
    }
    assert!(!html.contains("data-astryx-table-pin"), "{html}");
    assert!(!html.contains("--_table-sticky-inset"), "{html}");
}

#[test]
fn start_end_and_both_configs_preserve_server_rendered_content_until_mount() {
    // Actual offsets require layout and are asserted by the browser suite.
    for (start_keys, end_keys) in [
        (vec!["team".into()], vec![]),
        (vec![], vec!["team".into()]),
        (vec!["name".into()], vec!["status".into()]),
    ] {
        let html = render_config(UseTableStickyColumnsConfig {
            start_keys,
            end_keys,
        });
        assert_eq!(html.matches("<td ").count(), 3, "{html}");
        for key in ["name", "team", "status"] {
            assert!(
                html.contains(&format!("data-column-key=\"{key}\"")),
                "{html}"
            );
        }
        for value in ["Alice", "Design", "Active"] {
            assert!(html.contains(value), "{html}");
        }
        assert!(!html.contains("data-astryx-table-pin"), "{html}");
        assert!(!html.contains("--_table-sticky-inset"), "{html}");
    }
}
