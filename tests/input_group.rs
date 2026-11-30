use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ElementSize, FieldStatusInput, InputGroup, InputStatusType, SizeProvider, TextInput,
};

#[test]
fn group_owns_name_and_state_and_inherits_size() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ElementSize::Large,
                InputGroup { label: "Search", id: "search-row", description: "Workspace only", is_label_hidden: true,
                    is_disabled: true, "aria-label": "Not the group name",
                    status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Incomplete".into()), message_id: Some("notice".into()) },
                    Button { label: "Search" }
                    InputGroup { label: "More", Button { label: "More" } }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "id=\"search-row\"",
        "role=\"group\"",
        "aria-labelledby=",
        "aria-describedby=",
        " notice\"",
        "id=\"notice\"",
        "data-status=\"warning\"",
        "data-label-hidden=\"true\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 4, "{html}");
    assert_eq!(html.matches("data-size=\"lg\"").count(), 4, "{html}");
    assert!(!html.contains("Not the group name"));
}

#[test]
fn group_provides_default_and_explicit_sizes_to_size_aware_inputs() {
    for (size, expected) in [
        (None, "md"),
        (Some(ElementSize::Small), "sm"),
        (Some(ElementSize::Large), "lg"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |size: Option<ElementSize>| {
                rsx! {
                    InputGroup { id: "size-row", label: "Price", size,
                        TextInput { label: "Amount", value: "", is_label_hidden: true }
                    }
                }
            },
            size,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        for marker in ["id=\"size-row\"", "class=\"astryx-text-input\""] {
            let tag = html
                .split('<')
                .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
                .find(|tag| tag.contains(marker))
                .unwrap_or_else(|| panic!("missing {marker}: {html}"));
            assert!(tag.contains(&format!("data-size=\"{expected}\"")), "{html}");
        }
    }
}

#[test]
fn group_passes_optionality_and_help_to_the_label() {
    for (is_optional, is_required) in [(false, false), (true, false), (false, true)] {
        let mut dom = VirtualDom::new_with_props(
            |(is_optional, is_required): (bool, bool)| {
                rsx! {
                    InputGroup { label: "Price", is_optional, is_required, label_tooltip: "Before tax",
                        Button { label: "Calculate" }
                    }
                }
            },
            (is_optional, is_required),
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert_eq!(html.contains("Optional</span>"), is_optional, "{html}");
        assert_eq!(html.contains("Required</span>"), is_required, "{html}");
        assert!(!html.contains("data-label-hidden"), "{html}");
        assert!(!html.contains("aria-disabled=\"true\""), "{html}");
        assert!(html.contains("aria-label=\"About Price\""), "{html}");
        assert!(html.contains("Before tax"), "{html}");
    }
}

#[test]
fn group_exposes_each_status_without_requiring_a_message() {
    for (severity, name) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |status_type: InputStatusType| {
                rsx! {
                    InputGroup { label: "Price", status: FieldStatusInput { status_type, message: None, message_id: None },
                        Button { label: "Calculate" }
                    }
                }
            },
            severity,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let attribute = format!("data-status=\"{name}\"");
        assert_eq!(html.matches(&attribute).count(), 1, "{html}");
        assert!(!html.contains("aria-describedby"), "{html}");
        assert!(!html.contains("data-variant=\"detached\""), "{html}");
    }
}

#[test]
fn re_enabling_group_restores_only_inherited_disabled_state() {
    let control = Rc::new(Cell::new(None));
    let mut dom = VirtualDom::new_with_props(
        |control: Rc<Cell<Option<Signal<bool>>>>| {
            let disabled = use_signal(|| false);
            control.set(Some(disabled));
            rsx! {
                InputGroup { id: "outer-row", label: "Search", is_disabled: disabled(),
                    InputGroup { id: "inner-row", label: "Filters",
                        Button { id: "apply", label: "Apply" }
                        Button { id: "reset", label: "Reset", is_disabled: true }
                        input { id: "query", "aria-label": "Query" }
                    }
                }
            }
        },
        Rc::clone(&control),
    );
    dom.rebuild_to_vec();
    let mut disabled = control.get().expect("mounted state control");

    for is_disabled in [false, true, false] {
        disabled.set(is_disabled);
        // Render the prop change, then the notifications from each of the two group providers.
        for _ in 0..3 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        let tag = |id: &str| {
            html.split('<')
                .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
                .find(|tag| tag.contains(&format!(" id=\"{id}\"")))
                .unwrap_or_else(|| panic!("missing {id}: {html}"))
        };
        for id in ["outer-row", "inner-row", "apply"] {
            assert_eq!(
                tag(id).contains("aria-disabled=\"true\""),
                is_disabled,
                "{id}, expected disabled={is_disabled}: {html}"
            );
        }
        assert!(tag("reset").contains("aria-disabled=\"true\""), "{html}");
        assert!(!tag("query").contains("disabled"), "{html}");
    }
}

#[test]
fn group_describes_the_row_with_description_then_detached_status() {
    for message_id in [None, Some(""), Some("not one-id"), Some("custom-status")] {
        let mut dom = VirtualDom::new_with_props(
            |message_id: Option<&str>| {
                rsx! {
                    InputGroup { label: "Search", description: "Workspace only",
                        status: FieldStatusInput {
                            status_type: InputStatusType::Warning,
                            message: Some("Incomplete".into()),
                            message_id: message_id.map(str::to_owned),
                        },
                        Button { label: "Search" }
                    }
                }
            },
            message_id,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let row_start = html.find("role=\"group\"").expect("group row");
        let (before_row, _) = html[..row_start].rsplit_once('<').expect("row opening tag");
        let (row_attrs, after_row) = html[before_row.len()..]
            .split_once('>')
            .expect("end of row opening tag");
        let (_, refs) = row_attrs
            .split_once("aria-describedby=\"")
            .expect("row description");
        let (refs, _) = refs.split_once('"').expect("end of description attribute");
        let ids: Vec<_> = refs.split_ascii_whitespace().collect();
        let [description_id, status_id] = ids.as_slice() else {
            panic!("expected one description ID and one status ID: {html}");
        };
        assert!(
            before_row.contains(&format!("id=\"{description_id}\"")),
            "{html}"
        );
        assert!(before_row.contains("Workspace only"), "{html}");
        let status_tag = after_row
            .split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .find(|tag| tag.contains("data-variant=\"detached\""))
            .expect("detached status after the row");
        assert!(
            status_tag.contains(&format!("id=\"{status_id}\"")),
            "{html}"
        );
        assert!(after_row.contains("Incomplete"), "{html}");
        if message_id == Some("custom-status") {
            assert_eq!(*status_id, "custom-status");
        }
    }
}
