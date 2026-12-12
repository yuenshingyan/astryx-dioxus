use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Table, TableBody, TableData, TableDataRow, TableFooter, TableHeader};

#[test]
fn children_mode_keeps_the_native_footer_after_the_body_and_forwards_attributes() {
    let html = render_element(rsx! {
        Table {
            TableBody { tr { td { "8" } } }
            TableFooter { id: "summary", class: "custom", style: "color:inherit", "data-testid": "footer",
                tr { th { scope: "row", "Total" } td { "8" } }
            }
        }
    });
    for expected in [
        "</tbody><tfoot",
        "class=\"astryx-table-footer custom\"",
        "id=\"summary\"",
        "data-testid=\"footer\"",
        "style=\"color:inherit\"",
        "<tr><th scope=\"row\">Total</th><td>8</td></tr></tfoot></table>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn caller_styles_compose_on_one_native_footer() {
    let html = render_element(rsx! {
        Table {
            TableFooter {
                class: "summary",
                style: "background-color:white",
                attributes: vec![
                    Attribute::new("class", "custom", None, false),
                    Attribute::new("style", "color:inherit", None, false),
                    Attribute::new("background-color", "silver", Some("style"), false),
                ],
                tr { th { scope: "row", "Total" } td { "8" } }
            }
        }
    });
    let (footer, contents) = html
        .split_once("<tfoot ")
        .and_then(|(_, footer)| footer.split_once('>'))
        .expect("native footer opening tag");
    assert_eq!(footer.matches("class=").count(), 1, "{footer}");
    assert_eq!(footer.matches("style=").count(), 1, "{footer}");
    assert!(
        footer.contains("class=\"astryx-table-footer summary custom\""),
        "{footer}"
    );
    assert!(
        footer.contains("style=\"background-color:white;color:inherit;background-color:silver\""),
        "{footer}"
    );
    assert!(
        contents.starts_with("<tr><th scope=\"row\">Total</th><td>8</td></tr></tfoot></table>"),
        "{contents}"
    );
}

#[test]
fn data_mode_renders_header_and_body_without_a_footer_even_with_footer_children() {
    let html = render_element(rsx! {
        Table {
            data: TableData {
                header: Some(rsx! { TableHeader { tr { th { scope: "col", "Hours" } } } }),
                rows: vec![TableDataRow { id: "docs".into(), cells: vec![rsx! { "8" }] }],
                ..TableData::default()
            },
            TableFooter { tr { td { "Not rendered in data mode" } } }
        }
    });
    let sections = html
        .split_once("<table ")
        .and_then(|(_, table)| table.split_once('>'))
        .and_then(|(_, table)| table.split_once("</table>"))
        .expect("native table")
        .0;
    assert_eq!(
        sections,
        concat!(
            "<thead class=\"astryx-table-header\"><tr><th scope=\"col\">Hours</th></tr></thead>",
            "<tbody class=\"astryx-table-body\">",
            "<tr class=\"astryx-table-row\"><td class=\"astryx-table-cell\">8</td></tr>",
            "</tbody>",
        ),
    );
}

#[test]
fn default_footer_does_not_add_styles_or_roles() {
    let html = render_element(rsx! { TableFooter { tr { td { "Total" } } } });
    assert_eq!(
        html,
        "<tfoot class=\"astryx-table-footer\"><tr><td>Total</td></tr></tfoot>"
    );
}
