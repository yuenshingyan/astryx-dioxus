use dioxus::html::FileData;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    FieldStatusInput, FileInput, FileInputProps, FormLayout, FormLayoutDirection, InputGroup,
    InputStatusType,
};

fn render_file_inputs(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

fn input_tag(html: &str) -> &str {
    html.split('<')
        .find(|tag| tag.starts_with("input "))
        .expect("expected a native file input")
}

#[test]
fn loading_keeps_the_native_file_input_available_to_the_form() {
    let html = render_file_inputs(|| {
        rsx! {
            form {
                FileInput { label: "Attachment", html_name: "attachment", is_required: true, is_loading: true }
            }
        }
    });
    let input = input_tag(&html);

    for fragment in [
        "type=\"file\"",
        "name=\"attachment\"",
        " required",
        "aria-busy=\"true\"",
    ] {
        assert!(input.contains(fragment), "{input}");
    }
    for fragment in [" disabled", " tabindex=", " form="] {
        assert!(!input.contains(fragment), "{input}");
    }
}

#[test]
fn controlled_multiple_uses_its_own_value_shape_and_accessible_label() {
    let html = render_file_inputs(|| {
        rsx! {
            FileInput { label: "Documents", is_label_hidden: true, is_optional: true, is_required: true,
                selection: FileInputProps::multiple_selection(Vec::<FileData>::new(), Callback::new(|_| {})),
                description: "For the application", label_tooltip: "Attach supporting documents",
                accept: "image/*,.docx", width: Some(350.into()),
                container_class: "document-field", container_style: "margin:4px",
                control_class: "document-control", control_style: "--probe:1",
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Review your selection".into()), message_id: None },
            }
        }
    });
    let input = input_tag(&html);
    for fragment in [
        " multiple",
        "aria-label=\"Documents\"",
        "accept=\"image/*,.docx\"",
        "aria-describedby=",
    ] {
        assert!(input.contains(fragment), "{input}");
    }
    for fragment in [
        " required",
        "aria-invalid",
        "style=",
        "document-control",
        "webkitdirectory",
    ] {
        assert!(!input.contains(fragment), "{input}");
    }
    for fragment in [
        "data-mode=\"input\"",
        "Choose files",
        "Optional",
        "data-label-hidden=\"true\"",
        "For the application",
        "Attach supporting documents",
        "data-variant=\"attached\"",
        "Review your selection",
        "document-field",
        "width:350px;margin:4px",
        "document-control",
        "--probe:1",
    ] {
        assert!(html.contains(fragment), "{html}");
    }
}

#[test]
fn disabled_reason_is_described_without_native_disabling_or_form_submission() {
    let html = render_file_inputs(|| {
        rsx! {
            FileInput { label: "Attachment", html_name: "attachment", is_disabled: true,
                disabled_message: "Uploads are locked",
                status: FieldStatusInput { status_type: InputStatusType::Error, message: None, message_id: None },
            }
        }
    });
    let input = input_tag(&html);
    for fragment in [
        "aria-disabled=\"true\"",
        "aria-invalid=\"true\"",
        "form=\"\"",
        "-disabled\"",
    ] {
        assert!(input.contains(fragment), "{input}");
    }
    for fragment in [" disabled", " tabindex=", "-status\""] {
        assert!(!input.contains(fragment), "{input}");
    }
    assert!(
        html.contains("role=\"tooltip\">Uploads are locked"),
        "{html}"
    );
}

#[test]
fn compound_layouts_ignore_container_overrides_but_keep_control_overrides() {
    let html = render_file_inputs(|| {
        rsx! {
            InputGroup { label: "Downloads",
                FileInput { label: "Grouped", container_class: "grouped-field-override", container_style: "--grouped-outer:1",
                    control_class: "grouped-control-override", control_style: "--grouped-control:1" }
            }
            FormLayout { direction: FormLayoutDirection::HorizontalLabels,
                FileInput { label: "Horizontal", container_class: "horizontal-field-override", container_style: "--horizontal-outer:1",
                    control_class: "horizontal-control-override", control_style: "--horizontal-control:1" }
            }
        }
    });
    for fragment in [
        "grouped-field-override",
        "--grouped-outer",
        "horizontal-field-override",
        "--horizontal-outer",
    ] {
        assert!(!html.contains(fragment), "{html}");
    }
    for (class, style) in [
        ("grouped-control-override", "--grouped-control:1"),
        ("horizontal-control-override", "--horizontal-control:1"),
    ] {
        let control = html
            .split('<')
            .find(|tag| tag.starts_with("div ") && tag.contains(class))
            .expect("control override belongs to a visible box");
        assert!(control.contains("astryx-file-input__entry"), "{control}");
        assert!(control.contains(style), "{control}");
    }
    for input in html.split('<').filter(|tag| tag.starts_with("input ")) {
        assert!(!input.contains("override"), "{input}");
        assert!(!input.contains("style="), "{input}");
    }
}

#[test]
fn width_and_container_overrides_target_the_field_not_the_control_or_native_input() {
    let html = render_file_inputs(|| {
        rsx! {
            FileInput { label: "Resume", width: Some(350.into()),
                container_class: "resume-field", container_style: "--outer-probe:1",
                control_class: "resume-control", control_style: "--inner-probe:2",
                description: "PDF or Word document, up to 5 MB",
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Review resume".into()), message_id: None },
            }
        }
    });
    let field = html
        .split('<')
        .find(|tag| tag.starts_with("div ") && tag.contains("resume-field"))
        .expect("field container");
    assert!(field.contains("astryx-field astryx-file-input"), "{field}");
    assert!(
        field.contains("style=\"width:350px;--outer-probe:1\""),
        "{field}"
    );
    assert!(!field.contains("--inner-probe"), "{field}");
    let control = html
        .split('<')
        .find(|tag| tag.starts_with("div ") && tag.contains("resume-control"))
        .expect("visible control box");
    assert!(control.contains("astryx-file-input__entry"), "{control}");
    assert!(control.contains("style=\"--inner-probe:2\""), "{control}");
    assert!(!control.contains("width:"), "{control}");
    let input = input_tag(&html);
    for fragment in ["resume-field", "resume-control", "style=", "probe"] {
        assert!(!input.contains(fragment), "{input}");
    }
    assert!(html.contains("PDF or Word document, up to 5 MB"), "{html}");
    assert!(html.contains("Review resume"), "{html}");
}
