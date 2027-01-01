use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{ElementId, Mutation, Mutations};
use dioxus::html::{PlatformEventData, set_event_converter};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    RadioList, RadioListItem, SegmentedControl, SegmentedControlItem, SliderRange,
};

mod event_conversion;

use event_conversion::{TestEventConverter, TestFormData, TestMouseData};

fn listeners(mutations: &Mutations, event: &str) -> Vec<ElementId> {
    mutations
        .edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == event => Some(*id),
            _ => None,
        })
        .collect()
}

fn form_event(dom: &VirtualDom, target: ElementId, kind: &str, value: &str) {
    let data = TestFormData {
        value: value.to_owned(),
    };
    let event = Event::new(Rc::new(PlatformEventData::new(Box::new(data))), true);
    dom.runtime().handle_event(kind, event.into_any(), target);
}

fn click(dom: &VirtualDom, target: ElementId) {
    let data = TestMouseData;
    let event = Event::new(Rc::new(PlatformEventData::new(Box::new(data))), true);
    dom.runtime()
        .handle_event("click", event.into_any(), target);
}

type RadioRequests = Rc<RefCell<Vec<String>>>;
type RangeRequests = Rc<RefCell<Vec<(&'static str, [f64; 2])>>>;

#[test]
fn radio_change_requests_the_native_target_value_without_mutating_the_owner() {
    set_event_converter(Box::new(TestEventConverter));
    let requests = RadioRequests::default();
    let mut dom = VirtualDom::new_with_props(
        |requests: RadioRequests| {
            rsx! {
                form {
                    RadioList { label: "Delivery", value: "standard", html_name: "shipping",
                        on_change: move |value| requests.borrow_mut().push(value),
                        RadioListItem { value: "standard", label: "Standard" }
                        RadioListItem { value: "express", label: "Express" }
                        RadioListItem { value: "retired", label: "Retired", is_disabled: true }
                    }
                }
            }
        },
        requests.clone(),
    );
    let changes = listeners(&dom.rebuild_to_vec(), "change");
    assert_eq!(changes.len(), 3);
    form_event(&dom, changes[1], "change", "untrusted payload");
    form_event(&dom, changes[2], "change", "retired");
    assert_eq!(*requests.borrow(), ["express"]);
    let html = render(&dom);
    let checked: Vec<_> = html
        .split("<input ")
        .skip(1)
        .filter_map(|tag| tag.split('>').next())
        .filter(|tag| tag.contains(" checked"))
        .collect();
    assert_eq!(checked.len(), 1);
    assert!(checked[0].contains("value=\"standard\"") && checked[0].contains("name=\"shipping\""));
}

#[test]
fn range_accepts_atomic_reversal_reports_and_keeps_the_rendered_pair_controlled() {
    set_event_converter(Box::new(TestEventConverter));
    let requests = RangeRequests::default();
    let mut dom = VirtualDom::new_with_props(
        |requests: RangeRequests| {
            let ends = requests.clone();
            rsx! {
                SliderRange { label: "Range", value: [50.0, 50.0], html_name: "bounds",
                    on_change: move |value| requests.borrow_mut().push(("input", value)),
                    on_change_end: move |value| ends.borrow_mut().push(("change", value)),
                }
            }
        },
        requests.clone(),
    );
    let mutations = dom.rebuild_to_vec();
    let inputs = listeners(&mutations, "input");
    let changes = listeners(&mutations, "change");
    assert_eq!(inputs.len(), 3);
    assert_eq!(changes.len(), 3);
    for target in inputs {
        form_event(&dom, target, "input", "50,72.5");
        form_event(&dom, target, "input", "72.5,50");
    }
    for target in changes {
        form_event(&dom, target, "change", "50,72.5");
    }
    assert_eq!(
        *requests.borrow(),
        [("input", [50.0, 72.5]), ("change", [50.0, 72.5])]
    );
    let html = render(&dom);
    assert_eq!(html.matches("aria-valuenow=\"50\"").count(), 2);
    assert_eq!(html.matches("name=\"bounds\"").count(), 2);
}

#[test]
fn segment_native_click_respects_veto_disabled_and_already_selected_items() {
    set_event_converter(Box::new(TestEventConverter));
    let requests = RadioRequests::default();
    let mut dom = VirtualDom::new_with_props(
        |requests: RadioRequests| {
            rsx! {
                SegmentedControl { label: "View", value: "list",
                    on_change: move |value| requests.borrow_mut().push(value),
                    SegmentedControlItem { value: "list", label: "List" }
                    SegmentedControlItem { value: "grid", label: "Grid" }
                    SegmentedControlItem { value: "table", label: "Table",
                        onclick: |event: MouseEvent| event.prevent_default(),
                    }
                    SegmentedControlItem { value: "board", label: "Board", is_disabled: true }
                }
            }
        },
        requests.clone(),
    );
    let clicks = listeners(&dom.rebuild_to_vec(), "click");
    assert_eq!(clicks.len(), 4);
    for target in clicks {
        click(&dom, target);
    }
    assert_eq!(*requests.borrow(), ["grid"]);
    let html = render(&dom);
    let selected: Vec<_> = html
        .split("<button ")
        .skip(1)
        .filter_map(|tag| tag.split('>').next())
        .filter(|tag| tag.contains("aria-checked=\"true\""))
        .collect();
    assert_eq!(selected.len(), 1);
    assert!(selected[0].contains("data-value=\"list\""));
}
