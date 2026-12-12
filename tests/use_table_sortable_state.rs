use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::slice::from_ref;

use dioxus::prelude::*;

use astryx_dioxus::{
    TableSortDirection, TableSortEntry, TableSortOwnership, TableSortState, TableSortValue,
    UseTableSortableConfig, UseTableSortableStateConfig, UseTableSortableStateResult,
    use_table_sortable, use_table_sortable_state,
};

#[derive(Clone, Copy)]
enum Status {
    Queued,
    Running,
    Complete,
}

impl Status {
    fn rank(self) -> u8 {
        match self {
            Self::Queued => 0,
            Self::Running => 1,
            Self::Complete => 2,
        }
    }
}

#[derive(Clone, Copy)]
struct Row(&'static str, Option<f64>, Status);

const ROWS: [Row; 6] = [
    Row("ten", Some(10.0), Status::Complete),
    Row("null", None, Status::Queued),
    Row("two-a", Some(2.0), Status::Running),
    Row("nan", Some(f64::NAN), Status::Queued),
    Row("two-b", Some(2.0), Status::Complete),
    Row("negative", Some(-2.0), Status::Running),
];

fn entry(key: &str, direction: TableSortDirection) -> TableSortEntry {
    TableSortEntry {
        sort_key: key.into(),
        direction,
    }
}

fn names(data: &[Row]) -> Vec<&str> {
    data.iter().map(|row| row.0).collect()
}

struct Probe {
    data: RefCell<Rc<[Row]>>,
    seed: RefCell<TableSortState>,
    controlled: RefCell<Option<TableSortState>>,
    requested: RefCell<TableSortState>,
    is_multi_sort_enabled: bool,
    allow_unsorted_state: bool,
    comparisons: Rc<Cell<usize>>,
    result: RefCell<Option<UseTableSortableStateResult<Row>>>,
}

impl Probe {
    fn mount(
        seed: TableSortState,
        is_multi_sort_enabled: bool,
        allow_unsorted_state: bool,
    ) -> (Rc<Self>, VirtualDom) {
        Self::mount_with_controlled(seed, None, is_multi_sort_enabled, allow_unsorted_state)
    }

    fn mount_with_controlled(
        seed: TableSortState,
        controlled: Option<TableSortState>,
        is_multi_sort_enabled: bool,
        allow_unsorted_state: bool,
    ) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(Self {
            data: RefCell::new(ROWS.into()),
            seed: RefCell::new(seed),
            controlled: RefCell::new(controlled),
            requested: RefCell::new(Vec::new()),
            is_multi_sort_enabled,
            allow_unsorted_state,
            comparisons: Rc::default(),
            result: RefCell::default(),
        });
        let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn assert_sort(&self, sort: &[TableSortEntry], expected: &[&str]) {
        let result = self.result.borrow();
        let result = result.as_ref().expect("sort hook rendered");
        assert_eq!(result.sort, sort);
        assert_eq!(names(&result.sorted_data), expected);
    }

    fn click(&self, dom: &mut VirtualDom, key: &str, is_shift_pressed: bool) {
        let config = self
            .result
            .borrow()
            .as_ref()
            .expect("sort hook rendered")
            .sort_config
            .clone();
        use_table_sortable(config).request_sort(key, is_shift_pressed);
        dom.render_immediate_to_vec();
    }
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let mut config =
        UseTableSortableStateConfig::new(Rc::clone(&probe.data.borrow()), |row, key| match key {
            "score" => row
                .1
                .map_or(TableSortValue::Missing, TableSortValue::Number),
            _ => TableSortValue::Missing,
        });
    config.ownership = if let Some(sort) = probe.controlled.borrow().clone() {
        let owner = Rc::clone(&probe);
        TableSortOwnership::Controlled {
            sort,
            on_sort_change: EventHandler::new(move |next| {
                owner.requested.replace(next);
            }),
        }
    } else if !probe.seed.borrow().is_empty() {
        TableSortOwnership::Uncontrolled {
            default_sort: probe.seed.borrow().clone(),
        }
    } else {
        TableSortOwnership::default()
    };
    if probe.is_multi_sort_enabled {
        config.is_multi_sort_enabled = true;
    }
    if !probe.allow_unsorted_state {
        config.allow_unsorted_state = false;
    }
    let comparisons = Rc::clone(&probe.comparisons);
    config.comparators.insert(
        "status".into(),
        Rc::new(move |a, b| {
            comparisons.set(comparisons.get() + 1);
            a.2.rank().cmp(&b.2.rank())
        }),
    );
    probe.result.replace(Some(use_table_sortable_state(config)));
    rsx! {}
}

#[test]
fn default_local_sort_cycles_without_mutating_data_and_keeps_ties_stable() {
    let (probe, mut dom) = Probe::mount(vec![], false, true);
    let original = names(&ROWS);
    probe.assert_sort(&[], &original);
    {
        let result = probe.result.borrow();
        let config = &result.as_ref().expect("sort hook rendered").sort_config;
        assert!(config.allow_unsorted_state);
        assert!(!config.is_multi_sort_enabled);
    }
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Ascending)],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Descending)],
        &["null", "nan", "ten", "two-a", "two-b", "negative"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(&[], &original);
    assert_eq!(names(&probe.data.borrow()), original);
    for (actual, expected) in probe.data.borrow().iter().zip(ROWS.iter()) {
        assert_eq!(actual.0, expected.0);
        assert_eq!(actual.1.map(f64::to_bits), expected.1.map(f64::to_bits));
        assert_eq!(actual.2.rank(), expected.2.rank());
    }
}

