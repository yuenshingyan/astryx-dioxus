use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{TreeListItemData, TreeListRowOptions, TreeListWithOptions};

#[path = "../examples/showcase/tree_list_catalog.rs"]
mod catalog;

use catalog::TreeListCatalogExamples;

#[test]
fn renders_the_missing_catalog_patterns() {
    let mut dom = VirtualDom::new(TreeListCatalogExamples);
    dom.rebuild_in_place();
    let html = render(&dom);

    assert!(html.contains("aria-label=\"Interactive settings\""));
    let documentation = html
        .split_once("<a ")
        .expect("documentation anchor")
        .1
        .split_once("</a>")
        .expect("closing anchor")
        .0;
    assert!(documentation.contains("href=\"#tree-list-documentation\""));
    assert!(documentation.contains("tabindex=-1"), "{documentation}");
    assert!(documentation.contains("aria-label=\"Documentation\""));
    assert!(documentation.contains("astryx-tree-list__end"));
    assert!(html.contains("id=\"tree-list-documentation\""));
    assert_eq!(html.matches("astryx-tree-list__start").count(), 5);
    assert_eq!(html.matches("astryx-tree-list__end").count(), 4);
    assert!(html.contains("aria-label=\"Mailbox tree\""));
    assert!(html.contains("astryx-badge"));
    assert!(html.contains("aria-label=\"About\" aria-selected=\"true\""));
    assert!(html.contains("aria-label=\"lineGuides (default)\""));
    assert!(html.contains("aria-label=\"noGuides\""));
    assert_eq!(
        html.matches("astryx-tree-list__group--no-guides").count(),
        2
    );
}

#[test]
fn header_names_the_tree_and_descriptions_leave_row_names_intact() {
    let mut dom = VirtualDom::new(TreeListCatalogExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let header_id = html
        .split_once("class=\"astryx-tree-list__header\"")
        .expect("tree header")
        .0
        .rsplit_once("id=\"")
        .expect("header ID")
        .1
        .split('"')
        .next()
        .expect("header ID value");
    assert!(html.contains("<h4>Resource library</h4></div><div"));
    assert!(html.contains(&format!("role=\"tree\" aria-labelledby=\"{header_id}\"")));
    assert!(!html.contains("aria-label=\"Resources\""));

    for (label, description) in [
        ("Documents", "Shared with the team"),
        ("Budget", "Updated yesterday"),
        ("Report", "Opens the report"),
        ("Export", "Selects the export row"),
    ] {
        let id = html
            .split_once(&format!(
                "role=\"treeitem\" aria-label=\"{label}\" aria-selected=\"false\" aria-describedby=\""
            ))
            .expect("separately named and described treeitem")
            .1
            .split('"')
            .next()
            .expect("description ID value");
        assert!(html.contains(&format!(
            "<span>{label}</span><span id=\"{id}\" class=\"astryx-tree-list__description\">{description}</span>"
        )));
        if label == "Report" {
            assert!(html.contains(&format!(
                "tabindex=-1 aria-label=\"Report\" aria-describedby=\"{id}\""
            )));
            assert_eq!(
                html.matches(&format!("aria-describedby=\"{id}\"")).count(),
                2
            );
        }
    }
}

fn blocked_destinations() -> Element {
    let empty = "";
    rsx! {
        TreeListWithOptions {
            label: "Blocked destinations",
            header: rsx! { "{empty}" },
            items: vec![
                TreeListItemData { is_disabled: true, ..TreeListItemData::new("disabled", "Disabled destination") },
                TreeListItemData::new("unsafe", "Unsafe destination"),
            ],
            row_options: HashMap::from([
                (vec!["disabled".into()], TreeListRowOptions { href: Some("/disabled".into()), ..Default::default() }),
                (vec!["unsafe".into()], TreeListRowOptions { href: Some("javascript:alert(1)".into()), ..Default::default() }),
            ]),
            row_descriptions: HashMap::from([(vec!["disabled".into()], String::new())]),
        }
    }
}

#[test]
fn disabled_and_unsafe_destinations_have_no_href() {
    let mut dom = VirtualDom::new(blocked_destinations);
    dom.rebuild_in_place();
    let html = render(&dom);

    assert_eq!(
        html.matches("role=\"link\" aria-disabled=\"true\"").count(),
        2
    );
    assert!(!html.contains("href="));
    assert!(html.contains("role=\"tree\" aria-label=\"Blocked destinations\""));
    assert!(!html.contains("aria-labelledby"));
    assert!(!html.contains("astryx-tree-list__header"));
    assert_eq!(html.matches("aria-describedby=").count(), 2);
    assert!(html.contains("class=\"astryx-tree-list__description\"></span>"));
}
