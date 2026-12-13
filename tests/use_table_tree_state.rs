use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    InvalidTableTreeData, Table, TableData, TableDataRow, TableSortDirection, TableSortEntry,
    TableSortOwnership, TableSortValue, TableTreeChildren, TableTreeExpandedIds,
    TableTreeExpansion, TableTreeIdKey, TableTreeIdProperties, TableTreeIndent, TableTreeOwnership,
    UseTableSortableStateConfig, UseTableTreeStateConfig, use_table_sortable_state,
    use_table_tree_data, use_table_tree_state,
};

#[derive(Clone, Copy)]
struct Row(u32, &'static [Row]);

impl TableTreeChildren for Row {
    fn tree_children(&self, name: &str) -> &[Self] {
        if name == "reports" || name == "children" {
            self.1
        } else {
            &[]
        }
    }
}

impl TableTreeIdProperties for Row {
    fn tree_id_property(&self, name: &str) -> Option<String> {
        (name == "id").then(|| self.0.to_string())
    }
}

const NESTED: &[Row] = &[Row(8, &[]), Row(3, &[Row(7, &[]), Row(1, &[Row(0, &[])])])];
const LAZY_LOADED_ROWS: &[Row] = &[Row(8, &[Row(9, &[])]), NESTED[1]];

struct Probe {
    data: RefCell<&'static [Row]>,
    default_ids: RefCell<Vec<&'static str>>,
    controlled_ids: RefCell<Option<TableTreeExpandedIds>>,
    notices: RefCell<Vec<TableTreeExpandedIds>>,
    snapshot: RefCell<Option<Result<Snapshot, InvalidTableTreeData>>>,
    children_key: &'static str,
    is_lazy: bool,
    is_sorted: bool,
    indent: TableTreeIndent,
    id_property: Option<&'static str>,
    has_string_id_function: bool,
    uses_default_children_key: bool,
    loads_on_change: bool,
}

struct Snapshot {
    rows: Vec<u32>,
    expanded: TableTreeExpandedIds,
    aggregate: TableTreeExpansion,
    expand_all: EventHandler<()>,
    collapse_all: EventHandler<()>,
}

impl Default for Probe {
    fn default() -> Self {
        Self {
            data: RefCell::new(NESTED),
            default_ids: RefCell::default(),
            controlled_ids: RefCell::default(),
            notices: RefCell::default(),
            snapshot: RefCell::default(),
            children_key: "reports",
            is_lazy: false,
            is_sorted: false,
            indent: TableTreeIndent::default(),
            id_property: None,
            has_string_id_function: false,
            uses_default_children_key: false,
            loads_on_change: false,
        }
    }
}

impl Probe {
    fn mount(self) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(self);
        let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn assert_view(&self, rows: &[u32], ids: &[&str], aggregate: TableTreeExpansion) {
        let snapshot = self.snapshot.borrow();
        let view = snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(view.rows, rows);
        assert_eq!(*view.expanded, id_set(ids));
        assert!(view.aggregate == aggregate);
    }

    fn expand(&self) {
        let expand = self
            .snapshot
            .borrow()
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .expand_all;
        expand.call(());
    }

    fn collapse(&self) {
        let collapse = self
            .snapshot
            .borrow()
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .collapse_all;
        collapse.call(());
    }
}

fn id_set(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let rows = *probe.data.borrow();
    let mut sort_config = UseTableSortableStateConfig::new(Rc::from(rows), |row: &Row, _| {
        TableSortValue::Number(f64::from(row.0))
    });
    if probe.is_sorted {
        sort_config.ownership = TableSortOwnership::Uncontrolled {
            default_sort: vec![TableSortEntry {
                sort_key: "number".to_owned(),
                direction: TableSortDirection::Ascending,
            }],
        };
    }
    let sort = use_table_sortable_state(sort_config);
    let change = EventHandler::new({
        let probe = Rc::clone(&probe);
        move |next: TableTreeExpandedIds| {
            if probe.loads_on_change && next.contains("8") {
                probe.data.replace(LAZY_LOADED_ROWS);
            }
            probe.notices.borrow_mut().push(next);
        }
    });
    let id_key = probe.id_property.map_or_else(
        || {
            if probe.has_string_id_function {
                TableTreeIdKey::function(|row: &Row| row.0.to_string())
            } else {
                TableTreeIdKey::function(|row: &Row| row.0)
            }
        },
        TableTreeIdKey::property,
    );
    let mut config = UseTableTreeStateConfig::new(rows, id_key);
    if !probe.uses_default_children_key {
        config.children_key = probe.children_key;
    }
    config.ownership = match probe.controlled_ids.borrow().clone() {
        Some(expanded_ids) => TableTreeOwnership::Controlled {
            expanded_ids,
            on_expanded_ids_change: change,
        },
        None => TableTreeOwnership::uncontrolled(
            probe.default_ids.borrow().iter().copied(),
            Some(change),
        ),
    };
    config.sort_siblings = Some(Box::new(|group| sort.apply_sort(group)));
    if probe.is_lazy {
        // Row 8 can expand before its children arrive. Row 3 cannot expand despite having children.
        config.is_item_expandable = Some(&|row| row.0 == 8);
    }
    config.indent = probe.indent;
    if probe.indent != TableTreeIndent::Md {
        config.tree_column_key = Some("1".to_owned());
    }
    let state = match use_table_tree_state(config) {
        Ok(state) => state,
        Err(error) => {
            probe.snapshot.replace(Some(Err(error)));
            return rsx! {};
        }
    };
    let expand_all_control = state.expand_all_control();
    let mut tree_config = state.tree_config;
    tree_config.expand_all_control = Some(expand_all_control);
    let tree = use_table_tree_data(tree_config);
    probe.snapshot.replace(Some(Ok(Snapshot {
        rows: state.visible_data.iter().map(|row| row.0).collect(),
        expanded: state.expanded_ids,
        aggregate: state.is_all_expanded,
        expand_all: state.expand_all,
        collapse_all: state.collapse_all,
    })));
    let data = TableData {
        rows: state
            .visible_data
            .into_iter()
            .map(|Row(id, _)| TableDataRow {
                id: id.to_string(),
                cells: vec![rsx! { "First {id}" }, rsx! { "Second {id}" }],
            })
            .collect(),
        ..TableData::default()
    };
    rsx! { Table { data, tree } }
}

fn rerender(dom: &mut VirtualDom) {
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
}

#[test]
fn default_is_read_once_and_all_commands_aggregate_hidden_branches() {
    let (probe, mut dom) = Probe {
        default_ids: RefCell::new(vec!["1", "ghost", "8"]),
        ..Probe::default()
    }
    .mount();
    probe.assert_view(
        &[8, 3],
        &["1", "ghost", "8"],
        TableTreeExpansion::Indeterminate,
    );
    probe.default_ids.replace(vec!["3"]);
    rerender(&mut dom);
    probe.assert_view(
        &[8, 3],
        &["1", "ghost", "8"],
        TableTreeExpansion::Indeterminate,
    );

    probe.expand();
    dom.render_immediate_to_vec();
    probe.assert_view(&[8, 3, 7, 1, 0], &["3", "1"], TableTreeExpansion::All);
    probe.collapse();
    dom.render_immediate_to_vec();
    probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);
    assert_eq!(
        probe
            .notices
            .borrow()
            .iter()
            .map(|set| set.as_ref().clone())
            .collect::<Vec<_>>(),
        [id_set(&["1", "3"]), id_set(&[])]
    );
}

