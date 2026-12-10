use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TreeList, TreeListDensity, TreeListItemData, TreeListVariant, TreeListWithOptions,
};

#[path = "../examples/showcase/tree_list_catalog.rs"]
mod catalog;
#[path = "../examples/showcase/tree_list.rs"]
mod showcase;

use catalog::TreeListCatalogExamples;
use showcase::TreeListExamples;

fn attribute<'a>(markup: &'a str, name: &str) -> Option<&'a str> {
    markup
        .split_once(&format!("{name}=\""))
        .and_then(|(_, rest)| rest.split_once('"').map(|(value, _)| value))
}

#[test]
fn pinned_showcase_recipes_keep_row_order_depth_disclosure_and_icon_slots() {
    let mut project = VirtualDom::new(TreeListExamples);
    project.rebuild_in_place();
    let project_html = render(&project);
    assert!(project_html.contains("<h2>Tree List</h2>"));

    let mut catalog = VirtualDom::new(TreeListCatalogExamples);
    catalog.rebuild_in_place();
    let catalog_html = render(&catalog);
    for title in [
        "TreeList — File Tree With Icons",
        "TreeList — Interactive Settings",
    ] {
        assert!(catalog_html.contains(&format!("<h3>{title}</h3>")));
    }

    // These are anatomy contracts against the pinned templates, not pixel comparisons.
    for (html, name, expected, start_slots, end_slots) in [
        (
            project_html.as_str(),
            "Project files",
            vec![
                ("src", "1", Some("true")),
                ("components", "2", Some("false")),
                ("Button.tsx", "3", None),
                ("Card.tsx", "3", None),
                ("List.tsx", "3", None),
                ("App.tsx", "2", None),
                ("index.tsx", "2", None),
                ("public", "1", Some("false")),
                ("favicon.ico", "2", None),
                ("index.html", "2", None),
                ("package.json", "1", None),
                ("README.md", "1", None),
            ],
            0,
            0,
        ),
        (
            catalog_html.as_str(),
            "File tree with icons",
            vec![
                ("src", "1", Some("true")),
                ("App.tsx", "2", None),
                ("index.tsx", "2", None),
                ("package.json", "1", None),
            ],
            4,
            0,
        ),
        (
            catalog_html.as_str(),
            "Interactive settings",
            vec![
                ("Settings", "1", Some("true")),
                ("General", "2", None),
                ("Advanced", "2", None),
                ("Documentation", "1", None),
            ],
            1,
            1,
        ),
    ] {
        let tree = html
            .split_once(&format!("role=\"tree\" aria-label=\"{name}\""))
            .expect("named recipe tree")
            .1
            .split("role=\"tree\"")
            .next()
            .expect("tree content");
        // SSR nesting is structural; the mounted focus controller adds aria-level.
        let mut div_groups = Vec::new();
        let mut depth = 1;
        let mut rows = Vec::new();
        for tag in tree
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        {
            if tag.starts_with("div ") {
                if attribute(tag, "role") == Some("treeitem") {
                    rows.push((
                        attribute(tag, "aria-label").expect("row name"),
                        depth.to_string(),
                        attribute(tag, "aria-expanded"),
                    ));
                }
                let is_group = attribute(tag, "role") == Some("group");
                div_groups.push(is_group);
                if is_group {
                    depth += 1;
                }
            } else if tag == "/div" && div_groups.pop() == Some(true) {
                depth -= 1;
            }
        }
        assert_eq!(rows.len(), expected.len(), "{name}");
        for ((label, depth, expansion), expected) in rows.iter().zip(expected) {
            assert_eq!((*label, depth.as_str(), *expansion), expected, "{name}");
        }
        assert_eq!(tree.matches("astryx-tree-list__start").count(), start_slots);
        assert_eq!(tree.matches("astryx-tree-list__end").count(), end_slots);
        assert_eq!(
            tree.matches("role=\"group\" hidden").count(),
            if name == "Project files" { 2 } else { 0 },
            "{name} initial disclosure"
        );
        if name == "Interactive settings" {
            assert!(tree.contains("href=\"#tree-list-documentation\""));
        }
    }
}

