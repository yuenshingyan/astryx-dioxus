use std::cell::RefCell;
use std::rc::Rc;
use std::slice::from_ref;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Table, TableData, TableDataRow, TableHeader, TableRow, TableSortDirection, TableSortEntry,
    TableSortHeaderCell, TableSortState, TableSortable, UseTableSortableConfig, use_table_sortable,
};

fn entry(key: &str, direction: TableSortDirection) -> TableSortEntry {
    TableSortEntry {
        sort_key: key.into(),
        direction,
    }
}

struct Owner {
    sort: RefCell<TableSortState>,
    rows: RefCell<[&'static str; 2]>,
    requests: Rc<RefCell<Vec<TableSortState>>>,
    sortable: RefCell<Option<TableSortable>>,
    allow_unsorted_state: bool,
    is_multi_sort_enabled: bool,
}

impl Owner {
    fn mount(allow_unsorted_state: bool, is_multi_sort_enabled: bool) -> (Rc<Self>, VirtualDom) {
        let owner = Rc::new(Self {
            sort: RefCell::default(),
            rows: RefCell::new(["Zeta", "Alpha"]),
            requests: Rc::default(),
            sortable: RefCell::default(),
            allow_unsorted_state,
            is_multi_sort_enabled,
        });
        let mut dom = VirtualDom::new_with_props(render_page, Rc::clone(&owner));
        dom.rebuild_in_place();
        (owner, dom)
    }

    fn request(&self, key: &str, is_shift_pressed: bool, expected: &[TableSortEntry]) {
        self.sortable
            .borrow()
            .as_ref()
            .expect("rendered sort behavior")
            .request_sort(key, is_shift_pressed);
        assert_eq!(&*self.requests.borrow(), &[expected.to_vec()]);
        self.requests.borrow_mut().clear();
    }

    fn supply_sort(&self, dom: &mut VirtualDom, sort: Vec<TableSortEntry>) {
        self.sort.replace(sort);
        dom.mark_dirty(ScopeId::APP);
        dom.render_immediate_to_vec();
    }
}

fn render_page(owner: Rc<Owner>) -> Element {
    let requests = Rc::clone(&owner.requests);
    let mut config = UseTableSortableConfig::new(
        owner.sort.borrow().clone(),
        EventHandler::new(move |sort| requests.borrow_mut().push(sort)),
    );
    if owner.allow_unsorted_state {
        config.allow_unsorted_state = true;
    }
    if owner.is_multi_sort_enabled {
        config.is_multi_sort_enabled = true;
    }
    let sortable = use_table_sortable(config);
    owner.sortable.replace(Some(sortable.clone()));
    let rows = owner
        .rows
        .borrow()
        .iter()
        .map(|&label| TableDataRow {
            id: label.into(),
            cells: vec![rsx! { "{label}" }, rsx! { "Queued" }, rsx! { "10" }],
        })
        .collect();
    let header = rsx! {
        TableHeader {
            TableRow {
                TableSortHeaderCell { sortable: sortable.clone(), sort_key: "name", "Name" }
                TableSortHeaderCell { sortable: sortable.clone(), sort_key: "status", "Status" }
                TableSortHeaderCell { sortable, sort_key: "score", "Score" }
            }
        }
    };
    rsx! {
        Table { data: TableData { header: Some(header), rows, body_modifier: None } }
    }
}

fn body(html: &str) -> &str {
    html.split_once("<tbody").expect("native table body").1
}

#[test]
fn controlled_sort_requests_do_not_change_indicators_or_caller_rows() {
    let (owner, mut dom) = Owner::mount(false, false);
    let original = render(&dom);
    assert!(!original.contains("aria-sort="));
    assert!(body(&original).find("Zeta").unwrap() < body(&original).find("Alpha").unwrap());

    let ascending = entry("name", TableSortDirection::Ascending);
    owner.request("name", false, from_ref(&ascending));
    dom.render_immediate_to_vec();
    assert_eq!(render(&dom), original);
    owner.request("name", false, from_ref(&ascending));

    owner.supply_sort(&mut dom, vec![ascending]);
    let accepted = render(&dom);
    assert!(accepted.contains("aria-sort=\"ascending\""));
    assert_eq!(body(&accepted), body(&original));
    let descending = entry("name", TableSortDirection::Descending);
    owner.request("name", false, from_ref(&descending));
    owner.supply_sort(&mut dom, vec![descending]);
    assert!(render(&dom).contains("aria-sort=\"descending\""));
    assert_eq!(body(&render(&dom)), body(&original));

    owner.rows.replace(["Alpha", "Zeta"]);
    owner.supply_sort(&mut dom, vec![entry("name", TableSortDirection::Ascending)]);
    let revised = render(&dom);
    assert!(body(&revised).find("Alpha").unwrap() < body(&revised).find("Zeta").unwrap());
}

#[test]
fn bare_sort_cycles_with_and_without_unsorted_state() {
    for allow_unsorted_state in [false, true] {
        let (owner, mut dom) = Owner::mount(allow_unsorted_state, false);
        let asc = vec![entry("name", TableSortDirection::Ascending)];
        let desc = vec![entry("name", TableSortDirection::Descending)];
        owner.request("name", false, &asc);
        owner.supply_sort(&mut dom, asc.clone());
        owner.request("name", false, &desc);
        owner.supply_sort(&mut dom, desc);
        owner.request("name", false, if allow_unsorted_state { &[] } else { &asc });
    }
}

#[test]
fn shift_multisort_preserves_priority_but_regular_click_replaces_all_keys() {
    let name = entry("name", TableSortDirection::Ascending);
    let status = entry("status", TableSortDirection::Descending);
    let score = entry("score", TableSortDirection::Ascending);
    let initial = vec![name.clone(), status.clone()];

    let (single, mut dom) = Owner::mount(false, false);
    single.supply_sort(&mut dom, initial.clone());
    single.request("score", true, from_ref(&score));

    let (multi, mut dom) = Owner::mount(true, true);
    multi.supply_sort(&mut dom, initial);
    multi.request(
        "score",
        true,
        &[name.clone(), status.clone(), score.clone()],
    );
    multi.supply_sort(&mut dom, vec![name.clone(), status.clone(), score.clone()]);
    let descending_name = entry("name", TableSortDirection::Descending);
    multi.request(
        "name",
        true,
        &[descending_name.clone(), status.clone(), score.clone()],
    );
    multi.supply_sort(
        &mut dom,
        vec![descending_name, status.clone(), score.clone()],
    );
    multi.request("name", true, &[status.clone(), score.clone()]);
    multi.supply_sort(&mut dom, vec![status, score]);
    multi.request(
        "score",
        false,
        &[entry("score", TableSortDirection::Descending)],
    );
}