#[test]
fn controlled_requests_wait_for_the_owner_and_ignore_defaults() {
    let (probe, mut dom) = Probe {
        controlled_ids: RefCell::new(Some(Rc::default())),
        default_ids: RefCell::new(vec!["1", "3"]),
        ..Probe::default()
    }
    .mount();
    probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);
    probe.expand();
    dom.render_immediate_to_vec();
    let next = Rc::clone(&probe.notices.borrow()[0]);
    assert_eq!(*next, id_set(&["1", "3"]));
    probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);
    probe.controlled_ids.replace(Some(next));
    rerender(&mut dom);
    probe.assert_view(&[8, 3, 7, 1, 0], &["3", "1"], TableTreeExpansion::All);
}

#[test]
fn lazy_override_allows_unloaded_parents_and_hides_suppressed_children() {
    const LOADED_ROWS: &[Row] = &[Row(8, &[Row(9, &[])]), NESTED[1]];

    let (probe, mut dom) = Probe {
        is_lazy: true,
        ..Probe::default()
    }
    .mount();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(html.matches("aria-expanded=\"false\"").count(), 1);
    probe.expand();
    dom.render_immediate_to_vec();
    assert_eq!(*probe.notices.borrow()[0], id_set(&["8"]));
    probe.assert_view(&[8, 3], &["8"], TableTreeExpansion::All);
    probe.data.replace(LOADED_ROWS);
    rerender(&mut dom);
    probe.assert_view(&[8, 9, 3], &["8"], TableTreeExpansion::All);
}

#[test]
fn sortable_state_only_reorders_siblings_and_indent_reaches_the_selected_column() {
    for (indent, spacing, cell_text) in [
        (TableTreeIndent::Sm, 3, "Second 0"),
        (TableTreeIndent::Md, 4, "First 0"),
        (TableTreeIndent::Lg, 6, "Second 0"),
    ] {
        let (probe, dom) = Probe {
            id_property: Some("id"),
            is_sorted: true,
            indent,
            default_ids: RefCell::new(vec!["3", "1"]),
            ..Probe::default()
        }
        .mount();
        probe.assert_view(&[3, 1, 0, 7, 8], &["3", "1"], TableTreeExpansion::All);
        let html = dioxus_ssr::render(&dom);
        let padding = format!("calc(2 * var(--spacing-{spacing}))");
        let (_, after_padding) = html.split_once(&padding).expect("depth-two indentation");
        let (decorated_cell, _) = after_padding.split_once("</td>").expect("end of cell");
        assert!(decorated_cell.contains(cell_text));
    }
}

