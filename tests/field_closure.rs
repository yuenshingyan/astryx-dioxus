use std::rc::Rc;
use std::thread;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{
    Field, FieldStatusInput, FieldStatusPlacement, IconEntry, IconSize, InputStatusType,
    InternationalizationProvider, MessagesByLocale, TextInput, register_icons,
};

#[path = "../examples/showcase/field.rs"]
mod showcase;

use showcase::FieldExamples;

fn tag_with_id<'a>(html: &'a str, id: &str) -> &'a str {
    html.split('<')
        .filter_map(|fragment| fragment.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(&format!(" id=\"{id}\"")))
        .expect("element with expected ID")
}

#[test]
fn text_input_clear_resolves_close_registry_override_at_small_size() {
    // Registry entries are thread-local; isolate the override from other SSR tests.
    thread::spawn(|| {
        register_icons([(
            "close".into(),
            IconEntry::Renderer(Rc::new(|request| {
                assert_eq!(request.size, IconSize::Small);
                assert_eq!(request.variant, None);
                rsx! { svg { "data-field-clear-override": "", path { d: "M1 1h8v8H1z" } } }
            })),
        )])
        .expect("valid registry key");
        let html = render_element(rsx! {
            TextInput { label: "Search", value: "design systems", has_clear: true }
        });
        let clear = html
            .split_once("astryx-input-clear-button")
            .expect("clear affordance")
            .1
            .split_once("</button>")
            .expect("clear button end")
            .0;
        assert_eq!(clear.matches("data-field-clear-override=").count(), 1);
        assert!(clear.contains("astryx-input-clear-icon"), "{clear}");
        assert!(clear.contains("aria-hidden=\"true\""), "{clear}");
        assert!(clear.contains("--color-icon-secondary"), "{clear}");
        assert!(clear.contains("M1 1h8v8H1z"), "{clear}");
    })
    .join()
    .expect("isolated registry assertion");
}

#[test]
fn validation_recipe_preserves_three_pinned_messages_and_control_semantics() {
    let html = render_element(rsx! { FieldExamples {} });
    let recipe = html
        .split_once("Field — Validation States</h3>")
        .expect("named recipe")
        .1;
    for (id, label, value, severity, description, message) in [
        (
            "field-work-email",
            "Email",
            "bad-email",
            "error",
            "Enter your work email",
            "Please enter a valid email address",
        ),
        (
            "field-handle",
            "Username",
            "admin",
            "warning",
            "Choose a unique username",
            "This username is reserved for administrators",
        ),
        (
            "field-key",
            "API Key",
            "example-key",
            "success",
            "Paste your API key",
            "API key is valid and active",
        ),
    ] {
        let input = tag_with_id(recipe, id);
        assert!(input.starts_with("input "), "{input}");
        assert!(input.contains(&format!("value=\"{value}\"")), "{input}");
        assert!(
            input.contains(&format!("aria-describedby=\"{id}-desc {id}-status\"")),
            "{input}"
        );
        assert_eq!(
            input.contains("aria-invalid=\"true\""),
            severity == "error",
            "{input}"
        );
        assert!(
            recipe.contains(&format!("for=\"{id}\">{label}</label>")),
            "{recipe}"
        );
        assert!(recipe.contains(&format!(">{description}</")), "{recipe}");
        assert!(recipe.contains(message), "{recipe}");
        let status = tag_with_id(recipe, &format!("{id}-status"));
        assert!(
            status.contains(&format!("data-type=\"{severity}\"")),
            "{status}"
        );
        assert!(status.contains("data-variant=\"attached\""), "{status}");
        assert_eq!(recipe.matches(&format!("id=\"{id}-status\"")).count(), 1);
    }
    assert_eq!(recipe.matches("data-astryx-field-status=").count(), 3);
    assert_eq!(recipe.matches("class=\"astryx-field ").count(), 3);
}

