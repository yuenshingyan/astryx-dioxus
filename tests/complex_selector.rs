use astryx_dioxus::{
    ComplexSelector, ComplexSelectorContent, ComplexSelectorRenderState, ComplexSelectorStartIcon,
    ComplexSelectorTriggerProps, ComplexSelectorVariant, ElementSize, FieldStatusInput,
    FieldStatusPlacement, InputStatusType, LayerPlacement, PopoverAlignment,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn default_trigger_and_render_content_keep_the_controlled_dialog_contract() {
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Fruit blend", value: "Pear", on_change: move |_| {},
                render_content: |(bindings, state): (ComplexSelectorContent<&str>, ComplexSelectorRenderState)| {
                    assert!(!state.is_open && !state.is_busy);
                    rsx! { span { "{bindings.value}" } }
                },
            }
        }
    });
    for expected in [
        "data-variant=\"input\"",
        "data-size=\"md\"",
        "data-placement=\"below\"",
        "data-alignment=\"start\"",
        "role=\"combobox\"",
        "aria-haspopup=\"dialog\"",
        "aria-expanded=\"false\"",
        "role=\"dialog\"",
        "Select...",
        "Pear",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    assert_eq!(html.matches("aria-label=\"Fruit blend\"").count(), 2);
    let (_, rest) = html.split_once("aria-controls=\"").expect("aria-controls");
    let (id, _) = rest.split_once('"').expect("complete dialog ID");
    assert!(html.contains(&format!("id=\"{id}\"")));
}

#[test]
fn secondary_detaches_status_and_keeps_disclosure_and_part_styles() {
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Fruit blend", value: "Pear", on_change: move |_| {},
                variant: ComplexSelectorVariant::Secondary, size: ElementSize::Small,
                placement: LayerPlacement::Start, alignment: PopoverAlignment::End,
                status_variant: FieldStatusPlacement::Attached,
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Use today".into()), message_id: Some("fruit-status".into()) },
                container_class: "caller-field", container_style: "margin:1px", width: Some(280.into()),
                control_class: "caller-control", control_style: "margin:2px",
                content_class: "caller-content", content_style: "margin:3px",
                trigger_label: rsx! { "Ripe pear" },
                start_icon: ComplexSelectorStartIcon::Custom(rsx! { svg { class: "caller-glyph" } }),
            }
        }
    });
    for expected in [
        "data-variant=\"secondary\"",
        "data-variant=\"detached\"",
        "data-size=\"sm\"",
        "data-placement=\"start\"",
        "data-alignment=\"end\"",
        "aria-describedby=\"fruit-status\"",
        "width:280px;margin:1px",
        "astryx-complex-selector__control caller-control",
        "astryx-complex-selector__content caller-content",
        "style=\"margin:2px\"",
        "style=\"margin:3px\"",
        "caller-glyph",
        "Ripe pear",
        "Use today",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    assert!(!html.contains("aria-invalid"));
    assert!(!html.contains("Select..."));
}

#[test]
fn ghost_accepts_large_size_side_placement_center_alignment_and_success() {
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Destination", value: (), on_change: move |_| {},
                variant: ComplexSelectorVariant::Ghost, size: ElementSize::Large,
                placement: LayerPlacement::End, alignment: PopoverAlignment::Center,
                status: FieldStatusInput { status_type: InputStatusType::Success,
                    message: Some("Destination verified".into()), message_id: None },
            }
            ComplexSelector { label: "Date", value: (), on_change: move |_| {},
                placement: LayerPlacement::Above,
            }
        }
    });
    for expected in [
        "data-variant=\"ghost\"",
        "data-variant=\"detached\"",
        "data-size=\"lg\"",
        "data-placement=\"end\"",
        "data-placement=\"above\"",
        "data-alignment=\"center\"",
        "Destination verified",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    assert!(!html.contains("aria-invalid"));
}

#[test]
fn tooltip_status_names_an_independent_focusable_control() {
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Review", value: (), on_change: move |_| {},
                has_status_tooltip: true, is_loading: true,
                status: FieldStatusInput { status_type: InputStatusType::Error,
                    message: Some("Review the value".into()), message_id: None },
            }
        }
    });
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("aria-busy=\"true\""));
    let status_button = html
        .split("<button ")
        .skip(1)
        .filter_map(|element| element.split_once('>').map(|(attrs, _)| attrs))
        .find(|attrs| attrs.contains("aria-label=\"Error\""))
        .expect("an independently named status button");
    assert!(status_button.contains("type=\"button\""), "{status_button}");
    assert!(
        !status_button.split_whitespace().any(|attr| {
            attr == "disabled" || attr.starts_with("disabled=") || attr.starts_with("tabindex=")
        }),
        "{status_button}"
    );
    // The tooltip button can reuse FieldStatus artwork without rendering an inline message.
    assert!(!html.contains(" data-astryx-field-status="), "{html}");
    let (_, rest) = status_button
        .split_once("aria-describedby=\"")
        .expect("status button description");
    let (id, _) = rest.split_once('"').expect("complete description ID");
    assert_eq!(
        html.matches(&format!("aria-describedby=\"{id}\"")).count(),
        2
    );
    let tooltip_id = format!(" id=\"{id}\"");
    let (tooltip_attrs, tooltip_content) = html
        .split("<div")
        .skip(1)
        .filter_map(|element| element.split_once('>'))
        .find(|(attrs, _)| attrs.contains(&tooltip_id))
        .expect("the referenced status tooltip");
    assert!(tooltip_attrs.contains("role=\"tooltip\""), "{html}");
    assert!(
        tooltip_content.starts_with("Review the value</div>"),
        "{html}"
    );
}

#[test]
fn custom_trigger_replaces_chrome_but_retains_name_state_and_reason() {
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Destination", value: (), on_change: move |_| {},
                is_disabled: true, is_loading: true, disabled_message: "No write access",
                render_trigger: |props: ComplexSelectorTriggerProps| {
                    let attrs = props.attributes();
                    rsx! { button { class: "caller-chip", r#type: "button", ..attrs, "Open folders" } }
                },
            }
        }
    });
    assert_eq!(html.matches("role=\"combobox\"").count(), 1);
    assert_eq!(html.matches("aria-label=\"Destination\"").count(), 2);
    for expected in [
        "caller-chip",
        "aria-disabled=\"true\"",
        "aria-busy=\"true\"",
        "No write access",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    for absent in [
        "<label",
        "astryx-complex-selector__control",
        "astryx-spinner",
        " disabled",
    ] {
        assert!(!html.contains(absent), "{absent}: {html}");
    }
}
