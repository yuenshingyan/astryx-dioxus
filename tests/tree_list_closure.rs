use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TreeList, TreeListDensity, TreeListItemData, TreeListVariant, TreeListWithOptions,
};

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
