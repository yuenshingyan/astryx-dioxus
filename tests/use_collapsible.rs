use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    CollapsibleBehavior, CollapsibleConfig, CollapsibleGroup, CollapsibleGroupValue,
    UseCollapsibleOptions, UseCollapsibleReturn, use_collapsible,
};

#[derive(Default)]
struct Probe {
    options: UseCollapsibleOptions,
    is_grouped: bool,
    updates: Cell<Option<Signal<UseCollapsibleOptions>>>,
    disclosure: Cell<Option<UseCollapsibleReturn>>,
    other_disclosure: Cell<Option<UseCollapsibleReturn>>,
    changes: RefCell<Vec<bool>>,
    group_changes: RefCell<Vec<CollapsibleGroupValue>>,
}

impl Probe {
    fn mount(self) -> (Rc<Self>, VirtualDom) {
        let probe = Rc::new(self);
        let mut dom = VirtualDom::new_with_props(fixture, Rc::clone(&probe));
        dom.rebuild_in_place();
        (probe, dom)
    }

    fn disclosure(&self) -> UseCollapsibleReturn {
        self.disclosure.get().expect("disclosure rendered")
    }

    fn is_other_open(&self) -> bool {
        self.other_disclosure
            .get()
            .expect("other item rendered")
            .is_open
    }

    fn update(&self, options: UseCollapsibleOptions, dom: &mut VirtualDom) {
        self.updates.get().expect("fixture mounted").set(options);
        dom.render_immediate_to_vec();
    }

    fn toggle(&self, dom: &mut VirtualDom) {
        self.disclosure().toggle.call(());
        dom.render_immediate_to_vec();
    }
}

fn fixture(probe: Rc<Probe>) -> Element {
    use_context_provider(|| Rc::clone(&probe));
    if probe.is_grouped {
        rsx! {
            CollapsibleGroup {
                default_value: CollapsibleGroupValue::Single(Some("other".into())),
                on_change: move |next| probe.group_changes.borrow_mut().push(next),
                DisclosureProbe {}
                OtherDisclosureProbe {}
            }
        }
    } else {
        rsx! { DisclosureProbe {} }
    }
}

#[component]
fn DisclosureProbe() -> Element {
    let probe = use_context::<Rc<Probe>>();
    let options = use_signal(|| probe.options.clone());
    probe.updates.set(Some(options));
    let notify = Rc::clone(&probe);
    let on_open_change = Some(use_callback(move |next| {
        notify.changes.borrow_mut().push(next)
    }));
    let mut current = options();
    match &mut current.is_collapsible {
        CollapsibleBehavior::Config(
            CollapsibleConfig::Controlled {
                on_open_change: handler,
                ..
            }
            | CollapsibleConfig::Uncontrolled {
                on_open_change: handler,
                ..
            },
        ) => *handler = on_open_change,
        CollapsibleBehavior::Enabled | CollapsibleBehavior::Disabled => {}
    }
    probe.disclosure.set(Some(use_collapsible(current)));
    rsx! {}
}

#[component]
fn OtherDisclosureProbe() -> Element {
    let probe = use_context::<Rc<Probe>>();
    let disclosure = use_collapsible(UseCollapsibleOptions {
        is_collapsible: uncontrolled(false),
        value: Some("other".into()),
    });
    probe.other_disclosure.set(Some(disclosure));
    rsx! {}
}

fn uncontrolled(default_is_open: bool) -> CollapsibleBehavior {
    CollapsibleBehavior::Config(CollapsibleConfig::Uncontrolled {
        default_is_open,
        on_open_change: None,
    })
}

fn controlled(is_open: bool) -> CollapsibleBehavior {
    CollapsibleBehavior::Config(CollapsibleConfig::Controlled {
        is_open,
        on_open_change: None,
    })
}

#[test]
fn boolean_modes_report_enablement_independently_of_open_state() {
    for is_enabled in [false, true] {
        let (probe, mut dom) = Probe {
            options: UseCollapsibleOptions {
                is_collapsible: is_enabled.into(),
                ..Default::default()
            },
            ..Default::default()
        }
        .mount();
        assert_eq!(probe.disclosure().is_enabled, is_enabled);
        assert!(probe.disclosure().is_open);
        // Enablement governs the caller's controls, not the headless action.
        for expected_open in [false, true] {
            probe.toggle(&mut dom);
            assert_eq!(probe.disclosure().is_open, expected_open);
            assert_eq!(probe.disclosure().is_enabled, is_enabled);
        }
    }
}

