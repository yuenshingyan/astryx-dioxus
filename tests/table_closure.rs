use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    Avatar, Badge, BadgeVariant, Link, StatusDot, StatusDotVariant, Table, TableColumn,
    TableColumnWidth, TableData, TableDataRow, TableResizeColumn, UseTableColumnResizeConfig,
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
fn positional_columns_preserve_declared_order_without_implicit_behaviors() {
    let html = render_element(rsx! {
        Table {
            columns: vec![
                TableColumn { key: "second".into(), header: rsx! { "Second heading" } },
                TableColumn { key: "first".into(), header: rsx! { "First heading" } },
            ],
            data: TableData {
                rows: vec![TableDataRow {
                    id: "stable".into(),
                    cells: vec![rsx! { strong { "First positional cell" } }, rsx! { "Second positional cell" }],
                }],
                ..TableData::default()
            },
        }
    });
    assert_eq!(html.matches("<th ").count(), 2, "{html}");
    assert!(
        html.find("Second heading").expect("second header")
            < html.find("First heading").expect("first header"),
        "{html}"
    );
    let body = html.split_once("<tbody ").expect("generated body").1;
    assert_eq!(body.matches("<td ").count(), 2, "{html}");
    assert!(
        body.contains("<strong>First positional cell</strong>"),
        "{html}"
    );
    assert!(
        body.find("First positional cell").expect("first cell")
            < body.find("Second positional cell").expect("second cell"),
        "{html}"
    );
    for absent in [
        "role=\"checkbox\"",
        "role=\"separator\"",
        "aria-sort=",
        "<button",
    ] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn legacy_blank_and_duplicate_row_ids_keep_all_native_rows_in_source_order() {
    // This checks ordinary rendering only, not virtualization admission or
    // keyed DOM retention: neither can be established by an SSR string.
    let html = render_element(rsx! {
        Table {
            data: TableData {
                rows: ["", " ", "duplicate", "duplicate", "index:0"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, id)| TableDataRow {
                        id: id.into(),
                        cells: vec![rsx! { "item-{index}" }],
                    })
                    .collect(),
                ..TableData::default()
            },
        }
    });
    assert_eq!(html.matches("<tbody ").count(), 1, "{html}");
    assert_eq!(html.matches("<tr ").count(), 5, "{html}");
    assert_eq!(html.matches("<td ").count(), 5, "{html}");
    let mut previous = 0;
    for index in 0..5 {
        let marker = format!("item-{index}");
        assert_eq!(html.matches(&marker).count(), 1, "{html}");
        let position = html.find(&marker).expect("row content");
        assert!(position > previous, "{html}");
        previous = position;
    }
}

#[test]
fn caller_checked_cell_does_not_enable_table_selection_semantics() {
    let html = render_element(rsx! {
        Table {
            columns: vec![TableColumn { key: "automation".into(), header: rsx! { "Automation" } }],
            data: TableData {
                rows: vec![TableDataRow {
                    id: "backup".into(),
                    cells: vec![rsx! {
                        input { r#type: "checkbox", checked: true, aria_label: "Select Nightly backup" }
                        "Nightly backup"
                    }],
                }],
                ..TableData::default()
            },
        }
    });
    let body = html.split_once("<tbody ").expect("generated body").1;
    assert_eq!(body.matches("<tr ").count(), 1, "{html}");
    assert_eq!(body.matches("<td ").count(), 1, "{html}");
    assert!(body.contains("type=\"checkbox\""), "{html}");
    assert!(body.contains("checked"), "{html}");
    assert!(
        body.contains("aria-label=\"Select Nightly backup\""),
        "{html}"
    );
    assert!(body.contains("Nightly backup"), "{html}");
    for absent in ["aria-selected", "data-selected", "astryx-table-selection"] {
        assert!(!html.contains(absent), "unexpected {absent}: {html}");
    }
}

#[test]
fn rich_email_links_and_role_badges_keep_their_native_column_positions() {
    // Exercise the existing positional rich-cell contract, not the absent
    // Table-owned renderCell/weighted-width API or full catalog appearance.
    let mut dom = VirtualDom::new(|| {
        let rows = [
            ("Alice Johnson", "alice@example.com", "Engineer", 30),
            ("Bob Smith", "bob@example.com", "Designer", 25),
            ("Charlie Brown", "charlie@example.com", "PM", 35),
            ("Diana Prince", "diana@example.com", "Engineer", 28),
            ("Eve Davis", "eve@example.com", "Designer", 32),
        ];
        rsx! {
            Table {
                columns: ["Name", "Email", "Role", "Age"].map(|label| TableColumn {
                    key: label.to_lowercase(), header: rsx! { "{label}" },
                }).to_vec(),
                data: TableData {
                    rows: rows.into_iter().enumerate().map(|(index, (name, email, role, age))| {
                        let variant = match role {
                            "Engineer" => BadgeVariant::BLUE,
                            "Designer" => BadgeVariant::PURPLE,
                            "PM" => BadgeVariant::GREEN,
                            _ => BadgeVariant::NEUTRAL,
                        };
                        TableDataRow {
                            id: index.to_string(),
                            cells: vec![
                                rsx! { "{name}" },
                                rsx! { Link { href: format!("mailto:{email}"), "{email}" } },
                                rsx! { Badge { label: role, variant } },
                                rsx! { "{age}" },
                            ],
                        }
                    }).collect(),
                    ..TableData::default()
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let body = html.split_once("<tbody ").expect("generated native body").1;
    let rows = body.split("<tr ").skip(1).collect::<Vec<_>>();
    assert_eq!(rows.len(), 5, "{html}");
    for (row, (name, email, role, tone, age)) in rows.iter().zip([
        (
            "Alice Johnson",
            "alice@example.com",
            "Engineer",
            "blue",
            "30",
        ),
        ("Bob Smith", "bob@example.com", "Designer", "purple", "25"),
        ("Charlie Brown", "charlie@example.com", "PM", "green", "35"),
        (
            "Diana Prince",
            "diana@example.com",
            "Engineer",
            "blue",
            "28",
        ),
        ("Eve Davis", "eve@example.com", "Designer", "purple", "32"),
    ]) {
        let cells = row.split("<td ").skip(1).collect::<Vec<_>>();
        assert_eq!(cells.len(), 4, "{row}");
        let cells = cells
            .iter()
            .map(|cell| cell.split_once("</td>").expect("cell end").0)
            .collect::<Vec<_>>();
        assert!(cells[0].contains(name), "{row}");
        assert_eq!(cells[1].matches("<a ").count(), 1, "{row}");
        assert!(
            cells[1].contains(&format!("href=\"mailto:{email}\"")),
            "{row}"
        );
        assert!(cells[1].contains(&format!(">{email}</")), "{row}");
        assert!(cells[2].contains("astryx-badge"), "{row}");
        assert!(
            cells[2].contains(&format!("data-variant=\"{tone}\"")),
            "{row}"
        );
        assert!(cells[2].contains(role), "{row}");
        assert!(cells[3].ends_with(&format!(">{age}")), "{row}");
        assert!(
            !cells[0].contains("<a ") && !cells[3].contains("astryx-badge"),
            "{row}"
        );
    }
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
