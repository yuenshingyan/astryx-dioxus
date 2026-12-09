use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    Avatar, Badge, Link, StatusDot, StatusDotVariant, Table, TableColumn, TableColumnWidth,
    TableData, TableDataRow, TableResizeColumn, UseTableColumnResizeConfig,
    use_table_column_resize,
};

#[test]
fn static_width_configuration_renders_without_a_caller_callback() {
    // This configuration is pure Rust data constructed outside a Dioxus scope.
    // It is not evidence of React Server Component serialization support.
    let plugin = use_table_column_resize(UseTableColumnResizeConfig {
        columns: [
            (
                "name",
                TableColumnWidth::Proportional {
                    weight: 1.0,
                    min_width: None,
                },
            ),
            (
                "email",
                TableColumnWidth::Proportional {
                    weight: 2.0,
                    min_width: None,
                },
            ),
            ("age", TableColumnWidth::Pixel(80.0)),
        ]
        .into_iter()
        .map(|(key, width)| TableResizeColumn {
            key: key.into(),
            width: Some(width),
            is_resizable: false,
            label: None,
        })
        .collect(),
        ..UseTableColumnResizeConfig::default()
    });
    let html = render_element(rsx! {
        Table {
            columns: ["name", "email", "age"].map(|key| TableColumn {
                key: key.into(), header: rsx! { "{key}" },
            }).to_vec(),
            data: TableData {
                rows: vec![TableDataRow {
                    id: "alice".into(),
                    cells: vec![rsx! { "Alice" }, rsx! { "alice@example.com" }, rsx! { "30" }],
                }],
                ..TableData::default()
            },
            column_resize: plugin,
        }
    });
    let header = html.split_once("</thead>").expect("generated header").0;
    for (key, declaration) in [
        ("name", "--_table-resize-declared:120px"),
        ("email", "--_table-resize-declared:120px"),
        ("age", "--_table-resize-declared:80px"),
    ] {
        let cell = header
            .split("<th ")
            .find(|cell| cell.contains(&format!("data-column-key=\"{key}\"")))
            .expect("keyed header");
        let cell = cell.split_once("</th>").expect("header end").0;
        assert!(cell.contains(declaration), "{cell}");
    }
    assert!(!html.contains("role=\"separator\""), "{html}");
    assert!(html.contains("alice@example.com"), "{html}");
    assert_eq!(html.matches("<td ").count(), 3, "{html}");
}

#[test]
fn generated_table_preserves_rich_components_inside_native_cells() {
    // Build rich cell elements inside the runtime: Link creates callbacks while
    // its props are constructed, before the Table itself is rendered.
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Table {
                columns: vec![TableColumn { key: "member".into(), header: rsx! { "Member" } }],
                data: TableData {
                    rows: vec![TableDataRow {
                        id: "alice".into(),
                        cells: vec![rsx! {
                            Avatar { name: "Alice" }
                            Link { href: "/people/alice", "Alice profile" }
                            Badge { label: "Engineer" }
                            StatusDot { variant: StatusDotVariant::SUCCESS, label: "Online" }
                        }],
                    }],
                    ..TableData::default()
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("<thead class=\"astryx-table-header\"><tr"),
        "{html}"
    );
    assert!(html.contains("scope=\"col\""), "{html}");
    let body = html.split_once("<tbody ").expect("explicit body").1;
    assert_eq!(body.matches("<tr ").count(), 1, "{html}");
    assert_eq!(body.matches("<td ").count(), 1, "{html}");
    let cell = body.split_once("<td ").expect("native cell").1;
    let content = cell.split_once('>').expect("cell content").1;
    let content = content.split_once("</td>").expect("cell end").0;
    for expected in [
        "astryx-avatar",
        "href=\"/people/alice\"",
        "Alice profile",
        "astryx-badge",
        "Engineer",
        "astryx-status-dot",
        "Online",
    ] {
        assert!(content.contains(expected), "missing {expected}: {html}");
    }
    // Ordinary data rendering must retain native row semantics without inventing
    // a global total from the currently loaded page.
    assert!(!html.contains("aria-rowindex="), "{html}");
    assert!(!html.contains("aria-rowcount="), "{html}");
}