#[test]
fn uncontrolled_toggle_updates_state_and_notifies_without_reapplying_defaults() {
    let (probe, mut dom) = Probe {
        options: UseCollapsibleOptions {
            is_collapsible: uncontrolled(false),
            value: Some("standalone".into()),
        },
        ..Default::default()
    }
    .mount();
    assert!(probe.disclosure().is_enabled);
    assert!(!probe.disclosure().is_open);
    probe.update(
        UseCollapsibleOptions {
            is_collapsible: uncontrolled(true),
            ..probe.options.clone()
        },
        &mut dom,
    );
    assert!(!probe.disclosure().is_open);
    probe.toggle(&mut dom);
    assert!(probe.disclosure().is_open);
    probe.toggle(&mut dom);
    assert!(!probe.disclosure().is_open);
    assert_eq!(*probe.changes.borrow(), [true, false]);
}

#[test]
fn controlled_toggle_requests_changes_but_only_the_owner_sets_open_state() {
    let (probe, mut dom) = Probe {
        options: UseCollapsibleOptions {
            is_collapsible: controlled(false),
            ..Default::default()
        },
        ..Default::default()
    }
    .mount();
    assert!(probe.disclosure().is_enabled);
    assert!(!probe.disclosure().is_open);
    probe.toggle(&mut dom);
    assert!(!probe.disclosure().is_open);
    assert_eq!(*probe.changes.borrow(), [true]);
    probe.update(
        UseCollapsibleOptions {
            is_collapsible: controlled(true),
            ..Default::default()
        },
        &mut dom,
    );
    assert!(probe.disclosure().is_open);
    probe.toggle(&mut dom);
    assert!(probe.disclosure().is_open);
    assert_eq!(*probe.changes.borrow(), [true, false]);
}

#[test]
fn group_without_a_value_keeps_the_local_default_and_notification() {
    let (probe, mut dom) = Probe {
        options: UseCollapsibleOptions {
            is_collapsible: uncontrolled(false),
            value: None,
        },
        is_grouped: true,
        ..Default::default()
    }
    .mount();
    assert!(!probe.disclosure().is_open);
    assert!(probe.is_other_open());
    probe.toggle(&mut dom);
    assert!(probe.disclosure().is_open);
    assert!(probe.is_other_open());
    assert_eq!(*probe.changes.borrow(), [true]);
    assert!(probe.group_changes.borrow().is_empty());
}

#[test]
fn group_owns_value_bound_items_and_ignores_standalone_configuration() {
    for behavior in [controlled(true), uncontrolled(false)] {
        let (probe, mut dom) = Probe {
            options: UseCollapsibleOptions {
                is_collapsible: behavior,
                value: Some("item".into()),
            },
            is_grouped: true,
            ..Default::default()
        }
        .mount();
        assert!(!probe.disclosure().is_open);
        assert!(probe.is_other_open(), "group selection beats local default");
        // The first pass renders the group; the second delivers its context
        // signal update to the disclosure probe.
        for expected_open in [true, false] {
            probe.toggle(&mut dom);
            dom.render_immediate_to_vec();
            assert_eq!(probe.disclosure().is_open, expected_open);
            assert!(!probe.is_other_open());
        }
        assert!(probe.changes.borrow().is_empty());
        assert!(
            matches!(&probe.group_changes.borrow()[..], [CollapsibleGroupValue::Single(Some(value)), CollapsibleGroupValue::Single(None)] if value == "item")
        );

        probe.update(
            UseCollapsibleOptions {
                is_collapsible: uncontrolled(false),
                value: None,
            },
            &mut dom,
        );
        assert!(
            probe.disclosure().is_open,
            "local default was ignored at mount"
        );
        probe.toggle(&mut dom);
        assert!(!probe.disclosure().is_open);
        assert_eq!(*probe.changes.borrow(), [false]);
        assert_eq!(probe.group_changes.borrow().len(), 2);
    }
}
