use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TreeList, TreeListDensity, TreeListItemData, TreeListRowOptions, TreeListRowStyle,
    TreeListVariant, TreeListWithOptions,
};

#[path = "../examples/showcase/tree_list_catalog.rs"]
mod catalog;
#[path = "../examples/showcase/tree_list.rs"]
mod showcase;

use catalog::TreeListCatalogExamples;
use showcase::TreeListExamples;

#[test]
fn renders_the_project_files_showcase() {
    let mut dom = VirtualDom::new(TreeListExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("<h2>Tree List</h2>"));
    assert!(html.contains("role=\"tree\" aria-label=\"Project files\""));
    for label in [
        "src",
        "components",
        "App.tsx",
        "public",
        "package.json",
        "README.md",
    ] {
        assert!(html.contains(&format!("role=\"treeitem\" aria-label=\"{label}\"")));
    }
}

#[test]
fn renders_the_named_catalog_patterns() {
    let mut dom = VirtualDom::new(TreeListCatalogExamples);
    dom.rebuild_in_place();
    let html = render(&dom);

    for title in [
        "TreeList — Interactive Settings",
        "TreeList — File Tree With Icons",
        "TreeList — Mailbox Tree",
        "TreeList — Navigation Tree",
        "Tree List — Variants",
    ] {
        assert!(html.contains(&format!("<h3>{title}</h3>")));
    }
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

fn mixed_items() -> Vec<TreeListItemData> {
    vec![
        TreeListItemData {
            children: vec![TreeListItemData::new("leaf", "Nested leaf")],
            ..TreeListItemData::new("branch", "Branch")
        },
        TreeListItemData::new("leaf", "Root leaf"),
    ]
}

fn density_and_guides() -> Element {
    rsx! {
        TreeListWithOptions { label: "Default", items: mixed_items() }
        TreeListWithOptions { label: "Compact", items: mixed_items(), density: TreeListDensity::Compact }
        TreeListWithOptions {
            label: "Spacious",
            items: mixed_items(),
            density: TreeListDensity::Spacious,
            variant: TreeListVariant::NoGuides,
        }
    }
}

#[test]
fn density_is_independent_of_guides() {
    let mut dom = VirtualDom::new(density_and_guides);
    dom.rebuild_in_place();
    let html = render(&dom);
    for (label, density, group_class) in [
        ("Default", "balanced", "astryx-tree-list__group"),
        ("Compact", "compact", "astryx-tree-list__group"),
        (
            "Spacious",
            "spacious",
            "astryx-tree-list__group astryx-tree-list__group--no-guides",
        ),
    ] {
        let tree = html
            .split_once(&format!(
                "aria-label=\"{label}\" data-density=\"{density}\""
            ))
            .expect("tree with its density")
            .1
            .split("role=\"tree\"")
            .next()
            .expect("tree markup");
        assert!(tree.contains(&format!("class=\"{group_class}\" role=\"group\" hidden")));
        assert!(tree.contains("aria-expanded=\"false\""));
        assert_eq!(tree.matches("astryx-tree-list__marker").count(), 3);
        assert_eq!(tree.matches("<svg").count(), 1);
    }
}

fn styled_and_flat() -> Element {
    rsx! {
        TreeListWithOptions {
            label: "Styled",
            items: mixed_items(),
            row_options: HashMap::from([(vec!["leaf".into()], TreeListRowOptions {
                href: Some("#root-leaf".into()), ..Default::default()
            })]),
            row_styles: HashMap::from([
                (vec!["branch".into(), "leaf".into()], TreeListRowStyle {
                    class: "nested-style".into(), style: Some("letter-spacing: 1px".into()),
                }),
                (vec!["leaf".into()], TreeListRowStyle {
                    class: "root-style".into(), style: Some("letter-spacing: 2px".into()),
                }),
            ]),
        }
        TreeList { label: "Flat", items: vec![TreeListItemData::new("leaf", "Flat leaf")] }
    }
}

#[test]
fn row_styles_target_the_painted_surface_and_flat_rows_have_no_marker() {
    let mut dom = VirtualDom::new(styled_and_flat);
    dom.rebuild_in_place();
    let html = render(&dom);
    let (styled, flat) = html.split_once("aria-label=\"Flat\"").expect("flat tree");
    assert!(styled.contains(
        "<div class=\"astryx-tree-list__row nested-style\" style=\"letter-spacing: 1px\""
    ));
    let anchor = styled.split_once("<a ").expect("root leaf link").1;
    assert!(
        anchor.contains("class=\"astryx-tree-list__row astryx-tree-list__destination root-style\"")
    );
    assert!(anchor.contains("style=\"letter-spacing: 2px\""));
    assert!(!flat.contains("astryx-tree-list__marker"));
    assert!(!flat.contains("aria-expanded"));
    assert!(!flat.contains("role=\"group\""));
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
