use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{CheckboxIndicatorState, CheckboxList, CheckboxListItem};

fn attribute<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    html.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

#[test]
fn omitted_group_flags_leave_a_visible_label_and_editable_standalone_rows() {
    let html = render_element(rsx! {
        CheckboxList { label: "Delivery channels",
            CheckboxListItem { label: "Email", is_checked: CheckboxIndicatorState::Checked }
            CheckboxListItem { label: "SMS" }
        }
    });
    assert!(html.contains("data-density=\"balanced\""), "{html}");
    assert!(!html.contains("data-dividers="), "{html}");
    assert!(!html.contains("field-label__marker"), "{html}");
    let group = html.split_once(" role=\"group\"").unwrap().1;
    let label_id = attribute(group.split('>').next().unwrap(), "aria-labelledby").unwrap();
    let label = html.split_once(&format!("id=\"{label_id}\"")).unwrap().1;
    assert!(
        label
            .split_once('<')
            .unwrap()
            .0
            .ends_with(">Delivery channels"),
        "{html}"
    );
    // Row checkboxes intentionally hide their native labels; only the group label is visible.
    let label_attributes = label.split('>').next().unwrap();
    assert_eq!(
        attribute(label_attributes, "data-label-hidden"),
        None,
        "{html}"
    );
    let inputs: Vec<_> = html
        .split("<input")
        .skip(1)
        .map(|input| input.split('>').next().unwrap())
        .collect();
    assert_eq!(inputs.len(), 2, "{html}");
    assert_eq!(attribute(inputs[0], "data-checked"), Some("true"));
    assert_eq!(attribute(inputs[1], "data-checked"), Some("false"));
    for input in inputs {
        for absent in ["aria-disabled", "aria-readonly", "aria-invalid"] {
            assert_eq!(attribute(input, absent), None, "{input}");
        }
        assert!(
            !input.contains(" required") && !input.contains(" readonly"),
            "{input}"
        );
    }
    assert!(!html.contains("data-variant=\"detached\""), "{html}");
}
