use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    TableSortDirection, TableSortEntry, TableSortOwnership, TableSortState, TableSortValue,
    TableSortable, UseTableSortableConfig, UseTableSortableStateConfig, use_table_sortable,
    use_table_sortable_state,
};

fn ascending() -> TableSortState {
    vec![TableSortEntry {
        sort_key: "score".into(),
        direction: TableSortDirection::Ascending,
    }]
}

#[derive(Clone)]
struct LocalData {
    input: Rc<[i32]>,
    observed: Rc<RefCell<Vec<i32>>>,
}

#[test]
fn local_sort_orders_the_full_dataset_before_caller_pagination() {
    let data: Rc<[i32]> = [40, 10, 30, 20].into();
    let input = Rc::clone(&data);
    let output = Rc::new(RefCell::new(Vec::new()));
    let observed = Rc::clone(&output);
    let mut dom = VirtualDom::new_with_props(render_local_data, LocalData { input, observed });
    dom.rebuild_in_place();

    assert_eq!(*output.borrow(), [10, 20, 30, 40]);
    // Page boundaries are the caller's concern, after sorting all local rows.
    assert_eq!(&output.borrow()[..2], [10, 20]);
    assert_eq!(&output.borrow()[2..], [30, 40]);
    assert_eq!(&*data, [40, 10, 30, 20]);
}

fn render_local_data(data: LocalData) -> Element {
    let mut config = UseTableSortableStateConfig::new(Rc::clone(&data.input), |value, _| {
        TableSortValue::Number(f64::from(*value))
    });
    config.ownership = TableSortOwnership::Uncontrolled {
        default_sort: ascending(),
    };
    let result = use_table_sortable_state(config);
    data.observed.replace(result.sorted_data.to_vec());
    rsx! {}
}

struct ServerPage {
    rows: RefCell<Vec<i32>>,
    sort: RefCell<TableSortState>,
    requests: RefCell<Vec<TableSortState>>,
    behavior: RefCell<Option<TableSortable>>,
}

fn render_server_page(page: Rc<ServerPage>) -> Element {
    let owner = Rc::clone(&page);
    let config = UseTableSortableConfig::new(
        page.sort.borrow().clone(),
        EventHandler::new(move |next| owner.requests.borrow_mut().push(next)),
    );
    page.behavior.replace(Some(use_table_sortable(config)));
    let rows = page.rows.borrow().clone();
    rsx! {
        table { tbody {
            for score in rows {
                tr { td { "{score}" } }
            }
        } }
    }
}

#[test]
fn bare_behavior_requests_server_sort_without_locally_reordering_pages() {
    let page = Rc::new(ServerPage {
        rows: RefCell::new(vec![40, 10]),
        sort: RefCell::default(),
        requests: RefCell::default(),
        behavior: RefCell::default(),
    });
    let mut dom = VirtualDom::new_with_props(render_server_page, Rc::clone(&page));
    dom.rebuild_in_place();
    let original = render(&dom);
    assert!(original.find(">40<").unwrap() < original.find(">10<").unwrap());

    page.behavior
        .borrow()
        .as_ref()
        .expect("bare behavior rendered")
        .request_sort("score", false);
    assert_eq!(*page.requests.borrow(), vec![ascending()]);
    assert!(page.sort.borrow().is_empty());
    assert_eq!(render(&dom), original);

    // Accepting a sort changes behavior state, not the already loaded page.
    page.sort.replace(ascending());
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert_eq!(render(&dom), original);
    assert_eq!(*page.rows.borrow(), [40, 10]);

    // Only the caller's server response replaces the displayed rows. Deliberately
    // nonascending values catch an accidental local sort of the new page.
    page.rows.replace(vec![30, 20]);
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    let response = render(&dom);
    assert!(response.find(">30<").unwrap() < response.find(">20<").unwrap());
    assert!(!response.contains(">40<"));
    assert!(!response.contains(">10<"));
    assert_eq!(*page.requests.borrow(), vec![ascending()]);
}
