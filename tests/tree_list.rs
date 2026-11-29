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

fn blocked_destinations() -> Element {
    rsx! {
        TreeListWithOptions {
            label: "Blocked destinations",
            items: vec![
                TreeListItemData { is_disabled: true, ..TreeListItemData::new("disabled", "Disabled destination") },
                TreeListItemData::new("unsafe", "Unsafe destination"),
            ],
            row_options: HashMap::from([
                (vec!["disabled".into()], TreeListRowOptions { href: Some("/disabled".into()), ..Default::default() }),
                (vec!["unsafe".into()], TreeListRowOptions { href: Some("javascript:alert(1)".into()), ..Default::default() }),
            ]),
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
}
