use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableBody, TableCell, TableDividers, TableFooter, TableHeader, TableRow,
};

#[test]
fn default_row_adds_only_its_theme_target() {
    let html = render_element(rsx! { TableRow { td { "Review" } } });
    assert_eq!(html, "<tr class=\"astryx-table-row\"><td>Review</td></tr>");
}

#[test]
fn row_preserves_its_section_and_forwards_attributes() {
    let html = render_element(rsx! {
        table {
            TableBody {
                TableRow { id: "review", class: "custom", style: "color:inherit", "data-testid": "row",
                    TableCell { "Review" }
                }
            }
        }
    });
    for expected in [
        "<tbody class=\"astryx-table-body\"><tr ",
        "class=\"astryx-table-row custom\"",
        "id=\"review\"",
        "style=\"color:inherit\"",
        "data-testid=\"row\"",
        "<td class=\"astryx-table-cell\">Review</td></tr></tbody>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn table_appearance_does_not_change_native_row_markup() {
    for (dividers, mode) in [
        (TableDividers::Rows, "rows"),
        (TableDividers::Columns, "columns"),
        (TableDividers::Grid, "grid"),
        (TableDividers::None, "none"),
    ] {
        for is_striped in [false, true] {
            for has_hover in [false, true] {
                let html = render_element(rsx! {
                    Table { is_striped, has_hover, dividers,
                        TableHeader { TableRow { th { scope: "col", "Hours" } } }
                        TableBody { TableRow { TableCell { "8" } } }
                        TableFooter { TableRow { th { scope: "row", "Total: 8" } } }
                    }
                });
                let (attributes, content) = html
                    .split_once("<table ")
                    .and_then(|(_, table)| table.split_once('>'))
                    .expect("native table");
                assert!(attributes.contains(&format!("data-dividers=\"{mode}\"")));
                for (attribute, is_enabled) in
                    [("data-striped", is_striped), ("data-hover", has_hover)]
                {
                    if is_enabled {
                        assert!(attributes.contains(&format!("{attribute}=\"true\"")));
                    } else {
                        assert!(!attributes.contains(attribute));
                    }
                }
                assert_eq!(
                    content.split_once("</table>").expect("table end tag").0,
                    concat!(
                        "<thead class=\"astryx-table-header\"><tr class=\"astryx-table-row\">",
                        "<th scope=\"col\">Hours</th></tr></thead>",
                        "<tbody class=\"astryx-table-body\"><tr class=\"astryx-table-row\">",
                        "<td class=\"astryx-table-cell\">8</td></tr></tbody>",
                        "<tfoot class=\"astryx-table-footer\"><tr class=\"astryx-table-row\">",
                        "<th scope=\"row\">Total: 8</th></tr></tfoot>",
                    ),
                );
            }
        }
    }
}
