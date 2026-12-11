use dioxus::prelude::*;

use astryx_dioxus::{
    BottomSheet, BottomSheetHeight, Button, ButtonVariant, Card, Dialog, DialogHeader,
    DialogPurpose, DialogVariant, HStack, Layout, LayoutContent, LayoutFooter, LayoutHeight,
    SizeValue, SpacingStep, StackMainAlignment, TextArea, TextInput, TextInputType, VStack,
};

#[component]
pub(super) fn DialogExamples() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        section { id: "dialog-examples",
            h2 { "Dialog" }
            Button { id: "dialog-preview-trigger", label: "Open dialog", onclick: move |_| open.set(true) }
            Dialog { is_open: open(), on_open_change: move |next| open.set(next), labelled_by: "dialog-preview-title",
                Layout { height: LayoutHeight::Auto,
                    header: rsx! { DialogHeader { title: rsx! { "Modal Title" }, title_id: "dialog-preview-title", on_open_change: move |next| open.set(next) } },
                    LayoutContent { "Review the workspace details." }
                }
            }
            DialogConfirmationExample {}
            DialogFormExample {}
            DialogFullscreenExample {}
            DialogScrollingExample {}
            DialogRequiredExample {}
            DialogAdaptiveExample {}
        }
    }
}

#[component]
fn DialogActions(children: Element) -> Element {
    rsx! {
        HStack { gap: SpacingStep::Two, h_align: StackMainAlignment::End,
            {children}
        }
    }
}

#[component]
fn DialogConfirmationExample() -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_deleted = use_signal(|| false);
    rsx! {
        section {
            h3 { "Dialog — Confirmation" }
            if is_deleted() { p { id: "dialog-deletion-status", role: "status", "Marketing Dashboard was deleted from this example." } }
            Button { id: "dialog-confirmation-trigger", label: "Delete project…", variant: ButtonVariant::Destructive,
                onclick: move |_| is_open.set(true) }
            Dialog { is_open: is_open(), on_open_change: move |next| is_open.set(next), purpose: DialogPurpose::Form,
                labelled_by: "delete-project-title",
                Layout { height: LayoutHeight::Auto,
                    header: rsx! { DialogHeader { title: rsx! { "Delete project?" }, title_id: "delete-project-title",
                        on_open_change: move |next| is_open.set(next) } },
                    footer: rsx! { LayoutFooter { DialogActions {
                        Button { label: "Cancel", variant: ButtonVariant::Secondary, onclick: move |_| is_open.set(false) }
                        Button { label: "Delete", variant: ButtonVariant::Destructive, onclick: move |_| {
                            is_deleted.set(true);
                            is_open.set(false);
                        } }
                    } } },
                    LayoutContent { "This will permanently delete Marketing Dashboard and all of its data. This action cannot be undone." }
                }
            }
        }
    }
}

#[component]
fn DialogFormExample() -> Element {
    let mut is_open = use_signal(|| false);
    let mut saved_name = use_signal(|| "Ruby Cheung".to_owned());
    let mut saved_bio = use_signal(String::new);
    let mut name = use_signal(String::new);
    let mut bio = use_signal(String::new);
    rsx! {
        section {
            h3 { "Dialog — Form" }
            Dialog { is_inline: true, is_open: true, purpose: DialogPurpose::Form,
                on_open_change: |_| {}, width: SizeValue::from(480),
                Layout { height: LayoutHeight::Auto,
                    header: rsx! { DialogHeader { title: rsx! { "Edit profile (inline preview)" } } },
                    footer: rsx! { LayoutFooter { DialogActions {
                        Button { id: "dialog-form-trigger", label: "Edit profile in a dialog", onclick: move |_| {
                            name.set(saved_name());
                            bio.set(saved_bio());
                            is_open.set(true);
                        } }
                    } } },
                    LayoutContent { VStack { gap: SpacingStep::Four,
                        TextInput { label: "Display name", value: saved_name(), on_change: move |next| saved_name.set(next) }
                        TextArea { label: "Bio", value: saved_bio(), rows: 3, on_change: move |next| saved_bio.set(next) }
                    } }
                }
            }
            Dialog { is_open: is_open(), on_open_change: move |next| is_open.set(next), purpose: DialogPurpose::Form,
                labelled_by: "edit-profile-title", width: SizeValue::from(480),
                Layout { height: LayoutHeight::Auto,
                    header: rsx! { DialogHeader { title: rsx! { "Edit profile" }, title_id: "edit-profile-title",
                        subtitle: rsx! { "Update your display name and bio" }, on_open_change: move |next| is_open.set(next) } },
                    footer: rsx! { LayoutFooter { DialogActions {
                        Button { label: "Cancel", variant: ButtonVariant::Secondary, onclick: move |_| is_open.set(false) }
                        Button { label: "Save", onclick: move |_| {
                            saved_name.set(name());
                            saved_bio.set(bio());
                            is_open.set(false);
                        } }
                    } } },
                    LayoutContent { VStack { gap: SpacingStep::Four,
                        TextInput { label: "Display name", value: name(), has_auto_focus: true, on_change: move |next| name.set(next) }
                        TextArea { label: "Bio", value: bio(), rows: 3, on_change: move |next| bio.set(next) }
                    } }
                }
            }
        }
    }
}

