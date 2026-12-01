use astryx_dioxus::{EntryAnimationPreset, use_entry_animation, use_entry_animation_scope};
use dioxus::prelude::*;

#[component]
pub fn UseEntryAnimationExamples() -> Element {
    use_entry_animation_scope();
    let mut email = use_signal(String::new);
    let mut has_error = use_signal(|| false);
    let mut has_toast = use_signal(|| false);
    let mut is_expanded = use_signal(|| false);

    rsx! {
        section { id: "use-entry-animation-examples",
            h2 { "Entry animation" }
            AnimatedContent { "This content is already present on page load and does not animate." }

            h3 { "Validation message" }
            form {
                novalidate: true,
                onsubmit: move |event| {
                    event.prevent_default();
                    has_error.set(!email.read().contains('@'));
                },
                label { r#for: "entry-email", "Email address" }
                input {
                    id: "entry-email",
                    r#type: "email",
                    value: "{email}",
                    aria_invalid: has_error(),
                    aria_describedby: "entry-email-error",
                    oninput: move |event| {
                        email.set(event.value());
                        has_error.set(false);
                    },
                }
                button { r#type: "submit", "Validate" }
                div { id: "entry-email-error", role: "alert",
                    if has_error() {
                        AnimatedContent { "Enter a valid email address." }
                    }
                }
            }

            h3 { "Toast" }
            button {
                r#type: "button",
                onclick: move |_| has_toast.toggle(),
                if has_toast() { "Dismiss notification" } else { "Show notification" }
            }
            div { role: "status",
                if has_toast() {
                    AnimatedContent { preset: EntryAnimationPreset::SlideUp, "Your changes were saved." }
                }
            }

            h3 { "Expanding section" }
            button {
                r#type: "button",
                aria_expanded: is_expanded(),
                aria_controls: "entry-details",
                onclick: move |_| is_expanded.toggle(),
                "Details"
            }
            div { id: "entry-details",
                if is_expanded() {
                    AnimatedContent { preset: EntryAnimationPreset::ScaleIn, "Your changes are synced to this device." }
                    AnimatedContent { preset: EntryAnimationPreset::FadeIn, "Last checked just now." }
                }
            }
        }
    }
}

#[component]
fn AnimatedContent(preset: Option<EntryAnimationPreset>, children: Element) -> Element {
    let entry = use_entry_animation(preset);
    rsx! {
        div {
            class: "entry-example-content",
            style: "padding-block: var(--spacing-2)",
            onmounted: move |event| {
                if let Some(entry) = entry {
                    entry.apply_on_mount(&event);
                }
            },
            {children}
        }
    }
}
