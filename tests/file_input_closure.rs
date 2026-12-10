use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{FieldStatusInput, FileInput, InputStatusType};

fn render_input(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn defaults_are_compact_single_visible_enabled_idle_and_unmarked() {
    let html = render_input(|| rsx! { FileInput { label: "Evidence" } });
    let input = html
        .split('<')
        .find(|tag| tag.starts_with("input "))
        .unwrap();
    assert!(html.contains("data-mode=\"input\""), "{html}");
    assert!(html.contains(">Evidence</label>"), "{html}");
    assert!(html.contains(">Choose file</span>"), "{html}");
    for fragment in [
        " multiple",
        " required",
        " disabled",
        "aria-busy",
        "aria-disabled",
        "aria-invalid",
    ] {
        assert!(!input.contains(fragment), "{input}");
    }
    for fragment in [
        "data-label-hidden=\"true\"",
        "Optional",
        "Required",
        "astryx-spinner",
        "data-loading=\"true\"",
        "data-disabled=\"true\"",
    ] {
        assert!(!html.contains(fragment), "{html}");
    }
}

#[test]
fn optional_takes_precedence_over_required_in_all_flag_combinations() {
    for (is_optional, is_required) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut dom = VirtualDom::new_with_props(
            |element: Element| element,
            rsx! { FileInput { label: "Evidence", is_optional, is_required } },
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let input = html
            .split('<')
            .find(|tag| tag.starts_with("input "))
            .unwrap();
        let has_required = is_required && !is_optional;
        assert_eq!(input.contains(" required"), has_required, "{html}");
        assert_eq!(html.contains("Optional"), is_optional, "{html}");
        assert_eq!(html.contains("Required"), has_required, "{html}");
        assert_eq!(input.contains("aria-describedby="), has_required, "{html}");
    }
}

#[test]
fn each_status_supports_an_optional_message_and_only_error_is_invalid() {
    for (status_type, expected) in [
        (InputStatusType::Error, "error"),
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Success, "success"),
    ] {
        for message in [None, Some("Review evidence".to_owned())] {
            let has_message = message.is_some();
            let mut dom = VirtualDom::new_with_props(
                |element: Element| element,
                rsx! { FileInput { label: "Evidence",
                    status: FieldStatusInput { status_type, message, message_id: Some("evidence-feedback".into()) },
                } },
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let input = html
                .split('<')
                .find(|tag| tag.starts_with("input "))
                .unwrap();
            assert!(
                html.contains(&format!("data-status=\"{expected}\"")),
                "{html}"
            );
            assert_eq!(
                input.contains("aria-invalid=\"true\""),
                status_type == InputStatusType::Error,
                "{input}"
            );
            assert_eq!(
                input.contains("aria-describedby=\"evidence-feedback\""),
                has_message,
                "{input}"
            );
            assert_eq!(
                html.contains("id=\"evidence-feedback\""),
                has_message,
                "{html}"
            );
            assert_eq!(html.contains("Review evidence"), has_message, "{html}");
        }
    }
}

#[test]
fn placeholders_follow_multiplicity_unless_caller_overrides_them() {
    for (is_multiple, placeholder, expected) in [
        (false, None, "Choose file"),
        (true, None, "Choose files"),
        (false, Some("Choose evidence".to_owned()), "Choose evidence"),
        (true, Some("Choose evidence".to_owned()), "Choose evidence"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |element: Element| element,
            rsx! { FileInput { label: "Evidence", is_multiple, placeholder } },
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains(&format!(">{expected}</span>")), "{html}");
        assert!(html.contains("aria-label=\"Evidence\""), "{html}");
        assert_eq!(html.contains(" multiple"), is_multiple, "{html}");
    }
}

#[test]
fn hidden_label_and_description_keep_their_accessible_associations() {
    let html = render_input(|| {
        rsx! {
            FileInput { label: "Evidence", is_label_hidden: true,
                description: "Attach the original document.",
                label_tooltip: "Only local files are selected.",
                accept: "application/x-vendor-custom,.unlisted,image/*",
            }
        }
    });
    let input = html
        .split('<')
        .find(|tag| tag.starts_with("input "))
        .unwrap();
    let id = input
        .split("id=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("for=\"{id}\"")), "{html}");
    assert!(html.contains("data-label-hidden=\"true\""), "{html}");
    assert!(input.contains("aria-label=\"Evidence\""), "{input}");
    let described_by = input
        .split("aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("id=\"{described_by}\"")), "{html}");
    assert!(html.contains("Attach the original document."), "{html}");
    assert!(html.contains("Only local files are selected."), "{html}");
    assert!(
        input.contains("accept=\"application/x-vendor-custom,.unlisted,image/*\""),
        "{input}"
    );
    assert!(!input.contains("directory"), "{input}");
}
