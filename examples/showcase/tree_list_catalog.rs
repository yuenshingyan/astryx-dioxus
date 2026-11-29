// Adapted from Meta Astryx, revision 476a3153417dbf75c565f7df05b0784e94ddd59e.
use std::collections::HashMap;

use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, Icon, IconSize, SpacingStep, Stack, StackAlignment, StackDirection, StackWrap, Text,
    TextColor, TextType, TextWeight, TreeList, TreeListItemData, TreeListRowOptions,
    TreeListVariant, TreeListWithOptions,
};

fn row_path(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).into()).collect()
}

fn branch(id: &str, label: &str, children: Vec<TreeListItemData>) -> TreeListItemData {
    TreeListItemData {
        is_expanded: true,
        children,
        ..TreeListItemData::new(id, label)
    }
}

fn action(
    id: &'static str,
    label: &str,
    current: &str,
    mut selection: Signal<&'static str>,
) -> TreeListItemData {
    TreeListItemData {
        is_selected: current == id,
        onclick: Some(Callback::new(move |_| selection.set(id))),
        ..TreeListItemData::new(id, label)
    }
}

fn outline_icon(d: &str) -> Element {
    rsx! {
        Icon { size: IconSize::Small, icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                path { d: "{d}", stroke_linecap: "round", stroke_linejoin: "round" }
            }
        } }
    }
}

#[component]
fn InteractiveSettings() -> Element {
    let selection = use_signal(|| "");
    let current = selection();
    let items = vec![
        branch(
            "settings",
            "Settings",
            vec![
                action("general", "General", current, selection),
                action("advanced", "Advanced", current, selection),
            ],
        ),
        TreeListItemData::new("docs", "Documentation"),
    ];
    let row_options = HashMap::from([
        (
            row_path(&["settings"]),
            TreeListRowOptions {
                start_content: Some(outline_icon(
                    "M10 3h4l1 3 3-1 2 3-2 3 2 3-2 3-3-1-1 3h-4l-1-3-3 1-2-3 2-3-2-3 2-3 3 1 1-3Zm5 8a3 3 0 1 0-6 0 3 3 0 0 0 6 0Z",
                )),
                ..Default::default()
            },
        ),
        (
            row_path(&["docs"]),
            TreeListRowOptions {
                href: Some("#tree-list-documentation".into()),
                end_content: Some(outline_icon("m9 6 6 6-6 6")),
                ..Default::default()
            },
        ),
    ]);
    rsx! {
        TreeListWithOptions { label: "Interactive settings", items, row_options }
        p { id: "tree-list-documentation", "Documentation: use the arrow keys to move through the tree and Enter to activate a row." }
    }
}

#[component]
fn FileTreeWithIcons() -> Element {
    let selection = use_signal(|| "");
    let current = selection();
    let items = vec![
        branch(
            "src",
            "src",
            vec![
                action("app", "App.tsx", current, selection),
                action("index", "index.tsx", current, selection),
            ],
        ),
        action("pkg", "package.json", current, selection),
    ];
    let row_options = [
        (
            &["src"][..],
            "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
        ),
        (&["src", "app"], "M6 3h8l4 4v14H6V3Zm8 0v5h4"),
        (&["src", "index"], "M6 3h8l4 4v14H6V3Zm8 0v5h4"),
        (&["pkg"], "M6 3h8l4 4v14H6V3Zm8 0v5h4"),
    ]
    .into_iter()
    .map(|(path, glyph)| {
        (
            row_path(path),
            TreeListRowOptions {
                start_content: Some(outline_icon(glyph)),
                ..Default::default()
            },
        )
    })
    .collect();
    rsx! { TreeListWithOptions { label: "File tree with icons", items, row_options } }
}

