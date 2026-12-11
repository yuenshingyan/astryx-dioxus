use astryx_dioxus::{
    ComplexSelector, ComplexSelectorVariant, ElementSize, FieldStatusInput, FieldStatusPlacement,
    InputStatusType, LayerPlacement, PopoverAlignment,
};
use dioxus::prelude::*;

fn render<F: Fn() -> Element + Clone + 'static>(app: F) -> String {
    // Construct callbacks only while the root is running inside Dioxus.
    let mut dom = VirtualDom::new_with_props(|app: F| app(), app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn attributes<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split('<')
        .filter_map(|element| element.split_once('>').map(|(attrs, _)| attrs))
        .find(|attrs| attrs.contains(marker))
        .expect("expected rendered element")
}

#[test]
fn every_variant_accepts_every_size_without_changing_dialog_semantics() {
    for (variant, variant_name) in [
        (ComplexSelectorVariant::Input, "input"),
        (ComplexSelectorVariant::Secondary, "secondary"),
        (ComplexSelectorVariant::Ghost, "ghost"),
    ] {
        for (size, size_name) in [
            (ElementSize::Small, "sm"),
            (ElementSize::Medium, "md"),
            (ElementSize::Large, "lg"),
        ] {
            let html = render(move || {
                rsx! {
                    ComplexSelector { label: "Choice", value: (), on_change: move |_| {}, variant, size }
                }
            });
            let control = attributes(&html, "class=\"astryx-complex-selector__control");
            assert!(control.contains(&format!("data-variant=\"{variant_name}\"")));
            assert!(control.contains(&format!("data-size=\"{size_name}\"")));
            let trigger = attributes(&html, "role=\"combobox\"");
            assert!(trigger.contains("aria-haspopup=\"dialog\""));
            assert!(trigger.contains("aria-expanded=\"false\""));
            assert!(trigger.contains("aria-label=\"Choice\""));
        }
    }
}

#[test]
fn trigger_height_and_resting_paint_use_the_declared_shared_tokens() {
    // This checks stylesheet wiring, not rendered pixels or pinned visual parity.
    let css = include_str!("../assets/styles/components/complex-selector.css");
    let tokens = include_str!("../assets/styles/theme/tokens.css");
    for (size, height) in [("sm", 28), ("md", 32), ("lg", 36)] {
        assert!(tokens.contains(&format!("--size-element-{size}: {height}px;")));
        assert!(css.contains(&format!("--_selector-height: var(--size-element-{size});")));
    }
    assert!(css.contains("block-size: var(--_selector-height);"));
    assert!(css.contains("border: var(--border-width) solid var(--color-border-emphasized);"));
    assert!(css.contains(
        "[data-variant=\"secondary\"] { border: 0; background-color: var(--color-neutral);"
    ));
    assert!(css.contains("[data-variant=\"ghost\"] { border: 0; background-color: transparent;"));
}

#[test]
fn every_placement_alignment_pair_reaches_the_owned_popup() {
    for (placement, placement_name) in [
        (LayerPlacement::Above, "above"),
        (LayerPlacement::Below, "below"),
        (LayerPlacement::Start, "start"),
        (LayerPlacement::End, "end"),
    ] {
        for (alignment, alignment_name) in [
            (PopoverAlignment::Start, "start"),
            (PopoverAlignment::Center, "center"),
            (PopoverAlignment::End, "end"),
        ] {
            let html = render(move || {
                rsx! {
                    ComplexSelector { label: "Choice", value: (), on_change: move |_| {}, placement, alignment }
                }
            });
            let popup = attributes(&html, "role=\"dialog\"");
            assert!(popup.contains(&format!("data-placement=\"{placement_name}\"")));
            assert!(popup.contains(&format!("data-alignment=\"{alignment_name}\"")));
            assert!(popup.contains("data-popover-trigger-mode=\"explicit\""));
            assert!(popup.contains("data-popover-anchor=\""));
        }
    }
}

#[test]
fn status_matrix_resolves_attached_and_preserves_severity_and_descriptions() {
    for variant in [
        ComplexSelectorVariant::Input,
        ComplexSelectorVariant::Secondary,
        ComplexSelectorVariant::Ghost,
    ] {
        for (severity, severity_name, accessible_name) in [
            (InputStatusType::Warning, "warning", "Warning"),
            (InputStatusType::Error, "error", "Error"),
            (InputStatusType::Success, "success", "Success"),
        ] {
            for (status_variant, has_status_tooltip) in [
                (FieldStatusPlacement::Attached, false),
                (FieldStatusPlacement::Detached, false),
                (FieldStatusPlacement::Attached, true),
            ] {
                let html = render(move || {
                    rsx! {
                        ComplexSelector { label: "Choice", value: (), on_change: move |_| {},
                            variant, status_variant, has_status_tooltip,
                            status: FieldStatusInput { status_type: severity,
                                message: Some("Validation detail".into()), message_id: None },
                        }
                    }
                });
                let trigger = attributes(&html, "role=\"combobox\"");
                assert_eq!(
                    trigger.contains("aria-invalid=\"true\""),
                    severity == InputStatusType::Error
                );
                let control = attributes(&html, "class=\"astryx-complex-selector__control");
                assert!(control.contains(&format!("data-status=\"{severity_name}\"")));
                let (_, description) = trigger
                    .split_once("aria-describedby=\"")
                    .expect("status description");
                let (id, _) = description.split_once('"').expect("description ID");
                assert!(html.contains(&format!("id=\"{id}\"")));
                assert!(html.contains("Validation detail"));
                if has_status_tooltip {
                    assert!(!html.contains(" data-astryx-field-status="));
                    assert!(html.contains("role=\"tooltip\""));
                    let tip = attributes(&html, "class=\"astryx-complex-selector__status-tip\"");
                    assert!(tip.contains("type=\"button\""));
                    assert!(tip.contains(&format!("aria-label=\"{accessible_name}\"")));
                    assert!(!html.contains("class=\"astryx-complex-selector__indicator\""));
                } else {
                    let is_attached = variant == ComplexSelectorVariant::Input
                        && status_variant == FieldStatusPlacement::Attached;
                    let status = attributes(&html, "data-astryx-field-status=");
                    let resolved = if is_attached { "attached" } else { "detached" };
                    assert!(status.contains(&format!("data-variant=\"{resolved}\"")));
                    let indicator =
                        attributes(&html, "class=\"astryx-complex-selector__indicator\"");
                    assert_eq!(indicator.contains("data-status="), is_attached);
                    assert!(!html.contains("class=\"astryx-complex-selector__status-tip\""));
                }
            }
        }
    }
}

#[test]
fn omitted_status_placement_defaults_to_attached_only_for_input() {
    for (variant, resolved) in [
        (ComplexSelectorVariant::Input, "attached"),
        (ComplexSelectorVariant::Secondary, "detached"),
        (ComplexSelectorVariant::Ghost, "detached"),
    ] {
        let html = render(move || {
            rsx! {
                ComplexSelector { label: "Choice", value: (), on_change: move |_| {}, variant,
                    status: FieldStatusInput { status_type: InputStatusType::Warning,
                        message: Some("Validation detail".into()), message_id: None },
                }
            }
        });
        let status = attributes(&html, "data-astryx-field-status=");
        assert!(status.contains(&format!("data-variant=\"{resolved}\"")));
    }
}