const ARTICLES: [(&str, &str); 5] = [
    (
        "Getting started",
        "Create your first project by clicking New Project in the sidebar. Choose a template or start from scratch.",
    ),
    (
        "Team members",
        "Invite collaborators from Settings > Team. Each member can have Admin, Editor, or Viewer permissions.",
    ),
    (
        "Billing",
        "Free plans include up to 3 projects. Upgrade to Pro for unlimited projects and priority support.",
    ),
    (
        "API access",
        "Generate API keys from Settings > Developer. Rate limits are 1,000 requests per minute on free plans.",
    ),
    (
        "Data export",
        "Export your data anytime from Settings > Data. Exports are available as CSV or JSON within 24 hours.",
    ),
];

#[component]
fn DialogFullscreenExample() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        section {
            h3 { "Dialog — Fullscreen" }
            Card { VStack { gap: SpacingStep::Three,
                strong { "Help & Documentation" }
                p { "5 articles · Last updated Apr 2026" }
                Button { id: "dialog-fullscreen-trigger", label: "Open documentation", variant: ButtonVariant::Secondary, onclick: move |_| is_open.set(true) }
            } }
            Dialog { is_open: is_open(), on_open_change: move |next| is_open.set(next), variant: DialogVariant::Fullscreen,
                labelled_by: "documentation-title",
                Layout {
                    header: rsx! { DialogHeader { title: rsx! { "Documentation" }, title_id: "documentation-title",
                        subtitle: rsx! { "Everything you need to get started" }, on_open_change: move |next| is_open.set(next) } },
                    footer: rsx! { LayoutFooter { DialogActions {
                        Button { label: "Close", onclick: move |_| is_open.set(false) }
                    } } },
                    LayoutContent { VStack { gap: SpacingStep::Four,
                        for (title, body) in ARTICLES {
                            VStack { key: "{title}", gap: SpacingStep::One,
                                strong { "{title}" }
                                p { "{body}" }
                            }
                        }
                    } }
                }
            }
        }
    }
}

const TERMS: [&str; 15] = [
    "You agree to use the service only for lawful purposes and in compliance with all applicable laws and regulations in your jurisdiction.",
    "Your account credentials are your responsibility. Notify us immediately if you suspect unauthorized access to your account.",
    "We reserve the right to suspend accounts that violate these terms or engage in abusive behavior toward other users.",
    "Content you upload remains your property. You grant us a license to host and display it within the service.",
    "We may update these terms at any time. Continued use after changes constitutes acceptance of the updated terms.",
    "The service is provided as-is without warranties of any kind. We are not liable for data loss or service interruptions.",
    "You may cancel your account at any time. Your data will be deleted within 30 days of cancellation.",
    "Disputes will be resolved through binding arbitration in accordance with applicable regulations.",
    "You agree not to reverse-engineer, decompile, or disassemble any part of the service or its underlying technology.",
    "We may collect anonymized usage data to improve the service. Personal data is handled per our Privacy Policy.",
    "Third-party integrations are governed by their own terms. We are not responsible for third-party service outages.",
    "You are responsible for maintaining backups of your data. We provide export tools but do not guarantee data recovery.",
    "Commercial use requires a Business plan. Free accounts are limited to personal and non-commercial projects.",
    "We may introduce new features or discontinue existing ones with 30 days notice via email or in-app notification.",
    "Violation of these terms may result in immediate termination of your account without prior notice or refund.",
];

#[component]
fn DialogScrollingExample() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        section {
            h3 { "Dialog — Scrollable" }
            Button { id: "dialog-scrollable-trigger", label: "Read terms", onclick: move |_| is_open.set(true) }
            Dialog { is_open: is_open(), on_open_change: move |next| is_open.set(next),
                labelled_by: "dialog-terms-title", max_height: SizeValue::from("50dvh"),
                Layout { height: LayoutHeight::Auto,
                    header: rsx! { DialogHeader { title: rsx! { "Terms and Conditions" }, title_id: "dialog-terms-title",
                        on_open_change: move |next| is_open.set(next) } },
                    footer: rsx! { LayoutFooter { DialogActions {
                        Button { label: "Decline", variant: ButtonVariant::Secondary, onclick: move |_| is_open.set(false) }
                        Button { label: "Accept", onclick: move |_| is_open.set(false) }
                    } } },
                    LayoutContent { label: "Terms and Conditions", style: "max-block-size: min(32dvh, 18rem)",
                        ol { for term in TERMS { li { key: "{term}", "{term}" } } }
                    }
                }
            }
        }
    }
}