#[component]
fn MailboxTree() -> Element {
    let selection = use_signal(|| "");
    let current = selection();
    let items = vec![
        branch(
            "inbox",
            "Inbox",
            vec![
                action("unread", "Unread", current, selection),
                action("starred", "Starred", current, selection),
            ],
        ),
        action("sent", "Sent", current, selection),
        action("drafts", "Drafts", current, selection),
    ];
    let row_options = [
        (&["inbox"][..], "3"),
        (&["inbox", "unread"], "3"),
        (&["drafts"], "1"),
    ]
    .into_iter()
    .map(|(path, count)| {
        (
            row_path(path),
            TreeListRowOptions {
                end_content: Some(rsx! { Badge { label: count } }),
                ..Default::default()
            },
        )
    })
    .collect();
    rsx! { TreeListWithOptions { label: "Mailbox tree", items, row_options } }
}

#[component]
fn NavigationTree() -> Element {
    let selection = use_signal(|| "about");
    let current = selection();
    let items = vec![branch(
        "nav",
        "Navigation",
        vec![
            action("home", "Home", current, selection),
            action("about", "About", current, selection),
            action("contact", "Contact", current, selection),
        ],
    )];
    rsx! { TreeList { label: "Navigation tree", items } }
}

#[component]
fn GuideTree(label: String, variant: TreeListVariant) -> Element {
    let selection = use_signal(|| "");
    let current = selection();
    let items = vec![
        branch(
            "src",
            "src",
            vec![
                branch(
                    "components",
                    "components",
                    vec![
                        action("button", "Button.tsx", current, selection),
                        action("card", "Card.tsx", current, selection),
                    ],
                ),
                action("app", "App.tsx", current, selection),
            ],
        ),
        action("readme", "README.md", current, selection),
    ];
    rsx! {
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Two,
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, weight: TextWeight::Bold, "{label}" }
            TreeListWithOptions { label, items, variant }
        }
    }
}

// The pinned row-naming fixture exercises branch, plain, link, and action rows.
#[component]
fn DescribedResources() -> Element {
    let selection = use_signal(|| "");
    let items = vec![
        branch(
            "docs",
            "Documents",
            vec![TreeListItemData::new("budget", "Budget")],
        ),
        TreeListItemData::new("report", "Report"),
        action("export", "Export", selection(), selection),
    ];
    rsx! {
        div {
            TreeListWithOptions {
                label: "Resources",
                header: rsx! { h4 { "Resource library" } },
                items,
                row_options: HashMap::from([
                    (row_path(&["report"]), TreeListRowOptions {
                        href: Some("#tree-list-report".into()),
                        ..Default::default()
                    }),
                ]),
                row_descriptions: HashMap::from([
                    (row_path(&["docs"]), "Shared with the team".into()),
                    (row_path(&["docs", "budget"]), "Updated yesterday".into()),
                    (row_path(&["report"]), "Opens the report".into()),
                    (row_path(&["export"]), "Selects the export row".into()),
                ]),
            }
        }
        p { id: "tree-list-report", "Report details" }
    }
}

#[component]
pub(super) fn TreeListCatalogExamples() -> Element {
    rsx! {
        section { id: "tree-list-catalog-examples", "aria-label": "Tree List catalog patterns",
            h3 { "Tree List — Interactive Settings" }
            InteractiveSettings {}
            h3 { "Tree List — File Tree With Icons" }
            FileTreeWithIcons {}
            h3 { "Tree List — Mailbox Tree" }
            MailboxTree {}
            h3 { "Tree List — Navigation Tree" }
            NavigationTree {}
            h3 { "Tree List — Variants" }
            Stack { direction: StackDirection::Horizontal, gap: SpacingStep::Six, h_align: StackAlignment::Start,
                v_align: StackAlignment::Start, wrap: StackWrap::Wrap,
                GuideTree { label: "lineGuides (default)", variant: TreeListVariant::LineGuides }
                GuideTree { label: "noGuides", variant: TreeListVariant::NoGuides }
            }
            DescribedResources {}
        }
    }
}