#[test]
fn default_tree_presentation_uses_medium_indent_and_first_column() {
    let (probe, dom) = Probe {
        default_ids: RefCell::new(vec!["3", "1"]),
        ..Probe::default()
    }
    .mount();
    probe.assert_view(&[8, 3, 7, 1, 0], &["3", "1"], TableTreeExpansion::All);
    let html = dioxus_ssr::render(&dom);
    let cells: Vec<_> = html.split("</td>").collect();
    assert_eq!(html.matches("astryx-table-tree__cell").count(), 5);
    for pair in cells[..10].as_chunks::<2>().0 {
        assert!(pair[0].contains("astryx-table-tree__cell"));
        assert!(!pair[1].contains("astryx-table-tree__cell"));
    }
    assert!(html.contains("calc(1 * var(--spacing-4))"));
    assert!(html.contains("calc(2 * var(--spacing-4))"));
    assert!(!html.contains("var(--spacing-3)"));
    assert!(!html.contains("var(--spacing-6)"));
}

#[test]
fn collapsed_subtrees_are_absent_from_rendered_rows_not_css_hidden() {
    let (probe, mut dom) = Probe::default().mount();
    for is_expanded in [false, true, false, true] {
        if is_expanded {
            probe.expand();
        } else {
            probe.collapse();
        }
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches("<tr").count(), if is_expanded { 5 } else { 2 });
        for id in [7, 1, 0] {
            assert_eq!(html.contains(&format!("First {id}")), is_expanded);
            assert_eq!(html.contains(&format!("Second {id}")), is_expanded);
        }
        assert!(html.contains("First 8"));
        assert!(html.contains("First 3"));
    }
}

#[test]
fn flat_data_produces_no_tree_markup() {
    let (probe, dom) = Probe {
        data: RefCell::new(&[Row(8, &[]), Row(3, &[])]),
        ..Probe::default()
    }
    .mount();
    probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);
    let html = dioxus_ssr::render(&dom);
    assert!(!html.contains("astryx-table-tree__"));
    assert!(!html.contains("aria-expanded"));
}

#[test]
fn default_children_key_supports_string_function_ids_and_iterable_defaults() {
    let (probe, dom) = Probe {
        uses_default_children_key: true,
        has_string_id_function: true,
        default_ids: RefCell::new(vec!["3", "1", "3"]),
        ..Probe::default()
    }
    .mount();
    probe.assert_view(&[8, 3, 7, 1, 0], &["3", "1"], TableTreeExpansion::All);
    let html = dioxus_ssr::render(&dom);
    // This fixture has no header cells; only parents 3 and 1 render disclosures.
    assert_eq!(html.matches("aria-expanded=\"true\"").count(), 2);
}

#[test]
fn change_callback_can_load_children_in_both_ownership_modes() {
    for is_controlled in [false, true] {
        let (probe, mut dom) = Probe {
            is_lazy: true,
            loads_on_change: true,
            controlled_ids: RefCell::new(is_controlled.then(Rc::default)),
            ..Probe::default()
        }
        .mount();
        probe.expand();
        let next = Rc::clone(&probe.notices.borrow()[0]);
        assert_eq!(*next, id_set(&["8"]));
        assert_eq!(probe.notices.borrow().len(), 1);
        // The caller loads data in the notification, independently of expansion ownership.
        rerender(&mut dom);
        if is_controlled {
            probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);
            probe.controlled_ids.replace(Some(next));
            rerender(&mut dom);
        }
        probe.assert_view(&[8, 9, 3], &["8"], TableTreeExpansion::All);
        probe.collapse();
        rerender(&mut dom);
        assert_eq!(probe.notices.borrow().len(), 2);
        assert!(probe.notices.borrow()[1].is_empty());
        if is_controlled {
            probe.assert_view(&[8, 9, 3], &["8"], TableTreeExpansion::All);
            probe.controlled_ids.replace(Some(Rc::default()));
            rerender(&mut dom);
        }
        probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);
    }
}

#[test]
fn validates_ids_even_for_collapsed_rows_and_recovers_on_valid_data() {
    let (probe, mut dom) = Probe {
        data: RefCell::new(&[Row(3, &[Row(3, &[])])]),
        ..Probe::default()
    }
    .mount();
    assert!(matches!(
        *probe.snapshot.borrow(),
        Some(Err(InvalidTableTreeData::DuplicateId))
    ));
    probe.data.replace(NESTED);
    rerender(&mut dom);
    probe.assert_view(&[8, 3], &[], TableTreeExpansion::None);

    let (probe, _dom) = Probe {
        id_property: Some("unknown"),
        ..Probe::default()
    }
    .mount();
    assert!(matches!(
        *probe.snapshot.borrow(),
        Some(Err(InvalidTableTreeData::MissingId))
    ));
}