#[component]
fn DialogRequiredExample() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        section {
            h3 { "Dialog — Required" }
            Button { id: "required-dialog-preview-trigger", label: "Transfer ownership…", onclick: move |_| is_open.set(true) }
            Dialog { is_open: is_open(), on_open_change: move |next| is_open.set(next),
                purpose: DialogPurpose::Required, labelled_by: "transfer-project-title",
                Layout { height: LayoutHeight::Auto,
                    header: rsx! { DialogHeader { title: rsx! { "Transfer project ownership" }, title_id: "transfer-project-title",
                        subtitle: rsx! { "This action requires confirmation from the new owner" } } },
                    footer: rsx! { LayoutFooter { DialogActions {
                        Button { label: "Cancel", variant: ButtonVariant::Secondary, onclick: move |_| is_open.set(false) }
                        Button { label: "Transfer", onclick: move |_| is_open.set(false) }
                    } } },
                    LayoutContent { "You are about to transfer Marketing Dashboard to Sarah Chen. Once accepted, you will lose admin access." }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum AdaptivePresentation {
    #[default]
    Dialog,
    Fullscreen,
    BottomSheet,
}

#[component]
fn AdaptiveDialog(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    title: String,
    children: Element,
    #[props(default)] footer: Option<Element>,
    #[props(default)] purpose: DialogPurpose,
    #[props(default)] touch_presentation: AdaptivePresentation,
    #[props(default)] presentation: Option<AdaptivePresentation>,
) -> Element {
    let mut is_touch = use_signal(|| false);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let resolved = presentation.unwrap_or_else(|| {
        if is_touch() {
            touch_presentation
        } else {
            AdaptivePresentation::Dialog
        }
    });
    rsx! {
        span { hidden: true, onmounted: move |_| {
            if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
            let mut eval = document::eval(r#"
                const query = matchMedia('(max-width: 1024px) and (pointer: coarse) and (hover: none)');
                const update = () => dioxus.send(query.matches);
                query.addEventListener('change', update);
                try { update(); await dioxus.recv(); }
                finally { query.removeEventListener('change', update); }
            "#);
            controller.set(Some(eval));
            spawn(async move {
                while let Ok(matches) = eval.recv::<bool>().await { is_touch.set(matches); }
            });
        } }
        if resolved == AdaptivePresentation::BottomSheet {
            BottomSheet { is_open, on_open_change, purpose, label: title.clone(), height: BottomSheetHeight::Tall,
                VStack { gap: SpacingStep::Four,
                    h3 { "{title}" }
                    {children}
                    {footer}
                }
            }
        } else {
            Dialog { is_open, on_open_change, purpose, label: title.clone(), width: SizeValue::from(480),
                variant: if resolved == AdaptivePresentation::Fullscreen { DialogVariant::Fullscreen } else { DialogVariant::Standard },
                Layout { height: if resolved == AdaptivePresentation::Fullscreen { LayoutHeight::Fill } else { LayoutHeight::Auto },
                    header: rsx! { DialogHeader { title: rsx! { "{title}" }, on_open_change } },
                    footer: footer.map(|footer| rsx! { LayoutFooter { {footer} } }),
                    LayoutContent { {children} }
                }
            }
        }
    }
}

#[component]
fn DialogAdaptiveExample() -> Element {
    let mut is_open = use_signal(|| false);
    let mut presentation = use_signal(|| None);
    let mut name = use_signal(|| "Ruby Cheung".to_owned());
    let mut email = use_signal(|| "ruby@example.com".to_owned());
    let mut notes = use_signal(String::new);
    rsx! {
        section { id: "dialog-adaptive-example",
            h3 { "Dialog — Adaptive presentation" }
            p { "This example opts into a bottom sheet at lg and below on devices with a coarse primary pointer and no hover. Forms still require Escape or an explicit action to close; destructive confirmations are not switched to a sheet." }
            label { "Presentation override " select { id: "dialog-presentation-override", onchange: move |event| presentation.set(match event.value().as_str() {
                "dialog" => Some(AdaptivePresentation::Dialog),
                "fullscreen" => Some(AdaptivePresentation::Fullscreen),
                "bottom-sheet" => Some(AdaptivePresentation::BottomSheet),
                _ => None,
            }),
                option { value: "auto", "Automatic" }
                option { value: "dialog", "Dialog" }
                option { value: "fullscreen", "Fullscreen" }
                option { value: "bottom-sheet", "Bottom sheet" }
            } }
            Button { id: "dialog-adaptive-trigger", label: "Edit profile (adaptive)", onclick: move |_| is_open.set(true) }
            AdaptiveDialog { is_open: is_open(), on_open_change: move |next| is_open.set(next), title: "Edit profile",
                purpose: DialogPurpose::Form, touch_presentation: AdaptivePresentation::BottomSheet, presentation: presentation(),
                footer: rsx! { DialogActions {
                    Button { label: "Cancel", variant: ButtonVariant::Secondary, onclick: move |_| is_open.set(false) }
                    Button { label: "Save profile", onclick: move |_| is_open.set(false) }
                } },
                VStack { gap: SpacingStep::Four,
                    TextInput { label: "Name", value: name(), on_change: move |next| name.set(next) }
                    TextInput { label: "Email", input_type: TextInputType::Email, value: email(), on_change: move |next| email.set(next) }
                    TextArea { label: "Notes", rows: 6, value: notes(), on_change: move |next| notes.set(next) }
                }
            }
        }
    }
}
