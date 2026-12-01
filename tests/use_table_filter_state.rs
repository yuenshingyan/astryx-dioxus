use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    TableFilterState, TableFilterValue, UseTableFilterStateResult, use_table_filter_state,
};

#[derive(Default)]
struct Probe {
    initial_state: RefCell<Option<TableFilterState>>,
    rendered_filters: RefCell<TableFilterState>,
    result: RefCell<Option<UseTableFilterStateResult>>,
}

impl Probe {
    fn mount(initial_state: Option<TableFilterState>) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(Self {
            initial_state: RefCell::new(initial_state),
            ..Self::default()
        });
        let mut dom = VirtualDom::new_with_props(render_probe, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn result(&self) -> UseTableFilterStateResult {
        self.result.borrow().expect("filter hook rendered")
    }
}

fn render_probe(probe: Rc<Probe>) -> Element {
    let result = use_table_filter_state(probe.initial_state.borrow().clone());
    probe
        .rendered_filters
        .replace(result.filters.read().clone());
    probe.result.replace(Some(result));
    rsx! {}
}

fn text(value: &str) -> TableFilterValue {
    TableFilterValue::Text(value.into())
}

#[test]
fn no_seed_starts_empty_and_updates_the_rendered_map() {
    let (probe, mut dom) = Probe::mount(None);
    assert!(probe.rendered_filters.borrow().is_empty());

    let state = probe.result();
    state
        .on_filter_change
        .call(("name".into(), Some(text("Alice"))));
    state
        .on_filter_change
        .call(("score".into(), Some(TableFilterValue::Number(0.0))));
    dom.render_immediate_to_vec();
    assert_eq!(
        *probe.rendered_filters.borrow(),
        TableFilterState::from([
            ("name".into(), text("Alice")),
            ("score".into(), TableFilterValue::Number(0.0))
        ]),
    );
}

#[test]
fn seed_is_mount_only_and_callbacks_stay_stable() {
    let tags = TableFilterValue::List(vec!["staff".into(), "admin".into()]);
    let seed = TableFilterState::from([
        ("status".into(), text("active")),
        ("tags".into(), tags.clone()),
    ]);
    let (probe, mut dom) = Probe::mount(Some(seed.clone()));
    let initial = probe.result();
    assert_eq!(*probe.rendered_filters.borrow(), seed);

    initial
        .on_filter_change
        .call(("status".into(), Some(text(""))));
    initial.on_filter_change.call(("absent".into(), None));
    probe.initial_state.replace(Some(TableFilterState::from([(
        "status".into(),
        text("later seed"),
    )])));
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate_to_vec();
    assert_eq!(
        *probe.rendered_filters.borrow(),
        TableFilterState::from([("status".into(), text("")), ("tags".into(), tags.clone())]),
    );
    let current = probe.result();
    assert_eq!(current.on_filter_change, initial.on_filter_change);
    assert_eq!(current.clear_all, initial.clear_all);

    initial.on_filter_change.call(("status".into(), None));
    dom.render_immediate_to_vec();
    assert_eq!(
        *probe.rendered_filters.borrow(),
        TableFilterState::from([("tags".into(), tags)])
    );

    current
        .on_filter_change
        .call(("owner".into(), Some(text("Alice"))));
    initial.clear_all.call(());
    dom.render_immediate_to_vec();
    assert!(probe.rendered_filters.borrow().is_empty());
}