#[test]
fn controlled_state_overrides_local_seed_and_waits_for_the_caller() {
    let ascending = entry("score", TableSortDirection::Ascending);
    let descending = entry("score", TableSortDirection::Descending);
    let (probe, mut dom) = Probe::mount(vec![ascending.clone()], false, false);
    probe.seed.replace(vec![descending.clone()]);
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    probe.assert_sort(
        from_ref(&ascending),
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );

    probe.controlled.replace(Some(vec![descending.clone()]));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    let reversed = ["null", "nan", "ten", "two-a", "two-b", "negative"];
    probe.assert_sort(from_ref(&descending), &reversed);
    probe.click(&mut dom, "score", false);
    probe.assert_sort(&[descending], &reversed);
    assert_eq!(*probe.requested.borrow(), vec![ascending]);
    probe.controlled.replace(Some(vec![]));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    probe.assert_sort(&[], &names(&ROWS));
}

#[test]
fn controlled_initial_sort_ignores_seed_and_emits_without_applying_requests() {
    let ascending = entry("score", TableSortDirection::Ascending);
    let descending = entry("score", TableSortDirection::Descending);
    let (probe, mut dom) =
        Probe::mount_with_controlled(vec![descending], Some(vec![]), false, true);
    probe.assert_sort(&[], &names(&ROWS));
    probe.click(&mut dom, "score", false);
    assert_eq!(*probe.requested.borrow(), vec![ascending.clone()]);
    probe.assert_sort(&[], &names(&ROWS));

    probe.controlled.replace(Some(vec![ascending.clone()]));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    probe.assert_sort(
        &[ascending],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
}

#[test]
fn managed_disallow_unsorted_cycles_back_to_ascending() {
    let (probe, mut dom) = Probe::mount(vec![], false, false);
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Ascending)],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Descending)],
        &["null", "nan", "ten", "two-a", "two-b", "negative"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Ascending)],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
    assert_eq!(TableSortDirection::Ascending.as_str(), "ascending");
    assert_eq!(TableSortDirection::Descending.as_str(), "descending");
}

