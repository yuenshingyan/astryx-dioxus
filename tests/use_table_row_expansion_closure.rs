use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Table, TableColumn, TableData, TableDataRow, TableTreeChildren, TableTreeExpandedIds,
    TableTreeIdKey, TableTreeOwnership, UseTableTreeStateConfig, use_table_tree_data,
    use_table_tree_state,
};

#[derive(Clone)]
struct Node(&'static str, &'static [Node]);

impl TableTreeChildren for Node {
    fn tree_children(&self, name: &str) -> &[Self] {
        if name == "branches" { self.1 } else { &[] }
    }
}

const TREE: &[Node] = &[Node("root", &[Node("branch", &[Node("leaf", &[])])])];

#[derive(Default)]
struct Probe {
    is_controlled: bool,
    ids: RefCell<TableTreeExpandedIds>,
    requested: RefCell<Option<TableTreeExpandedIds>>,
    expand_all: RefCell<Option<EventHandler<()>>>,
    collapse_all: RefCell<Option<EventHandler<()>>>,
}

fn migration_recipe(probe: Rc<Probe>) -> Element {
    let mut config =
        UseTableTreeStateConfig::new(TREE, TableTreeIdKey::function(|node: &Node| node.0));
    config.children_key = "branches";
    let target = Rc::clone(&probe);
    let on_change = use_callback(move |ids| {
        target.requested.replace(Some(ids));
    });
    config.ownership = if probe.is_controlled {
        TableTreeOwnership::Controlled {
            expanded_ids: probe.ids.borrow().clone(),
            on_expanded_ids_change: on_change,
        }
    } else {
        TableTreeOwnership::uncontrolled(["root"], None)
    };
    let state = use_table_tree_state(config).expect("unique fixture IDs");
    let control = state.expand_all_control();
    probe.expand_all.replace(Some(state.expand_all));
    probe.collapse_all.replace(Some(state.collapse_all));
    let mut tree_config = state.tree_config;
    tree_config.expand_all_control = Some(control);
    tree_config.has_row_click_expansion = true;
    tree_config.column_keys = vec!["name".into(), "kind".into()];
    let tree = use_table_tree_data(tree_config.with_row_label(|row| row.id.clone()));
    let data = TableData {
        rows: state
            .visible_data
            .into_iter()
            .map(|node| TableDataRow {
                id: node.0.into(),
                cells: vec![rsx! { span { "{node.0}" } }, rsx! { "Shared column" }],
            })
            .collect(),
        ..TableData::default()
    };
    rsx! {
        Table {
            data, tree,
            columns: vec![
                TableColumn { key: "name".into(), header: rsx! { "Name" } },
                TableColumn { key: "kind".into(), header: rsx! { "Kind" } },
            ],
        }
    }
}

fn assert_rows(dom: &VirtualDom, expected: &[&str], all_label: &str) {
    let html = dioxus_ssr::render(dom);
    assert!(html.contains(&format!("aria-label=\"{all_label}\"")));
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
    assert_eq!(rows.len(), expected.len());
    for (row, name) in rows.iter().zip(expected) {
        assert!(row.contains(&format!(">{name}</span>")), "{row}");
        assert_eq!(
            row.matches("<td ").count(),
            2,
            "children reuse parent columns"
        );
        assert!(row.contains("Shared column"));
        assert!(!row.contains("colspan"), "no full-width detail panels");
        if *name != "leaf" {
            assert!(row.contains("astryx-table-tree__clickable-row"));
        } else {
            assert!(!row.contains("astryx-table-tree__clickable-row"));
            assert!(!row.contains("<button"));
        }
    }
}

fn refresh(dom: &mut VirtualDom) {
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
}

#[test]
fn migrated_tree_recipe_uses_children_key_defaults_and_tree_options() {
    let probe = Rc::new(Probe::default());
    let mut dom = VirtualDom::new_with_props(migration_recipe, Rc::clone(&probe));
    dom.rebuild_in_place();
    assert_rows(&dom, &["root", "branch"], "Expand all rows");
    probe.expand_all.borrow().unwrap().call(());
    refresh(&mut dom);
    assert_rows(&dom, &["root", "branch", "leaf"], "Collapse all rows");
    probe.collapse_all.borrow().unwrap().call(());
    refresh(&mut dom);
    assert_rows(&dom, &["root"], "Expand all rows");
}

#[test]
fn migrated_tree_recipe_controlled_ids_wait_for_caller_before_rendering_children() {
    let probe = Rc::new(Probe {
        is_controlled: true,
        ..Probe::default()
    });
    let mut dom = VirtualDom::new_with_props(migration_recipe, Rc::clone(&probe));
    dom.rebuild_in_place();
    assert_rows(&dom, &["root"], "Expand all rows");
    probe.expand_all.borrow().unwrap().call(());
    refresh(&mut dom);
    assert_rows(&dom, &["root"], "Expand all rows");
    let requested = probe.requested.borrow_mut().take().unwrap();
    assert_eq!(
        *requested,
        ["root".to_owned(), "branch".to_owned()]
            .into_iter()
            .collect()
    );
    probe.ids.replace(requested);
    refresh(&mut dom);
    assert_rows(&dom, &["root", "branch", "leaf"], "Collapse all rows");
    probe.collapse_all.borrow().unwrap().call(());
    refresh(&mut dom);
    assert_rows(&dom, &["root", "branch", "leaf"], "Collapse all rows");
    let requested = probe.requested.borrow_mut().take().unwrap();
    assert!(requested.is_empty());
    probe.ids.replace(requested);
    refresh(&mut dom);
    assert_rows(&dom, &["root"], "Expand all rows");
}
