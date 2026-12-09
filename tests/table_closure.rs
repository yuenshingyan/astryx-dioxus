use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Avatar, Badge, Link, StatusDot, StatusDotVariant, Table, TableColumn, TableData, TableDataRow,
};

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
