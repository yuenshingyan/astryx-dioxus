use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;

use super::{TableInfiniteScroll, TableLoadFailed, Trigger, use_table_infinite_scroll};
use crate::{Table, TableData, TablePlugins};

type LoadFuture = Pin<Box<dyn Future<Output = Result<(), TableLoadFailed>>>>;

#[derive(Clone, Copy, Default, PartialEq)]
struct Config {
    dataset: u32,
    table_revision: u32,
    callback_revision: u32,
    is_loading: bool,
}

#[derive(Clone, Copy, Default)]
enum Outcome {
    #[default]
    Pending,
    Reject,
    Throw,
    PollPanic,
}

#[derive(Default)]
struct Transport {
    result: Cell<Option<Result<(), TableLoadFailed>>>,
    waker: RefCell<Option<Waker>>,
    is_dropped: Cell<bool>,
}

impl Transport {
    fn finish(&self, result: Result<(), TableLoadFailed>) {
        self.result.set(Some(result));
        if let Some(waker) = self.waker.borrow_mut().take() {
            waker.wake();
        }
    }
}

struct BatchFuture(Rc<Transport>);

impl Future for BatchFuture {
    type Output = Result<(), TableLoadFailed>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(result) = self.0.result.take() {
            Poll::Ready(result)
        } else {
            *self.0.waker.borrow_mut() = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

impl Drop for BatchFuture {
    fn drop(&mut self) {
        self.0.is_dropped.set(true);
    }
}

#[derive(Clone, Default)]
struct Harness {
    config: Rc<Cell<Option<Signal<Config>>>>,
    plugin: Rc<Cell<Option<TableInfiniteScroll>>>,
    outcome: Rc<Cell<Outcome>>,
    transports: Rc<RefCell<Vec<Rc<Transport>>>>,
    calls: Rc<RefCell<Vec<u32>>>,
}

fn fixture() -> Element {
    let harness = use_context::<Harness>();
    let config = use_signal(Config::default);
    harness.config.set(Some(config));
    use_context_provider(|| config);
    let dataset = config().dataset;
    rsx! { Owner { key: "{dataset}" } }
}

#[component]
fn Owner() -> Element {
    let harness = use_context::<Harness>();
    let config = use_context::<Signal<Config>>()();
    let captured = harness.clone();
    let plugin = use_table_infinite_scroll(true, config.is_loading, move || -> LoadFuture {
        captured.calls.borrow_mut().push(config.callback_revision);
        match captured.outcome.get() {
            Outcome::Throw => panic!("test caller throws before returning its future"),
            Outcome::PollPanic => Box::pin(async {
                panic!("test caller panics during polling");
            }),
            Outcome::Reject => Box::pin(async { Err(TableLoadFailed) }),
            Outcome::Pending => {
                let transport = Rc::new(Transport::default());
                captured.transports.borrow_mut().push(Rc::clone(&transport));
                Box::pin(BatchFuture(transport))
            }
        }
    });
    harness.plugin.set(Some(plugin));
    rsx! {
        Table {
            key: "{config.table_revision}",
            data: TableData { header: None, rows: Vec::new(), body_modifier: None },
            plugins: TablePlugins { infinite_scroll: Some(plugin) },
        }
    }
}

fn drain(dom: &mut VirtualDom) {
    // Drain task wakeups, owner renders and post-render controlled commits.
    // No wall clock, executor, network, or automatic retry is involved.
    for _ in 0..12 {
        dom.render_immediate_to_vec();
    }
}

fn setup(outcome: Outcome) -> (VirtualDom, Harness) {
    let harness = Harness::default();
    harness.outcome.set(outcome);
    let mut dom = VirtualDom::new(fixture);
    dom.provide_root_context(harness.clone());
    dom.rebuild_in_place();
    drain(&mut dom);
    (dom, harness)
}

fn plugin(harness: &Harness) -> TableInfiniteScroll {
    harness
        .plugin
        .get()
        .expect("mounted fixture publishes hook")
}

fn update(dom: &mut VirtualDom, harness: &Harness, change: impl FnOnce(&mut Config)) {
    dom.in_runtime(|| {
        let mut signal = harness
            .config
            .get()
            .expect("mounted fixture publishes config");
        change(&mut signal.write());
    });
    drain(dom);
}

fn automatic(dom: &VirtualDom, plugin: TableInfiniteScroll) {
    dom.in_runtime(|| {
        let epoch = plugin.state.peek().epoch;
        plugin.invoke(Trigger::Automatic(epoch));
    });
}

#[test]
fn pending_callback_replacement_and_table_only_remount_do_not_reset_request() {
    let (mut dom, harness) = setup(Outcome::Pending);
    let original = plugin(&harness);
    automatic(&dom, original);
    drain(&mut dom);
    update(&mut dom, &harness, |config| {
        config.callback_revision = 9;
        config.table_revision += 1;
    });
    assert!(plugin(&harness) == original);
    dom.in_runtime(|| original.invoke(Trigger::Manual));
    automatic(&dom, original);
    assert_eq!(
        *harness.calls.borrow(),
        [0],
        "pending latch survives replacement"
    );
    harness.transports.borrow()[0].finish(Ok(()));
    drain(&mut dom);
    dom.in_runtime(|| original.invoke(Trigger::Manual));
    assert_eq!(
        *harness.calls.borrow(),
        [0, 9],
        "next request uses committed callback"
    );
}

#[test]
fn rejection_and_unwinding_panics_pause_until_a_gated_manual_success() {
    for outcome in [Outcome::Reject, Outcome::Throw, Outcome::PollPanic] {
        let (mut dom, harness) = setup(outcome);
        automatic(&dom, plugin(&harness));
        drain(&mut dom);
        update(&mut dom, &harness, |config| {
            config.callback_revision = 1;
            config.table_revision += 1;
            config.is_loading = true;
        });
        let current = plugin(&harness);
        dom.in_runtime(|| current.invoke(Trigger::Manual));
        automatic(&dom, current);
        assert_eq!(
            harness.calls.borrow().len(),
            1,
            "controlled busy blocks retry"
        );
        update(&mut dom, &harness, |config| config.is_loading = false);
        automatic(&dom, current);
        assert_eq!(
            harness.calls.borrow().len(),
            1,
            "replacement does not clear failure pause"
        );
        harness.outcome.set(Outcome::Pending);
        dom.in_runtime(|| current.invoke(Trigger::Manual));
        assert_eq!(*harness.calls.borrow(), [0, 1]);
        harness.transports.borrow()[0].finish(Ok(()));
        drain(&mut dom);
        automatic(&dom, current);
        assert_eq!(
            harness.calls.borrow().len(),
            3,
            "manual success resumes automatic loading"
        );
    }
}

#[test]
fn owner_reset_does_not_cancel_transport_or_accept_old_settlement() {
    let (mut dom, harness) = setup(Outcome::Pending);
    let old = plugin(&harness);
    automatic(&dom, old);
    drain(&mut dom);
    let transport = Rc::clone(&harness.transports.borrow()[0]);
    update(&mut dom, &harness, |config| config.dataset += 1);
    let new = plugin(&harness);
    assert!(
        old != new,
        "dataset key remounts the hook owner, not merely Table"
    );
    assert!(
        !transport.is_dropped.get(),
        "owner removal must not cancel caller transport"
    );
    automatic(&dom, new);
    drain(&mut dom);
    transport.finish(Err(TableLoadFailed));
    drain(&mut dom);
    assert!(
        transport.is_dropped.get(),
        "old caller work runs to completion after removal"
    );
    dom.in_runtime(|| {
        assert!(
            new.state.peek().is_busy(),
            "old rejection cannot release the new latch"
        );
        new.invoke(Trigger::Manual);
    });
    assert_eq!(harness.calls.borrow().len(), 2);
    harness.transports.borrow()[1].finish(Ok(()));
    drain(&mut dom);
    automatic(&dom, new);
    assert_eq!(
        harness.calls.borrow().len(),
        3,
        "old rejection cannot pause the new generation"
    );
}
