use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableBody, TableCell, TableCellScope, TableHeader, TableHeaderCell, TableRow,
};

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