#[test]
fn multi_sort_steps_primary_in_place_and_plain_click_replaces_all_keys() {
    let score = entry("score", TableSortDirection::Ascending);
    let status = entry("status", TableSortDirection::Ascending);
    let (probe, mut dom) = Probe::mount(vec![score], true, true);
    probe.click(&mut dom, "status", true);
    probe.click(&mut dom, "score", true);
    probe.assert_sort(
        &[
            entry("score", TableSortDirection::Descending),
            status.clone(),
        ],
        &["null", "nan", "ten", "two-a", "two-b", "negative"],
    );
    probe.click(&mut dom, "score", true);
    probe.assert_sort(
        from_ref(&status),
        &["null", "nan", "two-a", "negative", "ten", "two-b"],
    );
    probe.click(&mut dom, "score", true);
    probe.assert_sort(
        &[status, entry("score", TableSortDirection::Ascending)],
        &["null", "nan", "negative", "two-a", "two-b", "ten"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Descending)],
        &["null", "nan", "ten", "two-a", "two-b", "negative"],
    );
}

#[test]
fn custom_status_order_is_a_tiebreaker_and_apply_sort_reuses_it() {
    let score = entry("score", TableSortDirection::Ascending);
    let (probe, mut dom) = Probe::mount(vec![score.clone()], true, true);
    probe.click(&mut dom, "status", true);
    probe.assert_sort(
        &[
            score.clone(),
            entry("status", TableSortDirection::Ascending),
        ],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
    probe.click(&mut dom, "status", true);
    probe.assert_sort(
        &[
            score.clone(),
            entry("status", TableSortDirection::Descending),
        ],
        &["negative", "two-b", "two-a", "ten", "null", "nan"],
    );
    let siblings = [
        Row("running", Some(4.0), Status::Running),
        Row("complete", Some(4.0), Status::Complete),
        Row("queued", Some(0.0), Status::Queued),
    ];
    let sibling_data: Rc<[Row]> = siblings.into();
    let sorted = probe
        .result
        .borrow()
        .as_ref()
        .expect("sort hook rendered")
        .apply_sort(Rc::clone(&sibling_data));
    assert_eq!(names(&sorted), ["queued", "complete", "running"]);
    assert_eq!(names(&sibling_data), ["running", "complete", "queued"]);
    probe.click(&mut dom, "status", true);
    probe.assert_sort(
        &[score],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
}

#[test]
fn stable_data_and_sort_reuse_the_copy_but_replacing_data_resorts() {
    let (probe, mut dom) = Probe::mount(
        vec![entry("status", TableSortDirection::Ascending)],
        false,
        true,
    );
    let sorted_data = || {
        Rc::clone(
            &probe
                .result
                .borrow()
                .as_ref()
                .expect("sort hook rendered")
                .sorted_data,
        )
    };
    let first = sorted_data();
    assert!(!Rc::ptr_eq(&first, &probe.data.borrow()));
    assert_eq!(
        names(&first),
        ["null", "nan", "two-a", "negative", "ten", "two-b"]
    );
    assert!(probe.comparisons.get() > 0);
    probe.comparisons.set(0);
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert!(Rc::ptr_eq(&first, &sorted_data()));
    assert_eq!(probe.comparisons.get(), 0);
    probe.data.replace([ROWS[0], ROWS[1]].into());
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert_eq!(names(&sorted_data()), ["null", "ten"]);
    assert!(probe.comparisons.get() > 0);
}

#[test]
fn apply_sort_handles_unsorted_subsets_and_independent_sibling_groups() {
    let (probe, mut dom) = Probe::mount(vec![], false, true);
    let subset: Rc<[Row]> = [ROWS[4], ROWS[2], ROWS[0]].into();
    {
        let result = probe.result.borrow();
        let result = result.as_ref().expect("sort hook rendered");
        assert!(Rc::ptr_eq(&result.sorted_data, &probe.data.borrow()));
        assert!(Rc::ptr_eq(&result.apply_sort(Rc::clone(&subset)), &subset));
    }
    probe.click(&mut dom, "score", false);
    {
        let result = probe.result.borrow();
        let result = result.as_ref().expect("sort hook rendered");
        assert_eq!(result.sort_config.sort, result.sort);
        let sorted = result.apply_sort(Rc::clone(&subset));
        assert!(!Rc::ptr_eq(&sorted, &subset));
        // Ties follow this subset's order, not the full data set's order.
        assert_eq!(names(&sorted), ["two-b", "two-a", "ten"]);
        assert_eq!(names(&subset), ["two-b", "two-a", "ten"]);
        let siblings: Rc<[Row]> = [ROWS[0], ROWS[1], ROWS[5]].into();
        assert_eq!(
            names(&result.apply_sort(Rc::clone(&siblings))),
            ["negative", "ten", "null"]
        );
        assert_eq!(names(&siblings), ["ten", "null", "negative"]);
        let empty: Rc<[Row]> = Vec::new().into();
        assert!(result.apply_sort(empty).is_empty());
    }
    probe.click(&mut dom, "score", false);
    let result = probe.result.borrow();
    let result = result.as_ref().expect("sort hook rendered");
    assert_eq!(result.sort_config.sort, result.sort);
    assert_eq!(
        names(&result.apply_sort(Rc::clone(&subset))),
        ["ten", "two-b", "two-a"]
    );
    assert_eq!(names(&subset), ["two-b", "two-a", "ten"]);
}

#[test]
fn custom_status_rank_overrides_missing_accessor_and_reverses_only_its_key() {
    let (probe, mut dom) = Probe::mount(
        vec![entry("status", TableSortDirection::Ascending)],
        false,
        true,
    );
    // The accessor returns Missing for status; only the per-key comparator can
    // produce rank order. Equal ranks still retain their original input order.
    probe.assert_sort(
        &[entry("status", TableSortDirection::Ascending)],
        &["null", "nan", "two-a", "negative", "ten", "two-b"],
    );
    probe.click(&mut dom, "status", false);
    probe.assert_sort(
        &[entry("status", TableSortDirection::Descending)],
        &["ten", "two-b", "two-a", "negative", "null", "nan"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Ascending)],
        &["negative", "two-a", "two-b", "ten", "null", "nan"],
    );
}

#[test]
fn missing_null_and_undefined_representations_and_nan_are_stable_in_both_directions() {
    let (probe, mut dom) = Probe::mount(vec![], false, true);
    // Rust represents both null and undefined with TableSortValue::Missing.
    probe.data.replace(
        [
            Row("undefined", None, Status::Queued),
            Row("ten", Some(10.0), Status::Queued),
            Row("nan", Some(f64::NAN), Status::Queued),
            Row("null", None, Status::Queued),
            Row("two", Some(2.0), Status::Queued),
        ]
        .into(),
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Ascending)],
        &["two", "ten", "undefined", "nan", "null"],
    );
    probe.click(&mut dom, "score", false);
    probe.assert_sort(
        &[entry("score", TableSortDirection::Descending)],
        &["undefined", "nan", "null", "ten", "two"],
    );
    assert_eq!(
        names(&probe.data.borrow()),
        ["undefined", "ten", "nan", "null", "two"]
    );
}

#[test]
fn shift_defaults_to_replacement_and_bare_behavior_does_not_clear() {
    let score = entry("score", TableSortDirection::Ascending);
    let status = entry("status", TableSortDirection::Ascending);
    let (probe, mut dom) = Probe::mount(vec![score.clone()], false, true);
    probe.click(&mut dom, "status", true);
    probe.assert_sort(
        &[status],
        &["null", "nan", "two-a", "negative", "ten", "two-b"],
    );

    let render = move |probe: Rc<Probe>| -> Element {
        let owner = Rc::clone(&probe);
        let config = UseTableSortableConfig::new(
            vec![entry("score", TableSortDirection::Descending)],
            EventHandler::new(move |next| {
                owner.requested.replace(next);
            }),
        );
        use_table_sortable(config).request_sort("score", false);
        rsx! {}
    };
    let mut bare = VirtualDom::new_with_props(render, Rc::clone(&probe));
    bare.rebuild_in_place();
    assert_eq!(*probe.requested.borrow(), vec![score]);
}
