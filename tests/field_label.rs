use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{FieldLabel, FormLayout, FormOptionality, InternationalizationProvider};

#[path = "../examples/showcase/field_label.rs"]
mod showcase;

use showcase::FieldLabelExamples;

#[test]
fn plain_label_has_no_opt_in_markup() {
    let html = render_element(rsx! { FieldLabel { label: "Search", input_id: "search" } });
    assert!(
        html.starts_with("<label ") && html.ends_with(">Search</label>"),
        "{html}"
    );
    assert!(html.contains("for=\"search\""), "{html}");
    for opt_in in [
        "data-label-hidden",
        "data-disabled",
        "aria-hidden",
        "Required",
        "Optional",
    ] {
        assert!(!html.contains(opt_in), "{html}");
    }
}

#[test]
fn hidden_label_and_description_preserve_text_and_association() {
    let html = render_element(rsx! { FieldLabel {
        label: "Search", input_id: "search", is_label_hidden: true,
        description: rsx! { "Search the catalog" }, description_id: "search-description",
    } });
    let (label, description) = html.split_once("</label>").expect("native label");
    let (_, label) = label.split_once("<label ").expect("inner label");
    assert!(
        label.contains("for=\"search\"") && label.ends_with(">Search"),
        "{html}"
    );
    assert!(description.contains("id=\"search-description\""), "{html}");
    for text in [label, description] {
        assert!(text.contains("data-label-hidden=\"true\""), "{text}");
    }
    assert!(description.contains(">Search the catalog</span>"), "{html}");
    assert!(!html.contains("aria-hidden"), "{html}");
}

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
fn optional_form_default_only_shows_the_required_exception() {
    let html = render_element(rsx! {
        FormLayout { default_optionality: FormOptionality::Optional,
            FieldLabel { label: "Phone", input_id: "phone", is_optional: true }
            FieldLabel { label: "Email", input_id: "email", is_required: true }
        }
    });
    assert!(!html.contains("Optional"), "{html}");
    assert_eq!(html.matches("Required").count(), 1, "{html}");
}

#[test]
fn form_default_suppresses_only_the_matching_localized_marker() {
    for (default, shown, suppressed) in [
        (FormOptionality::Required, "Facultatif", "Obligatoire"),
        (FormOptionality::Optional, "Obligatoire", "Facultatif"),
    ] {
        let html = render_element(rsx! {
            InternationalizationProvider { locale: "fr-CA", overrides: [("fr".into(), [
                ("@astryx.field.required".into(), "Obligatoire".into()),
                ("@astryx.field.optional".into(), "Facultatif".into()),
            ].into())].into(),
                FormLayout { default_optionality: default,
                    FieldLabel { label: "Adresse", input_id: "address", is_required: true }
                    FieldLabel { label: "Téléphone", input_id: "phone", is_optional: true }
                    FieldLabel { label: "Nom", input_id: "name" }
                }
            }
        });
        let exception_id = match default {
            FormOptionality::Required => "phone",
            FormOptionality::Optional => "address",
        };
        let association = format!("for=\"{exception_id}\"");
        let exception = html
            .split_once(association.as_str())
            .and_then(|(_, rest)| rest.split_once("</label>"))
            .expect("label for the exception")
            .0;
        assert!(exception.contains(shown), "{default:?}: {html}");
        assert_eq!(html.matches(shown).count(), 1, "{default:?}: {html}");
        for marker in [suppressed, "Required", "Optional"] {
            assert!(!html.contains(marker), "{default:?}: {html}");
        }
    }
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
        .split_once("<h3>FieldLabel — Basic</h3>")
        .expect("Basic heading");
    let (basic, showcase_and_rest) = basic_and_rest
        .split_once("<h3>FieldLabel</h3>")
        .expect("Showcase heading");
    assert!(basic.contains("id=\"field-label-basic\""), "{basic}");
    assert!(showcase_and_rest.contains("id=\"field-label-showcase\""));
    let showcase = showcase_and_rest
        .split_once("Connected controls")
        .expect("separate interactive example")
        .0;
    for (name, pattern) in [("basic", basic), ("showcase", showcase)] {
        let email_target = format!("for=\"field-label-{name}-email\"");
        let phone_target = format!("for=\"field-label-{name}-phone\"");
        let (_, after_email_target) = pattern
            .split_once(email_target.as_str())
            .expect("custom email control target");
        let (email_label, after_email_label) = after_email_target
            .split_once("</label>")
            .expect("email label");
        let (_, after_phone_target) = after_email_label
            .split_once(phone_target.as_str())
            .expect("custom phone control target");
        let (phone_label, after_phone_label) = after_phone_target
            .split_once("</label>")
            .expect("phone label");
        let description = "Include country code for international numbers";
        assert!(email_label.contains("Email address") && email_label.contains("Required"));
        assert!(phone_label.contains("Phone number") && phone_label.contains("Optional"));
        assert!(!email_label.contains("Optional") && !phone_label.contains("Required"));
        assert!(!phone_label.contains(description) && after_phone_label.contains(description));
        assert!(!pattern.contains("<input"), "{pattern}");
    }
    let lock = showcase
        .find("M7 11V7a5 5 0 0 1 10 0v4")
        .expect("lock artwork");
    let api_label = showcase.find(">API key</label>").expect("API key label");
    let help = showcase
        .find("aria-label=\"About API key\"")
        .expect("help name");
    let tooltip = showcase
        .find("Your API key can be found in the developer settings")
        .expect("API key tooltip content");
    let disabled = showcase.find("Disabled field").expect("disabled label");
    assert!(
        lock < api_label
            && api_label < help
            && help < tooltip
            && tooltip < disabled
            && showcase.contains("data-disabled=\"true\""),
        "{showcase}"
    );
}
