use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Table, TableBody, TableCell, TableData, TableDataRow, TableRow};

#[test]
fn native_body_keeps_rows_and_forwards_attributes() {
    let html = render_element(rsx! {
        table {
            TableBody { id: "projects", class: "custom", style: "color:inherit", "data-testid": "body",
                tr { th { scope: "row", "Review" } td { "4" } }
            }
            TableBody { tr { td { "Other" } } }
        }
    });
    for expected in [
        "class=\"astryx-table-body custom\"",
        "id=\"projects\"",
        "style=\"color:inherit\"",
        "data-testid=\"body\"",
        "<tr><th scope=\"row\">Review</th><td>4</td></tr></tbody><tbody class=\"astryx-table-body\"><tr><td>Other</td></tr></tbody>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[test]
fn caller_styles_compose_on_one_native_body() {
    let html = render_element(rsx! {
        Table {
            TableBody {
                class: "projects",
                style: "background-color:white",
                attributes: vec![
                    Attribute::new("class", "custom", None, false),
                    Attribute::new("style", "color:inherit", None, false),
                    Attribute::new("background-color", "silver", Some("style"), false),
                ],
                TableRow { TableCell { "Documentation" } }
            }
        }
    });
    let (body, contents) = html
        .split_once("<tbody ")
        .and_then(|(_, body)| body.split_once('>'))
        .expect("native body opening tag");
    assert_eq!(body.matches("class=").count(), 1, "{body}");
    assert_eq!(body.matches("style=").count(), 1, "{body}");
    assert!(
        body.contains("class=\"astryx-table-body projects custom\""),
        "{body}"
    );
    assert!(
        body.contains("style=\"background-color:white;color:inherit;background-color:silver\""),
        "{body}"
    );
    assert!(contents.starts_with(concat!(
        "<tr class=\"astryx-table-row\"><td class=\"astryx-table-cell\">Documentation</td></tr>",
        "</tbody></table>",
    )), "{contents}");
}

#[test]
fn table_emits_an_explicit_body_in_both_composition_modes() {
    let children = render_element(rsx! {
        Table {
            TableBody {
                TableRow { TableCell { "Documentation" } }
                TableRow { TableCell { "Review" } }
            }
        }
    });
    let data = render_element(rsx! {
        Table {
            data: TableData {
                rows: vec![
                    TableDataRow { id: "docs".into(), cells: vec![rsx! { "Documentation" }] },
                    TableDataRow { id: "review".into(), cells: vec![rsx! { "Review" }] },
                ],
                ..TableData::default()
            },
        }
    });
    for html in [children, data] {
        let contents = html
            .split_once("<table ")
            .and_then(|(_, table)| table.split_once('>'))
            .and_then(|(_, table)| table.split_once("</table>"))
            .expect("native table")
            .0;
        assert_eq!(
            contents,
            concat!(
                "<tbody class=\"astryx-table-body\">",
                "<tr class=\"astryx-table-row\"><td class=\"astryx-table-cell\">Documentation</td></tr>",
                "<tr class=\"astryx-table-row\"><td class=\"astryx-table-cell\">Review</td></tr>",
                "</tbody>",
            )
        );
    }
}

#[test]
fn default_body_does_not_add_styles_or_roles() {
    let html = render_element(rsx! { TableBody { tr { td { "Review" } } } });
    assert_eq!(
        html,
        "<tbody class=\"astryx-table-body\"><tr><td>Review</td></tr></tbody>"
    );
}
