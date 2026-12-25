use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{ElementId, Mutation, Mutations};
use dioxus::html::{PlatformEventData, set_event_converter};
use dioxus::prelude::*;

use astryx_dioxus::{
    DateInput, DateInputEntryError, DateInputEntryErrorKind, DateInputPresentation, DateRangeInput,
    DateRangeStatusVariant, FieldStatusInput, InputStatusType, TimeInput, TimeInputPresentation,
};

mod event_conversion;

use event_conversion::{TestEventConverter, TestFormData};

fn input_listener(mutations: &Mutations) -> ElementId {
    mutations
        .edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
            _ => None,
        })
        .expect("the native input must remain the form event target")
}

fn edit(dom: &VirtualDom, input: ElementId, event: &str, value: &str) {
    let data = TestFormData {
        value: value.to_owned(),
    };
    let event_data = Event::new(Rc::new(PlatformEventData::new(Box::new(data))), true);
    dom.runtime()
        .handle_event(event, event_data.into_any(), input);
}

type Changes = Rc<RefCell<Vec<Option<String>>>>;
type DateErrors = Rc<RefCell<Vec<Option<DateInputEntryError>>>>;

#[test]
fn date_rejects_an_impossible_day_then_clears_the_error_and_emits_iso() {
    set_event_converter(Box::new(TestEventConverter));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let errors = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |(changes, errors): (Changes, DateErrors)| {
            rsx! {
                DateInput { label: "Arrival", presentation: DateInputPresentation::Popover,
                    on_change: move |date| changes.borrow_mut().push(date),
                    on_entry_error_change: move |error| errors.borrow_mut().push(error),
                }
            }
        },
        (changes.clone(), errors.clone()),
    );
    let input = input_listener(&dom.rebuild_to_vec());
    edit(&dom, input, "input", "Feb 29, 2027");
    assert!(changes.borrow().is_empty());
    assert_eq!(
        *errors.borrow(),
        [Some(DateInputEntryError {
            kind: DateInputEntryErrorKind::Nonexistent,
            text: "Feb 29, 2027".to_owned(),
            date: None,
        })]
    );
    edit(&dom, input, "input", "Feb 29, 2028");
    assert_eq!(*changes.borrow(), [Some("2028-02-29".to_owned())]);
    assert_eq!(errors.borrow().last(), Some(&None));
}

#[test]
fn native_time_rejects_out_of_range_input_and_deduplicates_native_change() {
    set_event_converter(Box::new(TestEventConverter));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let mut dom = VirtualDom::new_with_props(
        |changes: Changes| {
            rsx! {
                TimeInput { label: "Departure", min: "22:00", max: "02:00",
                    presentation: TimeInputPresentation::Native,
                    on_change: move |time| changes.borrow_mut().push(time),
                }
            }
        },
        changes.clone(),
    );
    let input = input_listener(&dom.rebuild_to_vec());
    edit(&dom, input, "input", "12:00");
    assert!(changes.borrow().is_empty());
    edit(&dom, input, "input", "00:30");
    edit(&dom, input, "change", "00:30");
    assert_eq!(*changes.borrow(), [Some("00:30".to_owned())]);
}

#[test]
fn range_trigger_and_status_button_keep_their_separate_descriptions() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DateRangeInput {
                id: "travel-range", label: "Travel dates", status_variant: DateRangeStatusVariant::Tooltip,
                status: FieldStatusInput {
                    status_type: InputStatusType::Error,
                    message: Some("Travel dates are unavailable".to_owned()),
                    message_id: Some("travel-error".to_owned()),
                },
                on_change: |_| -> () { panic!("rendering a status must not change the selection") },
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let tag = |marker: &str| {
        html.split('<')
            .filter_map(|element| element.split_once('>'))
            .map(|(attributes, _)| attributes)
            .find(|attributes| attributes.contains(marker))
            .unwrap_or_else(|| panic!("missing {marker}: {html}"))
    };
    let trigger = tag("id=\"travel-range\"");
    assert!(
        trigger.contains("aria-describedby=\"travel-error\""),
        "{trigger}"
    );
    assert!(trigger.contains("aria-invalid=\"true\""), "{trigger}");
    let status = tag("astryx-date-range-input__status-button");
    let tip = tag("role=\"tooltip\"");
    let tip_id = tip
        .split_once("id=\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    assert!(
        status.starts_with("button ") && status.contains("aria-label=\"Error\""),
        "{status}"
    );
    assert!(
        status.contains(&format!("aria-describedby=\"{tip_id}\"")),
        "{status}"
    );
    assert!(tip.contains("popover=\"manual\""), "{tip}");
    assert!(html.contains("id=\"travel-error\""));
    assert_eq!(
        html.matches(">Travel dates are unavailable<").count(),
        2,
        "{html}"
    );
}
