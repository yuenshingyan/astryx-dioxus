use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    FieldStatusInput, IconSize, InputStatusType, InputStatusVariant, UseInputStatusIconOptions,
    use_input_status_icon,
};

#[path = "../examples/showcase/use_input_status_icon.rs"]
mod showcase;

use showcase::UseInputStatusIconExamples;

#[component]
fn Probe(
    #[props(default)] status: Option<FieldStatusInput>,
    #[props(default)] status_variant: InputStatusVariant,
    #[props(default)] is_in_group: bool,
    #[props(default)] size: IconSize,
) -> Element {
    let affordance = use_input_status_icon(UseInputStatusIconOptions {
        status: status.as_ref(),
        status_variant,
        is_in_group,
        size,
    });
    let description = affordance
        .described_by
        .map_or_else(|| "hint".to_owned(), |id| format!("hint {id}"));
    rsx! {
        div {
            input { "aria-describedby": description }
            {affordance.status_icon}
        }
        p { id: "hint", "Existing help" }
    }
}

fn status(severity: InputStatusType, message: Option<&str>) -> FieldStatusInput {
    FieldStatusInput {
        status_type: severity,
        message: message.map(str::to_owned),
        message_id: Some("inline-message-id".to_owned()),
    }
}

#[test]
fn attached_defaults_to_a_decorative_medium_icon_and_leaves_messaging_to_the_caller() {
    let html =
        render_element(rsx! { Probe { status: status(InputStatusType::Error, Some("Invalid")) } });
    assert!(html.contains("astryx-input-status-icon"), "{html}");
    assert!(html.contains(r#"data-size="md""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains("--color-icon-error"), "{html}");
    assert!(!html.contains("Invalid"), "{html}");
    assert!(!html.contains("astryx-field-status"), "{html}");
    assert!(!html.contains("inline-message-id"), "{html}");
    assert!(!html.contains("<button"), "{html}");
    assert!(html.contains(r#"aria-describedby="hint""#), "{html}");
}

#[test]
fn all_glyph_sizes_and_severity_colors_render() {
    for (size, severity, tone) in [
        (IconSize::ExtraSmall, InputStatusType::Warning, "warning"),
        (IconSize::Small, InputStatusType::Success, "success"),
        (IconSize::Medium, InputStatusType::Error, "error"),
        (IconSize::Large, InputStatusType::Warning, "warning"),
    ] {
        let html = render_element(rsx! { Probe { size, status: status(severity, None) } });
        assert!(
            html.contains(&format!("data-size=\"{}\"", size.as_str())),
            "{html}"
        );
        assert!(html.contains(&format!("--color-icon-{tone}")), "{html}");
        assert!(html.contains("<svg"), "{html}");
    }
}

#[test]
fn detached_group_and_absent_status_return_neither_icon_nor_description() {
    let error = status(InputStatusType::Error, Some("Invalid"));
    for html in [
        render_element(rsx! { Probe { status_variant: InputStatusVariant::Tooltip } }),
        render_element(
            rsx! { Probe { status: error.clone(), status_variant: InputStatusVariant::Detached } },
        ),
        render_element(rsx! { Probe { status: error.clone(), is_in_group: true } }),
        render_element(
            rsx! { Probe { status: error, is_in_group: true, status_variant: InputStatusVariant::Tooltip } },
        ),
    ] {
        assert!(!html.contains("astryx-input-status-icon"), "{html}");
        assert!(!html.contains("<button"), "{html}");
        assert!(!html.contains("tooltip"), "{html}");
        assert!(!html.contains("Invalid"), "{html}");
        assert!(!html.contains("astryx-field-status"), "{html}");
        assert!(!html.contains("inline-message-id"), "{html}");
        assert!(html.contains(r#"aria-describedby="hint""#), "{html}");
    }
}

#[test]
fn tooltip_without_message_is_a_plain_glyph_without_an_idref() {
    for message in [None, Some(""), Some("  ")] {
        let html = render_element(rsx! { Probe {
            status: status(InputStatusType::Warning, message), status_variant: InputStatusVariant::Tooltip,
        } });
        assert!(html.contains("astryx-input-status-icon"), "{html}");
        assert!(html.contains(r#"aria-describedby="hint""#), "{html}");
        assert!(!html.contains("<button"), "{html}");
        assert!(!html.contains("popover"), "{html}");
    }
}

#[test]
fn tooltips_link_both_controls_to_the_rendered_message_with_distinct_ids() {
    let html = render_element(rsx! {
        Probe { status: status(InputStatusType::Warning, Some("Near limit")), status_variant: InputStatusVariant::Tooltip }
        Probe { status: status(InputStatusType::Success, Some("Saved")), status_variant: InputStatusVariant::Tooltip }
    });
    let ids: Vec<_> = html
        .split(r#"aria-describedby="hint "#)
        .skip(1)
        .map(|tail| tail.split('"').next().expect("closing quote"))
        .collect();
    assert_eq!(ids.len(), 2, "{html}");
    assert_ne!(ids[0], ids[1], "{html}");
    for (id, label, message) in [
        (ids[0], "Warning details", "Near limit"),
        (ids[1], "Success details", "Saved"),
    ] {
        assert!(
            html.contains(&format!(r#"aria-describedby="{id}""#)),
            "{html}"
        );
        assert!(html.contains(&format!(r#"aria-label="{label}""#)), "{html}");
        assert!(html.contains(&format!(r#"id="{id}""#)), "{html}");
        assert!(html.contains(&format!(">{message}</div>")), "{html}");
    }
    assert_eq!(html.matches("<button").count(), 2, "{html}");
    assert!(!html.contains("inline-message-id"), "{html}");
}

#[test]
fn coupon_example_renders_the_default_message_box_and_retains_the_hint_id() {
    let html = render_element(rsx! { UseInputStatusIconExamples {} });
    assert!(html.contains("useInputStatusIcon — Coupon Code Status"));
    assert!(html.contains("SAVE10"));
    assert!(html.contains("This code is not valid."));
    assert!(html.contains("astryx-input-status-icon"));
    assert!(html.contains("astryx-field-status "));
    assert!(html.contains(r#"aria-describedby="coupon-code-status coupon-code-hint""#));
}
