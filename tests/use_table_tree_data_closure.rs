use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Table, TableData, TableDataRow, TableHeader, TableHeaderCell, TableRow,
    TableSelectionCallbacks, TableTreeChildren, TableTreeIdKey, TableTreeOwnership,
    TableTreeRowMeta, UseTableTreeDataConfig, UseTableTreeStateConfig, use_table_selection,
    use_table_tree_data, use_table_tree_state,
};

#[path = "../examples/showcase/use_table_tree_data.rs"]
mod file_tree_showcase;

#[derive(Clone)]
struct Node(&'static str, &'static [Node]);

impl TableTreeChildren for Node {
    fn tree_children(&self, _: &str) -> &[Self] {
        self.1
    }
}

const NODES: &[Node] = &[Node("Root", &[Node("Child", &[])])];

#[component]
fn ComposedTree(#[props(default)] is_state_driven: bool) -> Element {
    let (rows, mut config) = if is_state_driven {
        let mut config =
            UseTableTreeStateConfig::new(NODES, TableTreeIdKey::function(|node: &Node| node.0));
        config.ownership = TableTreeOwnership::uncontrolled(["Root"], None);
        let result = use_table_tree_state(config).expect("valid fixture tree");
        (
            result
                .visible_data
                .iter()
                .map(|node| node.0)
                .collect::<Vec<_>>(),
            result.tree_config,
        )
    } else {
        (
            vec!["Root", "Child"],
            UseTableTreeDataConfig::new(
                |row| {
                    Some(TableTreeRowMeta {
                        id: row.id.clone(),
                        level: usize::from(row.id == "Child"),
                        has_children: row.id == "Root",
                        is_expanded: row.id == "Root",
                    })
                },
                use_callback(|_: TableDataRow| {}),
                true,
            ),
        )
    };
    config.column_keys = vec!["name".into(), "kind".into()];
    config.has_row_click_expansion = true;
    let tree = use_table_tree_data(config);
    let selection = use_table_selection(TableSelectionCallbacks {
        get_is_item_selected: Box::new(|row| {
            assert_eq!(
                row.cells.len(),
                2,
                "selection sees original application cells"
            );
            assert!(!render_element(row.cells[0].clone()).contains("astryx-table-tree__"));
            row.id == "Child"
        }),
        on_select_item: Box::new(|_| {}),
        on_select_all: Box::new(|_| {}),
        get_is_all_selected: Box::new(|| false),
        get_is_indeterminate: Some(Box::new(|| true)),
        get_is_item_selectable: None,
        get_is_item_enabled: None,
        get_row_label: Some(Box::new(|row| row.id.clone())),
        has_row_highlight: None,
    });
    let data = TableData {
        rows: rows
            .into_iter()
            .map(|id| TableDataRow {
                id: id.into(),
                cells: vec![rsx! { "{id}" }, rsx! { "Kind" }],
            })
            .collect(),
        header: Some(rsx! {
            TableHeader { TableRow {
                TableHeaderCell { "data-column-key": "name", "Name" }
                TableHeaderCell { "Kind" }
            } }
        }),
        ..TableData::default()
    };
    rsx! { Table { data, tree, selection } }
}

fn assert_composed_tree(html: &str) {
    let header = html
        .split_once("<thead")
        .unwrap()
        .1
        .split_once("</thead>")
        .unwrap()
        .0;
    assert_eq!(header.matches("<th ").count(), 3);
    assert!(header.find("Select all rows").unwrap() < header.find(">Name</th>").unwrap());
    assert!(
        !header.contains("astryx-table-tree__header"),
        "aggregate control defaults off"
    );
    let body = html
        .split_once("<tbody")
        .unwrap()
        .1
        .split_once("</tbody>")
        .unwrap()
        .0;
    let rows: Vec<_> = body.split("</tr>").take(2).collect();
    for (row, name) in rows.iter().zip(["Root", "Child"]) {
        assert_eq!(row.matches("<td ").count(), 3);
        assert_eq!(row.matches("type=\"checkbox\"").count(), 1);
        let cells: Vec<_> = row.split("</td>").collect();
        assert!(cells[0].contains(&format!("Select {name}")));
        assert!(!cells[0].contains("astryx-table-tree__cell"));
        assert!(cells[1].contains("astryx-table-tree__cell"));
        assert!(!cells[2].contains("astryx-table-tree__cell"));
        let opening = row.split_once("<tr").unwrap().1.split_once('>').unwrap().0;
        assert!(!opening.contains("aria-expanded"));
        assert!(!opening.contains("aria-controls"));
    }
    assert!(rows[0].contains("astryx-table-tree__clickable-row"));
    assert!(rows[0].contains("aria-expanded=\"true\""));
    let child_id = rows[1]
        .split_once(" id=\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    assert!(rows[0].contains(&format!("aria-controls=\"{child_id}\"")));
    assert!(rows[1].contains("aria-selected=\"true\""));
    assert!(rows[1].contains("background-color:var(--color-accent-muted)"));
    assert!(rows[1].contains("padding-inline-start:calc(1 * var(--spacing-4))"));
    assert!(!rows[1].contains("astryx-table-tree__clickable-row"));
    assert!(!rows[1].contains("aria-expanded"));
    assert!(!html.contains("treegrid"));
    assert!(!html.contains("aria-level"));
}

#[test]
fn file_tree_showcase_passes_initial_visible_data_and_named_tree_plugin_to_table() {
    let html = render_element(rsx! { file_tree_showcase::FileTreeWithExpandableFolders {} });
    assert!(html.contains("File tree with expandable folders"));
    assert!(html.contains("id=\"file-tree-table\""));
    assert!(html.contains("aria-label=\"Files\""));
    let body = html
        .split_once("<tbody")
        .unwrap()
        .1
        .split_once("</tbody>")
        .unwrap()
        .0;
    let rows: Vec<_> = body
        .split("</tr>")
        .filter(|row| row.contains("<tr"))
        .collect();
    assert_eq!(
        rows.len(),
        4,
        "only the initially expanded src's children are visible"
    );
    for (row, name) in rows
        .iter()
        .zip(["src", "components", "lib.rs", "Cargo.toml"])
    {
        assert!(row.contains(&format!(">{name}</span>")));
        assert_eq!(row.matches("<td ").count(), 3);
        assert!(row.contains("astryx-table-tree__cell"));
    }
    assert!(rows[0].contains("aria-label=\"Collapse src\""));
    assert!(rows[0].contains("aria-expanded=\"true\""));
    assert!(rows[1].contains("aria-label=\"Expand components\""));
    assert!(
        !rows[1].contains("Expand src/components"),
        "identity is the human-readable name, not the idKey"
    );
    assert!(rows[1].contains("aria-expanded=\"false\""));
    assert!(
        rows[1].contains("-tree-src_2f_components\""),
        "stable nested id accessor"
    );
    assert!(!body.contains(">button.rs</span>"));
    assert!(!body.contains(">table.rs</span>"));
    assert!(!rows[2].contains("<button"));
    assert!(!rows[3].contains("<button"));
    assert!(html.contains("aria-label=\"Expand all rows\""));
}

#[test]
fn direct_preflattened_config_composes_selection_left_of_tree_without_losing_disclosure_ids() {
    assert_composed_tree(&render_element(rsx! { ComposedTree {} }));
}

#[test]
fn state_hook_config_composes_selection_left_of_tree_without_losing_disclosure_ids() {
    assert_composed_tree(&render_element(
        rsx! { ComposedTree { is_state_driven: true } },
    ));
}
