use dioxus::prelude::*;

use astryx_dioxus::{FieldLabel, FormLayout, FormOptionality, Icon, IconSize, SpacingStep, VStack};

#[component]
fn TemplateLabels(email_id: &'static str, phone_id: &'static str) -> Element {
    rsx! {
        FieldLabel { label: "Email address", input_id: email_id, is_required: true }
        FieldLabel { label: "Phone number", input_id: phone_id, is_optional: true,
            description: rsx! { "Include country code for international numbers" },
        }
    }
}

#[component]
fn FieldLabelBasic() -> Element {
    rsx! {
        h3 { "FieldLabel — Basic" }
        VStack { id: "field-label-basic", gap: SpacingStep::Four,
            TemplateLabels { email_id: "field-label-basic-email", phone_id: "field-label-basic-phone" }
        }
    }
}

#[component]
fn FieldLabelShowcase() -> Element {
    rsx! {
        h3 { "FieldLabel" }
        VStack { id: "field-label-showcase", gap: SpacingStep::Four,
            TemplateLabels { email_id: "field-label-showcase-email", phone_id: "field-label-showcase-phone" }
            FieldLabel { label: "API key", input_id: "field-label-api-key",
                label_tooltip: "Your API key can be found in the developer settings",
                label_icon: rsx! {
                    Icon { size: IconSize::Small, icon: rsx! {
                        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                            rect { x: "3", y: "11", width: "18", height: "11", rx: "2" }
                            path { d: "M7 11V7a5 5 0 0 1 10 0v4" }
                        }
                    } }
                },
            }
            FieldLabel { label: "Disabled field", input_id: "field-label-disabled", is_disabled: true }
        }
    }
}

#[component]
pub(super) fn FieldLabelExamples() -> Element {
    let mut shows_digest_description = use_signal(|| true);
    rsx! {
        section { id: "field-label-examples",
            h2 { "Field Label" }
            FieldLabelBasic {}
            FieldLabelShowcase {}
            h3 { "Connected controls" }
            FormLayout { default_optionality: FormOptionality::Required,
                div {
                    FieldLabel { label: "Phone number", input_id: "field-label-phone", is_optional: true,
                        label_tooltip: "Use a number where we can reach you",
                        description: rsx! { "Include country code for international numbers" }, description_id: "field-label-phone-description",
                    }
                    input { id: "field-label-phone", r#type: "tel", "aria-describedby": "field-label-phone-description" }
                }
                VStack { id: "field-label-hidden-stack", gap: SpacingStep::Four,
                    FieldLabel { label: "Search", input_id: "field-label-search", is_label_hidden: true, is_required: true, label_tooltip: "Use a name or catalog number",
                        description: rsx! { "Search the catalog" }, description_id: "field-label-search-description",
                    }
                    input { id: "field-label-search", r#type: "search", "aria-describedby": "field-label-search-description" }
                }
                div { role: "group", "aria-labelledby": "field-label-notifications",
                    FieldLabel { label: "Notifications", input_id: "field-label-digest", label_id: "field-label-notifications", is_group_label: true, is_optional: true,
                        description: rsx! { "Choose how we contact you" }, description_id: "field-label-group-description",
                    }
                    label { input { r#type: "checkbox" } "Email alerts" }
                }
                div {
                    FieldLabel { label: "Digest", input_id: "field-label-digest", label_tooltip: "One email a week",
                        description_id: "field-label-digest-description",
                        description: shows_digest_description().then(|| rsx! { "Receive a weekly digest. " a { href: "#field-label-examples", "Learn more" } }),
                    }
                    input { id: "field-label-digest", r#type: "checkbox", "aria-describedby": shows_digest_description().then_some("field-label-digest-description") }
                    button { id: "field-label-toggle-description", r#type: "button", onclick: move |_| shows_digest_description.toggle(),
                        "Toggle digest description"
                    }
                }
            }
        }
    }
}
