use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableBody, TableCell, TableCellScope, TableDensity, TableDividers, TableRow,
};

#[test]
fn standalone_cell_adds_only_its_theme_target() {
    let html = render_element(rsx! { TableCell { "Hours" } });
    assert_eq!(html, "<td class=\"astryx-table-cell\">Hours</td>");
}

#[test]
fn table_owns_appearance_without_changing_rich_cell_content() {
    for (density, density_name) in [
        (TableDensity::Compact, "compact"),
        (TableDensity::Balanced, "balanced"),
        (TableDensity::Spacious, "spacious"),
    ] {
        for (dividers, divider_name) in [
            (TableDividers::Rows, "rows"),
            (TableDividers::Columns, "columns"),
            (TableDividers::Grid, "grid"),
            (TableDividers::None, "none"),
        ] {
            let html = render_element(rsx! {
                Table { density, dividers,
                    TableBody {
                        TableRow {
                            TableCell {
                                strong { "Hours" }
                                button { r#type: "button", "Edit" }
                            }
                        }
                    }
                }
            });
            let (_, table) = html.split_once("<table ").expect("native table");
            let (table_attrs, sections) = table.split_once('>').expect("table opening tag");
            assert!(table_attrs.contains(&format!("data-density=\"{density_name}\"")));
            assert!(table_attrs.contains(&format!("data-dividers=\"{divider_name}\"")));
            let (_, cell) = sections.split_once("<td ").expect("native data cell");
            let (cell_attrs, content) = cell.split_once('>').expect("cell opening tag");
            assert!(cell_attrs.contains("class=\"astryx-table-cell\""), "{html}");
            for attr in ["role=", "tabindex=", "data-dividers="] {
                assert!(!cell_attrs.contains(attr), "unexpected {attr}: {html}");
            }
            assert!(
                content.starts_with(
                    "<strong>Hours</strong><button type=\"button\">Edit</button></td></tr></tbody>"
                ),
                "{html}"
            );
        }
    }
}

#[test]
fn cell_forwards_native_relationships_and_caller_attributes() {
    let html = render_element(rsx! {
        TableCell { id: "hours", class: "custom", style: "color:inherit", headers: "project hours-column",
            scope: TableCellScope::ColumnGroup, colspan: 2, rowspan: 3, "data-testid": "hours-cell", "12" }
    });
    for expected in [
        "id=\"hours\"",
        "class=\"astryx-table-cell custom\"",
        "style=\"color:inherit\"",
        "headers=\"project hours-column\"",
        "scope=\"colgroup\"",
        "colspan=2 ",
        "rowspan=3 ",
        "data-testid=\"hours-cell\"",
        ">12</td>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