#[test]
fn description_recipe_keeps_helper_text_outside_the_native_label() {
    let html = render_element(rsx! { FieldExamples {} });
    let recipe = html
        .split_once("Field — Description</h3>")
        .expect("description heading")
        .1
        .split_once("<h3")
        .expect("next recipe")
        .0;
    for (id, label, kind, placeholder, helper) in [
        (
            "field-contact",
            "Email",
            "email",
            "you@example.com",
            "We&#39;ll send a confirmation link to this address",
        ),
        (
            "field-password",
            "Password",
            "password",
            "Create a password",
            "At least 8 characters with one uppercase letter",
        ),
    ] {
        let input = tag_with_id(recipe, id);
        for attribute in [
            format!("type=\"{kind}\""),
            format!("placeholder=\"{placeholder}\""),
            format!("aria-describedby=\"{id}-desc\""),
        ] {
            assert!(input.contains(&attribute), "{input}");
        }
        assert!(
            recipe.contains(&format!("for=\"{id}\">{label}</label>")),
            "{recipe}"
        );
        assert!(recipe.contains(&format!(">{helper}</")), "{recipe}");
        assert!(tag_with_id(recipe, &format!("{id}-desc")).contains("data-type=\"supporting\""));
        assert_eq!(recipe.matches(&format!("id=\"{id}-desc\"")).count(), 1);
        assert!(!input.contains("aria-invalid"), "{input}");
    }
    assert!(!recipe.contains("data-astryx-field-status="), "{recipe}");
}

#[test]
fn text_input_clear_separates_localized_context_tooltip_and_decorative_glyph() {
    let messages: MessagesByLocale = [(
        "fr".into(),
        [
            (
                "@astryx.textInput.clearLabel".into(),
                "Effacer {label}".into(),
            ),
            ("@astryx.inputClearButton.tooltip".into(), "Effacer".into()),
        ]
        .into(),
    )]
    .into();
    let html = render_element(rsx! {
        InternationalizationProvider { locale: "fr", messages,
            form {
                TextInput { id: "localized-search", label: "Projets", value: "Design", has_clear: true }
            }
        }
    });
    let button = html
        .split('<')
        .find(|tag| tag.contains("astryx-input-clear-button"))
        .expect("clear button");
    let (tag, _) = button.split_once('>').expect("opening button tag");
    assert!(tag.starts_with("button "), "{tag}");
    assert!(tag.contains("type=\"button\""), "{tag}");
    assert!(tag.contains("aria-label=\"Effacer Projets\""), "{tag}");
    assert!(!tag.contains("tabindex="), "{tag}");
    let tooltip_id = tag
        .split_once("aria-describedby=\"")
        .expect("tooltip association")
        .1
        .split('"')
        .next()
        .expect("tooltip ID");
    let tooltip = tag_with_id(&html, tooltip_id);
    assert!(tooltip.contains("role=\"tooltip\""), "{tooltip}");
    assert!(html.contains(">Effacer</div>"), "{html}");
    let glyph = html
        .split('<')
        .find(|tag| tag.contains("astryx-input-clear-icon"))
        .expect("close glyph");
    assert!(glyph.contains("aria-hidden=\"true\""), "{glyph}");
    assert_eq!(html.matches("astryx-input-clear-button").count(), 1);
}

#[test]
fn native_and_group_fields_preserve_caller_owned_description_wiring() {
    for is_group_label in [false, true] {
        for has_explicit_ids in [false, true] {
            let description_id = has_explicit_ids.then(|| String::from("caller-help"));
            let message_id = has_explicit_ids.then(|| String::from("caller-feedback"));
            let expected_description = description_id.as_deref().unwrap_or("custom-desc");
            let expected_message = message_id.as_deref().unwrap_or("custom-status");
            let references = format!("{expected_description} {expected_message}");
            let child = if is_group_label {
                rsx! {
                    div { id: "custom", role: "group", "aria-labelledby": "caller-label",
                        "aria-describedby": references.clone(),
                        input { id: "member", r#type: "checkbox", checked: true }
                    }
                }
            } else {
                rsx! {
                    input { id: "custom", "aria-describedby": references.clone(),
                        value: "Caller value", "aria-invalid": "false"
                    }
                }
            };
            let html = render_element(rsx! {
                Field { label: "Caller label", input_id: "custom", label_id: "caller-label",
                    is_group_label, description: "Caller description", description_id: description_id.clone(),
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("Caller feedback".into()), message_id: message_id.clone() },
                    {child}
                }
            });
            for id in [
                "custom",
                "caller-label",
                expected_description,
                expected_message,
            ] {
                assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "{html}");
            }
            assert!(
                html.contains(&format!("aria-describedby=\"{references}\"")),
                "{html}"
            );
            let label_tag = if is_group_label { "span" } else { "label" };
            assert!(
                html.contains(&format!("<{label_tag} class=\"astryx-field-label ")),
                "{html}"
            );
            assert_eq!(html.contains("for=\"custom\""), !is_group_label, "{html}");
            if is_group_label {
                assert!(html.contains("aria-labelledby=\"caller-label\""), "{html}");
                assert!(html.contains("checked"), "{html}");
            } else {
                assert!(html.contains("value=\"Caller value\""), "{html}");
                assert!(html.contains("aria-invalid=\"false\""), "{html}");
            }
            if has_explicit_ids {
                assert!(!html.contains("id=\"custom-desc\""), "{html}");
                assert!(!html.contains("id=\"custom-status\""), "{html}");
            }
        }
    }
}

