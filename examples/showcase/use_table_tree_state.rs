use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableTreeChildren, TableTreeIdKey, TableTreeIdProperties, TableTreeOwnership,
    UseTableTreeStateConfig, use_table_tree_data, use_table_tree_state,
};

#[derive(Clone, Copy)]
struct FileNode {
    id: &'static str,
    name: &'static str,
    size: &'static str,
    children: &'static [Self],
}

impl TableTreeChildren for FileNode {
    fn tree_children(&self, name: &str) -> &[Self] {
        if name == "children" {
            self.children
        } else {
            &[]
        }
    }
}

impl TableTreeIdProperties for FileNode {
    fn tree_id_property(&self, name: &str) -> Option<String> {
        (name == "id").then(|| self.id.to_owned())
    }
}

const FILES: &[FileNode] = &[
    FileNode {
        id: "src",
        name: "src",
        size: "",
        children: &[
            FileNode {
                id: "src/components",
                name: "components",
                size: "",
                children: &[
                    FileNode {
                        id: "src/components/Button.tsx",
                        name: "Button.tsx",
                        size: "4.2 KB",
                        children: &[],
                    },
                    FileNode {
                        id: "src/components/Table.tsx",
                        name: "Table.tsx",
                        size: "12.8 KB",
                        children: &[],
                    },
                ],
            },
            FileNode {
                id: "src/index.ts",
                name: "index.ts",
                size: "0.4 KB",
                children: &[],
            },
        ],
    },
    FileNode {
        id: "package.json",
        name: "package.json",
        size: "1.8 KB",
        children: &[],
    },
];

#[component]
pub(super) fn TableTreeTable() -> Element {
    let mut has_drafts = use_signal(|| false);
    let mut config = UseTableTreeStateConfig::new(FILES, TableTreeIdKey::property("id"));
    config.ownership = TableTreeOwnership::uncontrolled(["src"], None);
    let state = match use_table_tree_state(config) {
        Ok(state) => state,
        Err(error) => return rsx! { p { "Could not display the file tree: {error}" } },
    };
    let has_drafts_now = has_drafts();
    let expand_all_control = state.expand_all_control();
    let mut tree_config = state.tree_config;
    tree_config.column_keys = ["name", "kind", "size"].map(str::to_owned).into();
    tree_config.expand_all_control = Some(expand_all_control);
    let tree = use_table_tree_data(
        tree_config.with_row_label(|row| row.id.rsplit('/').next().unwrap_or_default().to_owned()),
    );
    let rows = state
        .visible_data
        .into_iter()
        .map(|file| {
            let FileNode {
                id,
                name,
                size,
                children,
            } = file;
            let kind = if children.is_empty() {
                "file"
            } else {
                "folder"
            };
            TableDataRow {
                id: id.to_owned(),
                cells: vec![
                    rsx! {
                        span {
                            "{name}"
                            if has_drafts_now && name == "Button.tsx" {
                                LocalDraft {}
                            }
                        }
                    },
                    rsx! { "{kind}" },
                    rsx! { "{size}" },
                ],
            }
        })
        .collect();
    let data = TableData {
        header: Some(rsx! {
            TableHeader { TableRow {
                TableHeaderCell { scope: TableCellScope::Column, "data-column-key": "name", "Name" }
                TableHeaderCell { scope: TableCellScope::Column, style: "width:90px", "Kind" }
                TableHeaderCell { scope: TableCellScope::Column, style: "width:90px", "Size" }
            } }
        }),
        rows,
        ..TableData::default()
    };
    rsx! {
        h3 { "useTableTreeData: Tree Table" }
        label {
            input { id: "tree-state-drafts", r#type: "checkbox", checked: has_drafts_now,
                onchange: move |event| has_drafts.set(event.checked()), }
            " Show a cell-local draft (resets on collapse)"
        }
        Table { id: "tree-state-table", label: "File tree state", has_hover: true, data, tree }
    }
}

#[component]
fn LocalDraft() -> Element {
    let mut draft = use_signal(String::new);
    let value = draft();
    let has_draft = !value.is_empty();
    rsx! {
        input {
            aria_label: "Draft for Button.tsx",
            "data-has-draft": "{has_draft}",
            value,
            oninput: move |event| draft.set(event.value()),
        }
    }
}
