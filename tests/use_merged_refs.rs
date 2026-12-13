use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{MergedRef, MergedRefsCallback, MountedRef, use_merged_refs};

#[path = "../examples/showcase/use_merged_refs.rs"]
mod showcase;

use showcase::UseMergedRefsExamples;

type RefSlots = [Option<MergedRef>; 6];
type Notices = Rc<RefCell<Vec<(usize, Option<Rc<MountedData>>)>>>;

#[derive(Clone, Default)]
struct Harness {
    slots: Rc<RefCell<RefSlots>>,
    rendered: Rc<RefCell<Option<(ScopeId, MergedRefsCallback)>>>,
}

impl Harness {
    fn callback(&self) -> MergedRefsCallback {
        let rendered = self.rendered.borrow();
        let (_, callback) = rendered.as_ref().expect("hook was rendered");
        callback.clone()
    }

    fn rerender(&self, dom: &mut VirtualDom) -> MergedRefsCallback {
        // Dioxus wraps the app in its own root scope. Invalidate the recorded
        // callback so each test step must actually rerender the hook's scope.
        let (scope, _) = self.rendered.take().expect("hook was rendered");
        dom.mark_dirty(scope);
        dom.render_immediate_to_vec();
        dom.process_events();
        self.callback()
    }
}

fn harness_app(harness: Harness) -> Element {
    let merged = use_merged_refs(harness.slots.borrow().clone());
    *harness.rendered.borrow_mut() = Some((current_scope_id(), merged));
    rsx! { button { "Target" } }
}

fn observer(notices: &Notices, number: usize) -> MergedRef {
    let notices = notices.clone();
    MergedRef::Callback(Rc::new(move |element| {
        notices.borrow_mut().push((number, element));
    }))
}

fn assert_notices(notices: &Notices, expected: &[(usize, bool)], target: &Rc<MountedData>) {
    let actual = notices.take();
    assert_eq!(actual.len(), expected.len());
    for ((number, element), &(expected_number, is_attached)) in actual.iter().zip(expected) {
        assert_eq!(*number, expected_number);
        assert_eq!(element.is_some(), is_attached);
        if let Some(element) = element {
            assert!(Rc::ptr_eq(element, target));
        }
    }
}

#[test]
fn merges_six_slots_and_only_rebinds_when_an_input_changes() {
    let harness = Harness::default();
    let objects: [MountedRef; 3] = std::array::from_fn(|_| MountedRef::default());
    let notices = Notices::default();
    *harness.slots.borrow_mut() = [
        Some(MergedRef::Object(objects[0].clone())),
        Some(observer(&notices, 1)),
        Some(MergedRef::Object(objects[1].clone())),
        Some(observer(&notices, 3)),
        Some(MergedRef::Object(objects[2].clone())),
        Some(observer(&notices, 5)),
    ];
    let mut dom = VirtualDom::new_with_props(harness_app, harness.clone());
    dom.rebuild_to_vec();
    assert!(objects.iter().all(|slot| slot.get().is_none()));
    assert!(notices.borrow().is_empty());

    let first = harness.callback();
    let target = Rc::new(MountedData::new(()));
    first(MountedEvent::new(target.clone(), false));
    assert!(
        objects
            .iter()
            .all(|slot| Rc::ptr_eq(&slot.get().expect("mounted object ref"), &target))
    );
    assert_notices(&notices, &[(1, true), (3, true), (5, true)], &target);

    assert!(Rc::ptr_eq(&first, &harness.rerender(&mut dom)));
    assert!(notices.borrow().is_empty());

    harness.slots.borrow_mut()[5] = Some(observer(&notices, 6));
    let second = harness.rerender(&mut dom);
    assert!(!Rc::ptr_eq(&first, &second));
    assert_notices(
        &notices,
        &[
            (1, false),
            (3, false),
            (5, false),
            (1, true),
            (3, true),
            (6, true),
        ],
        &target,
    );

    let replacement = MountedRef::default();
    harness.slots.borrow_mut()[0] = Some(MergedRef::Object(replacement.clone()));
    let third = harness.rerender(&mut dom);
    assert!(!Rc::ptr_eq(&second, &third));
    assert!(objects[0].get().is_none());
    let active_objects = [&replacement, &objects[1], &objects[2]];
    assert!(
        active_objects
            .iter()
            .all(|slot| Rc::ptr_eq(&slot.get().expect("rebound object ref"), &target))
    );
    assert_notices(
        &notices,
        &[
            (1, false),
            (3, false),
            (6, false),
            (1, true),
            (3, true),
            (6, true),
        ],
        &target,
    );

    harness.slots.borrow_mut()[5] = None;
    let fourth = harness.rerender(&mut dom);
    assert!(!Rc::ptr_eq(&third, &fourth));
    assert!(
        active_objects
            .iter()
            .all(|slot| Rc::ptr_eq(&slot.get().expect("object ref with an empty slot"), &target))
    );
    assert_notices(
        &notices,
        &[(1, false), (3, false), (6, false), (1, true), (3, true)],
        &target,
    );
    assert!(Rc::ptr_eq(&fourth, &harness.rerender(&mut dom)));
    assert!(notices.borrow().is_empty());

    first(MountedEvent::new(Rc::new(MountedData::new(())), false));
    assert!(
        notices.borrow().is_empty(),
        "stale callbacks must not reattach refs"
    );
    assert!(active_objects.iter().all(|slot| Rc::ptr_eq(
        &slot.get().expect("current object ref after stale callback"),
        &target,
    )));

    drop(dom);
    assert!(replacement.get().is_none());
    assert!(objects.iter().all(|slot| slot.get().is_none()));
    assert_notices(&notices, &[(1, false), (3, false)], &target);
}

#[test]
fn auto_grow_example_renders_a_named_textarea_without_mount_notifications() {
    let mut dom = VirtualDom::new(UseMergedRefsExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "useMergedRefs — AutoGrowTextArea",
        "Focus via forwarded ref</button>",
        "<textarea",
        "aria-label=\"Auto-growing message\"",
        "Example count: 0</p>",
        "id=\"merged-refs-notifications\"></span>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