#[test]
fn mailbox_badges_navigation_selection_and_variant_recipes_match_the_pin() {
    let mut dom = VirtualDom::new(TreeListCatalogExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for (name, expected, selected) in [
        (
            "Mailbox tree",
            vec![
                ("Inbox", Some("true"), Some("3")),
                ("Unread", None, Some("3")),
                ("Starred", None, None),
                ("Sent", None, None),
                ("Drafts", None, Some("1")),
            ],
            None,
        ),
        (
            "Navigation tree",
            vec![
                ("Navigation", Some("true"), None),
                ("Home", None, None),
                ("About", None, None),
                ("Contact", None, None),
            ],
            Some("About"),
        ),
    ] {
        let tree = html
            .split_once(&format!("role=\"tree\" aria-label=\"{name}\""))
            .expect("named recipe")
            .1
            .split("role=\"tree\"")
            .next()
            .expect("recipe content");
        let rows: Vec<_> = tree.split("role=\"treeitem\"").skip(1).collect();
        assert_eq!(rows.len(), expected.len(), "{name} row count");
        for (row, (label, expanded, badge)) in rows.iter().zip(expected) {
            assert_eq!(attribute(row, "aria-label"), Some(label));
            assert_eq!(attribute(row, "aria-expanded"), expanded);
            assert_eq!(
                attribute(row, "aria-selected"),
                Some(if selected == Some(label) {
                    "true"
                } else {
                    "false"
                })
            );
            assert_eq!(
                row.matches("astryx-tree-list__end").count(),
                usize::from(badge.is_some())
            );
            if let Some(count) = badge {
                assert!(row.contains("astryx-badge"), "{label} badge component");
                assert!(
                    row.contains(&format!(">{count}</span>")),
                    "{label} exact unread count"
                );
            } else {
                assert!(!row.contains("astryx-badge"), "{label} has no unread badge");
            }
        }
    }

    let mut variants = Vec::new();
    for name in ["lineGuides (default)", "noGuides"] {
        let tree = html
            .split_once(&format!("role=\"tree\" aria-label=\"{name}\""))
            .expect("variant recipe")
            .1
            .split("role=\"tree\"")
            .next()
            .expect("variant content");
        let rows: Vec<_> = tree
            .split("role=\"treeitem\"")
            .skip(1)
            .map(|row| attribute(row, "aria-label").expect("variant row label"))
            .collect();
        assert_eq!(
            rows,
            [
                "src",
                "components",
                "Button.tsx",
                "Card.tsx",
                "App.tsx",
                "README.md"
            ]
        );
        assert_eq!(tree.matches("aria-expanded=\"true\"").count(), 2);
        assert!(!tree.contains("role=\"group\" hidden"));
        assert_eq!(
            tree.matches("astryx-tree-list__group--no-guides").count(),
            if name == "noGuides" { 2 } else { 0 }
        );
        variants.push(rows);
    }
    assert_eq!(
        variants[0], variants[1],
        "guide choice does not change recipe content"
    );
}

fn hierarchy() -> Vec<TreeListItemData> {
    vec![
        TreeListItemData {
            is_expanded: true,
            children: vec![TreeListItemData {
                children: vec![TreeListItemData::new("leaf", "Deep leaf")],
                ..TreeListItemData::new("branch", "Closed nested branch")
            }],
            ..TreeListItemData::new("branch", "Open root branch")
        },
        TreeListItemData::new("leaf", "Root leaf"),
    ]
}

fn density_matrix() -> Element {
    rsx! {
        for (density_name, density) in [
            ("compact", TreeListDensity::Compact),
            ("balanced", TreeListDensity::Balanced),
            ("spacious", TreeListDensity::Spacious),
        ] {
            for (variant_name, variant) in [
                ("line", TreeListVariant::LineGuides),
                ("none", TreeListVariant::NoGuides),
            ] {
                TreeListWithOptions {
                    label: format!("{density_name}-{variant_name}"),
                    items: hierarchy(),
                    density,
                    variant,
                }
            }
        }
    }
}

#[test]
fn all_six_density_guide_combinations_preserve_recursive_anatomy() {
    let mut dom = VirtualDom::new(density_matrix);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("role=\"tree\"").count(), 6);
    for density in ["compact", "balanced", "spacious"] {
        for variant in ["line", "none"] {
            let tree = html
                .split_once(&format!("aria-label=\"{density}-{variant}\""))
                .expect("density and variant combination")
                .1
                .split("role=\"tree\"")
                .next()
                .expect("tree markup");
            assert!(tree.contains(&format!("data-density=\"{density}\"")));
            assert_eq!(tree.matches("role=\"treeitem\"").count(), 4);
            assert_eq!(tree.matches("role=\"group\"").count(), 2);
            assert_eq!(tree.matches("aria-expanded=\"true\"").count(), 1);
            assert_eq!(tree.matches("aria-expanded=\"false\"").count(), 1);
            assert_eq!(tree.matches("role=\"group\" hidden").count(), 1);
            assert_eq!(tree.matches("astryx-tree-list__marker").count(), 4);
            assert_eq!(tree.matches("<svg").count(), 2);
            assert_eq!(
                tree.matches("astryx-tree-list__group--no-guides").count(),
                if variant == "none" { 2 } else { 0 }
            );
            assert!(tree.contains("aria-label=\"Deep leaf\""));
        }
    }
}

fn flat_tree() -> Element {
    rsx! {
        TreeList {
            label: "Wholly flat",
            items: vec![
                TreeListItemData::new("first", "First leaf"),
                // Expansion is meaningful only when children exist.
                TreeListItemData {
                    is_expanded: true,
                    ..TreeListItemData::new("second", "Second leaf")
                },
            ],
        }
    }
}

#[test]
fn flat_tree_ignores_leaf_expansion_and_uses_balanced_defaults() {
    let mut dom = VirtualDom::new(flat_tree);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Wholly flat\" data-density=\"balanced\""));
    assert_eq!(html.matches("role=\"treeitem\"").count(), 2);
    assert!(!html.contains("aria-expanded"));
    assert!(!html.contains("role=\"group\""));
    assert!(!html.contains("astryx-tree-list__marker"));
    assert!(!html.contains("<svg"));
}
