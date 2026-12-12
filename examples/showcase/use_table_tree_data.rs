use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableCellScope, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableSelectionCallbacks, TableTreeExpandAllControl, TableTreeExpansion, TableTreeRowMeta,
    UseTableTreeDataConfig, use_table_selection, use_table_tree_data,
};

struct FileNode {
    id: &'static str,
    name: &'static str,
    size: &'static str,
    children: &'static [FileNode],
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
                        id: "src/components/button.rs",
                        name: "button.rs",
                        size: "4.2 KB",
                        children: &[],
                    },
                    FileNode {
                        id: "src/components/table.rs",
                        name: "table.rs",
                        size: "12.8 KB",
                        children: &[],
                    },
                ],
            },
            FileNode {
                id: "src/lib.rs",
                name: "lib.rs",
                size: "0.4 KB",
                children: &[],
            },
        ],
    },
    FileNode {
        id: "Cargo.toml",
        name: "Cargo.toml",
        size: "1.8 KB",
        children: &[],
    },
];

struct FileTreeView {
    visible_data: Vec<TableDataRow>,
    meta: HashMap<&'static str, (TableTreeRowMeta, &'static str)>,
}

fn flatten_files(
    files: &[FileNode],
    id_key: fn(&FileNode) -> &'static str,
    level: usize,
    expanded: &HashSet<String>,
    view: &mut FileTreeView,
) {
    for file in files {
        let id = id_key(file);
        let has_children = !file.children.is_empty();
        let is_expanded = has_children && expanded.contains(id);
        let name = file.name;
        let size = file.size;
        let kind = if has_children { "Folder" } else { "File" };
        view.visible_data.push(TableDataRow {
            id: id.to_owned(),
            cells: vec![
                rsx! { span { "{name}" } },
                rsx! { "{kind}" },
                rsx! { "{size}" },
            ],
        });
        view.meta.insert(
            id,
            (
                TableTreeRowMeta {
                    id: id.to_owned(),
                    level,
                    has_children,
                    is_expanded,
                },
                name,
            ),
        );
        if is_expanded {
            flatten_files(file.children, id_key, level + 1, expanded, view);
        }
    }
}

fn folders(files: &[FileNode], ids: &mut HashSet<String>) {
    for file in files.iter().filter(|file| !file.children.is_empty()) {
        ids.insert(file.id.to_owned());
        folders(file.children, ids);
    }
}

#[component]
pub(super) fn FileTreeWithExpandableFolders() -> Element {
    // The showcase owns its nested data and expansion; the plugin only decorates visible rows.
    let mut expanded = use_signal(|| HashSet::from(["src".to_owned()]));
    let mut has_row_click = use_signal(|| false);
    let mut has_selection = use_signal(|| false);
    let selected = use_signal(HashSet::<String>::new);
    let selection = use_table_selection(TableSelectionCallbacks {
        get_is_item_selected: Box::new(move |row| selected.read().contains(&row.id)),
        on_select_item: Box::new(move |request| {
            let mut selected = selected;
            if request.is_selected {
                selected.write().insert(request.item.id.clone());
            } else {
                selected.write().remove(&request.item.id);
            }
        }),
        on_select_all: Box::new(move |request| {
            let mut selected = selected;
            if request.is_all_selected {
                selected.set(HashSet::from(
                    [
                        "src",
                        "src/components",
                        "src/components/button.rs",
                        "src/components/table.rs",
                        "src/lib.rs",
                        "Cargo.toml",
                    ]
                    .map(str::to_owned),
                ));
            } else {
                selected.write().clear();
            }
        }),
        get_is_all_selected: Box::new(move || selected.read().len() == 6),
        get_is_indeterminate: Some(Box::new(move || {
            let count = selected.read().len();
            count > 0 && count < 6
        })),
        get_is_item_selectable: None,
        get_is_item_enabled: None,
        get_row_label: Some(Box::new(|row| row.id.clone())),
        has_row_highlight: None,
    });
    let mut folders_in_tree = HashSet::new();
    folders(FILES, &mut folders_in_tree);
    let mut view = FileTreeView {
        visible_data: Vec::new(),
        meta: HashMap::new(),
    };
    let expanded_ids = expanded.read();
    flatten_files(FILES, |file| file.id, 0, &expanded_ids, &mut view);
    let is_all_expanded = if expanded_ids.is_empty() {
        TableTreeExpansion::None
    } else if folders_in_tree.is_subset(&expanded_ids) {
        TableTreeExpansion::All
    } else {
        TableTreeExpansion::Indeterminate
    };
    drop(expanded_ids);

    let labels: HashMap<_, _> = view
        .meta
        .iter()
        .map(|(&id, (_, name))| (id, *name))
        .collect();
    let on_toggle = use_callback(move |item: TableDataRow| {
        let mut expanded = expanded.write();
        if !expanded.remove(&item.id) {
            expanded.insert(item.id);
        }
    });
    let mut tree_config = UseTableTreeDataConfig::new(
        move |item| {
            view.meta
                .get(item.id.as_str())
                .map(|(meta, _)| meta.clone())
        },
        on_toggle,
        !folders_in_tree.is_empty(),
    )
    .with_row_label(move |item| {
        labels
            .get(item.id.as_str())
            .copied()
            .unwrap_or_default()
            .to_owned()
    });
    tree_config.column_keys = ["name", "kind", "size"].map(str::to_owned).into();
    tree_config.has_row_click_expansion = has_row_click();
    tree_config.expand_all_control = Some(TableTreeExpandAllControl {
        is_all_expanded,
        on_expand_all: use_callback(move |()| expanded.set(folders_in_tree.clone())),
        on_collapse_all: use_callback(move |()| expanded.write().clear()),
    });
    let tree = use_table_tree_data(tree_config);
    let data = TableData {
        rows: view.visible_data,
        header: Some(rsx! {
            TableHeader { TableRow {
                TableHeaderCell { scope: TableCellScope::Column, "data-column-key": "name", "Name" }
                TableHeaderCell { scope: TableCellScope::Column, "Kind" }
                TableHeaderCell { scope: TableCellScope::Column, "Size" }
            } }
        }),
        ..TableData::default()
    };
    rsx! {
        h3 { "File tree with expandable folders" }
        label {
            input { id: "file-tree-row-click", r#type: "checkbox", checked: has_row_click(),
                onchange: move |event| has_row_click.set(event.checked()), }
            " Click rows to expand"
        }
        label {
            input { id: "file-tree-selection", r#type: "checkbox", checked: has_selection(),
                onchange: move |event| has_selection.set(event.checked()), }
            " Select files"
        }
        Table { id: "file-tree-table", label: "Files", has_hover: true, data, tree,
            selection: has_selection().then_some(selection),
        }
    }
}