#[test]
fn caller_artwork_precedes_label_and_help_is_an_external_named_button() {
    let html = render_element(rsx! {
        Field { label: "Digest", input_id: "digest", label_tooltip: "Weekly news",
            label_icon: rsx! { span { "data-caller-artwork": "true", "aria-hidden": "true", "*" } },
            input { id: "digest", r#type: "checkbox" }
        }
    });
    let (label, remainder) = html.split_once("</label>").expect("native label");
    assert!(
        label.find("data-caller-artwork") < label.find("Digest"),
        "{html}"
    );
    assert!(label.contains("aria-hidden=\"true\""), "{html}");
    assert!(!label.contains("<button"), "{html}");
    let (help, _) = remainder.split_once("<input").expect("caller control");
    assert!(help.contains("<button"), "{html}");
    assert!(help.contains("type=\"button\""), "{html}");
    assert!(help.contains("aria-label=\"About Digest\""), "{html}");
}

#[test]
fn width_belongs_to_field_root_and_standalone_text_input_has_one_shell() {
    for status_variant in [
        FieldStatusPlacement::Attached,
        FieldStatusPlacement::Detached,
    ] {
        let html = render_element(rsx! {
            Field { label: "Sized", input_id: "sized", width: Some("75%".into()), status_variant,
                status: FieldStatusInput { status_type: InputStatusType::Warning,
                    message: Some("Feedback".into()), message_id: None },
                input { id: "sized" }
            }
        });
        let root = html.split('>').next().expect("Field root");
        assert!(root.contains("class=\"astryx-field "), "{html}");
        assert!(root.contains("width:75%"), "{html}");
        assert_eq!(html.matches("width:75%").count(), 1, "{html}");
    }
    let html = render_element(rsx! {
        TextInput { id: "standalone", label: "Standalone", value: "Caller value" }
    });
    assert_eq!(html.matches("class=\"astryx-field ").count(), 1, "{html}");
    assert_eq!(html.matches("for=\"standalone\"").count(), 1, "{html}");
    assert_eq!(html.matches("id=\"standalone\"").count(), 1, "{html}");
}

#[test]
fn field_label_defaults_equal_explicit_false_flags() {
    let defaults = render_element(rsx! {
        Field { label: "Search", input_id: "search", input { id: "search" } }
    });
    let explicit = render_element(rsx! {
        Field { label: "Search", input_id: "search",
            is_group_label: false, is_label_hidden: false, is_disabled: false,
            is_optional: false, is_required: false,
            input { id: "search" }
        }
    });
    assert_eq!(defaults, explicit);
    assert!(
        defaults.contains("for=\"search\">Search</label>"),
        "{defaults}"
    );
    for absent in [
        "data-label-hidden",
        "data-disabled",
        "astryx-field-label__marker",
        "data-type=",
    ] {
        assert!(!defaults.contains(absent), "{absent}: {defaults}");
    }
}

#[test]
fn field_forwards_every_group_hidden_disabled_combination_to_its_label() {
    for is_group_label in [false, true] {
        for is_label_hidden in [false, true] {
            for is_disabled in [false, true] {
                let html = render_element(rsx! {
                    Field { label: "Preferences", input_id: "preferences", label_id: "preferences-name",
                        is_group_label, is_label_hidden, is_disabled,
                        input { id: "preferences" }
                    }
                });
                let label = html
                    .split('<')
                    .find(|tag| tag.contains("class=\"astryx-field-label "))
                    .expect("FieldLabel root");
                assert_eq!(label.starts_with("span "), is_group_label, "{html}");
                assert_eq!(label.starts_with("label "), !is_group_label, "{html}");
                assert_eq!(
                    label.contains("for=\"preferences\""),
                    !is_group_label,
                    "{html}"
                );
                assert!(label.contains("id=\"preferences-name\""), "{html}");
                assert_eq!(
                    label.contains("data-label-hidden=\"true\""),
                    is_label_hidden,
                    "{html}"
                );
                assert_eq!(
                    label.contains("data-disabled=\"true\""),
                    is_disabled,
                    "{html}"
                );
                assert!(label.ends_with(">Preferences"), "{html}");
                assert!(!html.contains("aria-hidden"), "{html}");
                let control = html.split_once("<input").expect("caller control").1;
                assert!(
                    !control.contains("disabled"),
                    "Field must not alter its child: {html}"
                );
            }
        }
    }
}

#[test]
fn field_optionality_matrix_renders_at_most_one_marker() {
    for (is_optional, is_required, expected) in [
        (false, false, None),
        (true, false, Some("Optional")),
        (false, true, Some("Required")),
        (true, true, Some("Optional")),
    ] {
        let html = render_element(rsx! {
            Field { label: "Name", input_id: "name", is_optional, is_required,
                input { id: "name" }
            }
        });
        assert_eq!(
            html.matches("astryx-field-label__marker").count(),
            usize::from(expected.is_some()),
            "{html}"
        );
        for marker in ["Optional", "Required"] {
            assert_eq!(
                html.contains(&format!("{marker}</span>")),
                expected == Some(marker),
                "{html}"
            );
        }
        assert_eq!(
            html.contains("data-field-diagnostic="),
            cfg!(debug_assertions) && is_optional && is_required,
            "{html}"
        );
        let control = html.split_once("<input").expect("caller control").1;
        assert!(!control.contains("required"), "{html}");
    }
}

#[test]
fn every_severity_and_inline_placement_handles_optional_message_and_id() {
    assert!(FieldStatusPlacement::default() == FieldStatusPlacement::Attached);
    for (status_type, severity) in [
        (InputStatusType::Warning, "warning"),
        (InputStatusType::Error, "error"),
        (InputStatusType::Success, "success"),
    ] {
        for (status_variant, variant) in [
            (FieldStatusPlacement::Attached, "attached"),
            (FieldStatusPlacement::Detached, "detached"),
        ] {
            for message in [None, Some(String::new()), Some(String::from("Feedback"))] {
                for message_id in [None, Some(String::from("custom-feedback"))] {
                    let has_message = message.as_ref().is_some_and(|text| !text.is_empty());
                    let expected_id = message_id.as_deref().unwrap_or("name-status");
                    let html = render_element(rsx! {
                        Field { label: "Name", input_id: "name", status_variant,
                            status: FieldStatusInput { status_type, message: message.clone(), message_id: message_id.clone() },
                            input { id: "name" }
                        }
                    });
                    assert_eq!(
                        html.matches("data-astryx-field-status=").count(),
                        usize::from(has_message),
                        "{html}"
                    );
                    assert_eq!(
                        html.contains(&format!("id=\"{expected_id}\"")),
                        has_message,
                        "{html}"
                    );
                    if has_message {
                        let root = html
                            .split('<')
                            .find(|tag| tag.contains("data-astryx-field-status="))
                            .expect("status root");
                        assert!(
                            root.contains(&format!("data-type=\"{severity}\"")),
                            "{html}"
                        );
                        assert!(
                            root.contains(&format!("data-variant=\"{variant}\"")),
                            "{html}"
                        );
                        assert!(html.contains("Feedback"), "{html}");
                        if message_id.is_some() {
                            assert!(!html.contains("id=\"name-status\""), "{html}");
                        }
                    } else {
                        assert!(!html.contains("data-type="), "{html}");
                    }
                    assert_eq!(
                        html.contains("astryx-field__control-status"),
                        status_variant == FieldStatusPlacement::Attached,
                        "{html}"
                    );
                    assert!(
                        !html.contains("aria-invalid") && !html.contains("aria-describedby"),
                        "{html}"
                    );
                }
            }
        }
    }
}
