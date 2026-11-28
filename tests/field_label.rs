use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{FieldLabel, FormLayout, FormOptionality, InternationalizationProvider};

#[path = "../examples/showcase/field_label.rs"]
mod showcase;

use showcase::FieldLabelExamples;

#[test]
fn native_label_keeps_description_outside_its_accessible_name() {
    let html = render_element(rsx! { FieldLabel {
        label: "Email", input_id: "email", label_id: "email-label", description_id: "email-help",
        description: rsx! { "Work address only" }, is_required: true,
    } });
    assert!(html.contains("id=\"email-label\" for=\"email\""), "{html}");
    assert!(html.contains("Required"));
    assert!(html.find("</label>") < html.find("Work address only"));
    assert!(html.contains("id=\"email-help\""));
}

#[test]
fn group_labels_reflect_the_form_default_without_setting_native_required() {
    let html = render_element(
        rsx! { FormLayout { default_optionality: FormOptionality::Required,
            FieldLabel { label: "Preferences", input_id: "unused", label_id: "preferences", is_group_label: true, is_required: true }
            FieldLabel { label: "Contact", input_id: "contact", is_optional: true }
        } },
    );
    assert!(
        html.contains("id=\"preferences\">Preferences</span>"),
        "{html}"
    );
    assert!(!html.contains("unused") && !html.contains("Required") && !html.contains("required="));
    assert!(html.contains("Optional"));
}

#[test]
fn form_default_filters_conflicting_markers_before_optional_takes_precedence() {
    for (default_optionality, expected_optional, expected_required) in [
        (None, 1, 0),
        (Some(FormOptionality::Required), 1, 0),
        (Some(FormOptionality::Optional), 0, 1),
    ] {
        let label = rsx! { FieldLabel {
            label: "Email", input_id: "email", is_optional: true, is_required: true,
            optional_text: "Facultatif", required_text: "Obligatoire",
        } };
        let html = match default_optionality {
            Some(default) => render_element(rsx! { FormLayout { default_optionality: default,
                {label}
            } }),
            None => render_element(label),
        };
        assert_eq!(
            html.matches("Facultatif").count(),
            expected_optional,
            "{default_optionality:?}: {html}"
        );
        assert_eq!(
            html.matches("Obligatoire").count(),
            expected_required,
            "{default_optionality:?}: {html}"
        );
        assert!(
            !html.contains("Optional") && !html.contains("Required"),
            "{html}"
        );
    }
}

#[test]
fn catalog_messages_and_caller_overrides_keep_help_separate_from_the_label() {
    let html = render_element(rsx! {
        InternationalizationProvider { locale: "fr-CA", overrides: [("fr".into(), [
            ("@astryx.field.required".into(), "Obligatoire".into()),
            ("@astryx.field.optional".into(), "Facultatif".into()),
            ("@astryx.field.labelTooltip".into(), "À propos de {label}".into()),
        ].into())].into(),
            FieldLabel { label: "Courriel", input_id: "email", label_id: "email-label", is_required: true,
                class: "custom-label", style: "order:2", "data-probe": "label", "aria-current": "true",
                label_icon: rsx! { svg { "aria-hidden": "true" } }, label_tooltip: "Adresse professionnelle",
                description: rsx! { "Assistance" }, description_id: "email-desc",
            }
            FieldLabel { label: "Téléphone", input_id: "tel", is_optional: true }
            FieldLabel { label: "Autre", input_id: "other", is_optional: true, optional_text: "Au choix",
                label_tooltip: "Précisions", label_tooltip_name: "Aide personnalisée",
            }
        }
    });
    let (before_label_end, after_label_end) = html.split_once("</label>").expect("native label");
    let (_, inner_label) = before_label_end.split_once("<label ").expect("inner label");
    for attr in [
        "id=\"email-label\"",
        "for=\"email\"",
        "custom-label",
        "style=\"order:2\"",
        "data-probe=\"label\"",
        "aria-current=\"true\"",
    ] {
        assert!(inner_label.contains(attr), "{inner_label}");
    }
    let icon = inner_label.find("<svg").expect("leading icon");
    let text = inner_label.find("Courriel").expect("label text");
    let marker = inner_label.find("Obligatoire").expect("required marker");
    assert!(icon < text && text < marker, "{inner_label}");
    assert!(after_label_end.starts_with("<button"), "{html}");
    assert!(
        html.contains("aria-label=\"À propos de Courriel\""),
        "{html}"
    );
    assert!(html.contains("aria-label=\"Aide personnalisée\""), "{html}");
    assert!(
        html.contains("Au choix") && html.matches("Facultatif").count() == 1,
        "{html}"
    );
    assert!(
        html.contains("id=\"email-desc\"") && !inner_label.contains("Assistance"),
        "{html}"
    );
}

#[test]
fn pinned_patterns_show_standalone_labels_in_source_order() {
    let html = render_element(rsx! { FieldLabelExamples {} });
    let (_, basic_and_rest) = html
        .split_once("id=\"field-label-basic\"")
        .expect("basic pattern");
    let (basic, showcase_and_rest) = basic_and_rest
        .split_once("id=\"field-label-showcase\"")
        .expect("showcase pattern");
    let showcase = showcase_and_rest
        .split_once("Connected controls")
        .expect("separate interactive example")
        .0;
    for pattern in [basic, showcase] {
        let email = pattern.find("Email address").expect("email label");
        let phone = pattern.find("Phone number").expect("phone label");
        assert!(email < phone && !pattern.contains("<input"), "{pattern}");
        for text in [
            "Required",
            "Optional",
            "Include country code for international numbers",
        ] {
            assert!(pattern.contains(text), "{pattern}");
        }
    }
    let help = showcase
        .find("aria-label=\"About API key\"")
        .expect("help name");
    let disabled = showcase.find("Disabled field").expect("disabled label");
    assert!(
        help < disabled && showcase.contains("data-disabled=\"true\""),
        "{showcase}"
    );
}
