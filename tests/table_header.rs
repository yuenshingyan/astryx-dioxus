use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableBody, TableCell, TableCellScope, TableColumn, TableData, TableDataRow, TableHeader,
    TableHeaderCell, TableRow, TableSharedData,
};

fn table_sections(html: &str) -> &str {
    html.split_once("<table ")
        .and_then(|(_, table)| table.split_once('>'))
        .and_then(|(_, sections)| sections.split_once("</table>"))
        .expect("native table")
        .0
}

fn column(key: &str, header: Element) -> TableColumn {
    TableColumn {
        key: key.into(),
        header,
    }
}

#[test]
fn native_header_keeps_rows_and_forwards_attributes() {
    let html = render_element(rsx! {
        table {
            TableHeader { id: "projects", class: "custom", style: "color:inherit", "data-testid": "header",
                tr { th { scope: "col", "Project" } }
            }
            tbody { tr { td { "Documentation" } } }
        }
    });
    for expected in [
        "class=\"astryx-table-header custom\"",
        "id=\"projects\"",
        "data-testid=\"header\"",
        "style=\"color:inherit\"",
        "<tr><th scope=\"col\">Project</th></tr></thead><tbody>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn children_mode_header_composes_caller_styles_on_one_native_section() {
    let html = render_element(rsx! {
        Table { label: "Projects",
            TableHeader {
                class: "project-header",
                style: "background-color:white",
                attributes: vec![
                    Attribute::new("class", "custom", None, false),
                    Attribute::new("style", "color:inherit", None, false),
                    Attribute::new("background-color", "silver", Some("style"), false),
                ],
                aria_describedby: "project-help",
                TableRow { TableHeaderCell { scope: TableCellScope::Column, "Project" } }
            }
            TableBody { TableRow { TableCell { "Documentation" } } }
        }
    });
    let (table, sections) = html
        .split_once("<table ")
        .expect("native table")
        .1
        .split_once('>')
        .expect("table opening tag");
    assert!(table.contains("aria-label=\"Projects\""), "{html}");
    let (header, rows) = sections
        .strip_prefix("<thead ")
        .expect("caller header directly inside table")
        .split_once('>')
        .expect("header opening tag");
    assert_eq!(header.matches("class=").count(), 1, "{header}");
    assert_eq!(header.matches("style=").count(), 1, "{header}");
    assert!(
        header.contains("class=\"astryx-table-header project-header custom\""),
        "{header}"
    );
    assert!(
        header.contains("style=\"background-color:white;color:inherit;background-color:silver\""),
        "{header}"
    );
    assert!(
        header.contains("aria-describedby=\"project-help\""),
        "{header}"
    );
    assert!(rows.starts_with(concat!(
        "<tr class=\"astryx-table-row\"><th class=\"astryx-table-header-cell\" scope=\"col\">Project</th></tr>",
        "</thead><tbody class=\"astryx-table-body\">"
    )), "{rows}");
}

#[test]
fn default_header_does_not_add_styles_or_roles() {
    let html = render_element(rsx! { TableHeader { tr { th { "Status" } } } });
    assert_eq!(
        html,
        "<thead class=\"astryx-table-header\"><tr><th>Status</th></tr></thead>"
    );
}

#[test]
fn data_mode_generates_one_native_header_row_in_column_order() {
    let html = render_element(rsx! {
        Table {
            columns: vec![column("status", rsx! { "Status" }), column("project", rsx! { strong { "Project" } })],
            data: TableData {
                header: None,
                rows: vec![TableDataRow { id: "docs".into(), cells: vec![rsx! { "In review" }, rsx! { "Documentation" }] }],
                body_modifier: None,
            },
        }
    });
    assert_eq!(
        table_sections(&html),
        concat!(
            "<thead class=\"astryx-table-header\"><tr class=\"astryx-table-row\">",
            "<th class=\"astryx-table-header-cell\" scope=\"col\" data-column-key=\"status\">Status</th>",
            "<th class=\"astryx-table-header-cell\" scope=\"col\" data-column-key=\"project\"><strong>Project</strong></th>",
            "</tr></thead><tbody class=\"astryx-table-body\"><tr class=\"astryx-table-row\">",
            "<td class=\"astryx-table-cell\">In review</td><td class=\"astryx-table-cell\">Documentation</td>",
            "</tr></tbody>",
        ),
    );
}

#[test]
fn generates_a_header_even_without_body_rows_in_both_data_modes() {
    let columns = vec![column("project", rsx! { "Project" })];
    for html in [
        render_element(rsx! { Table { columns: columns.clone(), data: TableData::default() } }),
        render_element(rsx! { Table { columns, shared_data: TableSharedData::default() } }),
    ] {
        assert_eq!(
            table_sections(&html),
            concat!(
                "<thead class=\"astryx-table-header\"><tr class=\"astryx-table-row\">",
                "<th class=\"astryx-table-header-cell\" scope=\"col\" data-column-key=\"project\">Project</th>",
                "</tr></thead><tbody class=\"astryx-table-body\"></tbody>",
            ),
        );
    }
}

#[test]
fn columns_do_not_replace_an_explicit_header_or_enter_children_mode() {
    let columns = vec![column("project", rsx! { "Generated" })];
    let caller_header = rsx! { TableHeader { TableRow { TableHeaderCell { "Caller" } } } };
    for html in [
        render_element(rsx! {
            Table {
                columns: columns.clone(),
                data: TableData { header: Some(caller_header.clone()), ..TableData::default() },
            }
        }),
        render_element(rsx! { Table { columns, {caller_header} } }),
    ] {
        let sections = table_sections(&html);
        assert_eq!(sections.matches("<thead ").count(), 1, "{sections}");
        assert!(sections.contains(">Caller</th>"), "{sections}");
        assert!(!sections.contains("Generated"), "{sections}");
    }
}

#[test]
fn unkeyed_and_repeated_columns_still_render_without_reusing_plugin_keys() {
    let html = render_element(rsx! {
        Table {
            data: TableData::default(),
            columns: vec![
                column("project", rsx! { "First" }),
                column("project", rsx! { "Second" }),
                column(" ", rsx! { "Third" }),
            ],
        }
    });
    let sections = table_sections(&html);
    assert_eq!(
        sections.matches("data-column-key=").count(),
        1,
        "{sections}"
    );
    assert!(
        sections.contains("data-column-key=\"project\">First</th>"),
        "{sections}"
    );
    assert!(sections.contains("scope=\"col\">Second</th>"), "{sections}");
    assert!(sections.contains("scope=\"col\">Third</th>"), "{sections}");
}
