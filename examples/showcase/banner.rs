use std::future::Future;
use std::pin::Pin;

use dioxus::prelude::*;

use astryx_dioxus::{
    Banner, BannerCollapsible, BannerContainer, BannerStatus, Button, ButtonSize, ButtonVariant,
    Elevation, Icon, List, ListDensity, ListItem, SpacingStep, Text, TextColor, TextType, VStack,
    use_announce,
};

#[component]
pub(super) fn BannerExamples() -> Element {
    rsx! {
        section { id: "banner-examples",
            h2 { "Banner" }
            h3 { "Banner — Statuses" }
            VStack { id: "banner-status-showcase", gap: SpacingStep::Three, style: "max-width: 800px;",
                Banner { status: BannerStatus::INFO, title: "A new software update is available." }
                Banner { status: BannerStatus::SUCCESS, title: "Your changes have been saved." }
                Banner { status: BannerStatus::WARNING, title: "Your trial expires in 3 days.",
                    description: rsx! { "Upgrade to keep access to all features." },
                }
                Banner { status: BannerStatus::ERROR, title: "Payment failed.",
                    description: rsx! { "Update your billing information to continue." },
                }
            }
            h3 { "Banner — Statuses (with descriptions)" }
            VStack { id: "banner-statuses", gap: SpacingStep::Three,
                for (status, title, description) in [
                    (BannerStatus::INFO, "A new software update is available", "Version 2.4.1 includes performance improvements and bug fixes."),
                    (BannerStatus::SUCCESS, "Changes saved", "Your profile information has been updated successfully."),
                    (BannerStatus::WARNING, "Storage almost full", "You have used 90% of your available storage."),
                    (BannerStatus::ERROR, "Build failed", "3 tests did not pass. Check the logs for details."),
                ] {
                    Banner { key: "{title}", status, title, description: rsx! { "{description}" } }
                }
            }
            h3 { "Banner — Dismiss" }
            VStack { id: "banner-dismiss", gap: SpacingStep::Three,
                for (status, title, description) in [
                    (BannerStatus::SUCCESS, "Deployment complete", "Version 3.2.0 is now live in production."),
                    (BannerStatus::WARNING, "Scheduled maintenance tonight", "The system will be briefly unavailable from 2:00–3:00 AM."),
                    (BannerStatus::INFO, "New feature available", "Try the new dashboard layout in Settings."),
                ] {
                    Banner { key: "{title}", status, title, description: rsx! { "{description}" }, is_dismissable: true }
                }
            }
            h3 { "Banner — Floating" }
            Banner { id: "banner-floating", status: BannerStatus::INFO, title: "You have unsaved changes",
                description: rsx! { "A raised banner reads as an overlay floating above the page." },
                elevation: Elevation::Med,
            }
            h3 { "Banner — Full Width" }
            VStack { id: "banner-full-width", gap: SpacingStep::Three,
                Banner { status: BannerStatus::WARNING, title: "Scheduled downtime",
                    description: rsx! { "All services will be unavailable on Sunday from 2:00–4:00 AM." },
                    container: BannerContainer::SECTION, is_dismissable: true,
                }
                Banner { status: BannerStatus::INFO, title: "Welcome to the new dashboard",
                    description: rsx! { "We have redesigned the layout based on your feedback." },
                    container: BannerContainer::SECTION,
                    end_content: rsx! { Button { label: "Take a tour", variant: ButtonVariant::Secondary, size: ButtonSize::Small } },
                }
            }
            h3 { "Banner — Action" }
            VStack { id: "banner-action", gap: SpacingStep::Three,
                for (status, title, description, label) in [
                    (BannerStatus::INFO, "Your trial expires in 3 days", "Upgrade now to keep access to all features.", "Upgrade"),
                    (BannerStatus::WARNING, "API key expires soon", "Generate a new key before December 1 to avoid service interruption.", "Renew key"),
                    (BannerStatus::ERROR, "Payment failed", "We could not process your last payment.", "Retry"),
                ] {
                    Banner { key: "{title}", status, title, description: rsx! { "{description}" },
                        end_content: rsx! { Button { label, variant: ButtonVariant::Secondary, size: ButtonSize::Small } },
                    }
                }
            }
            h3 { "Banner — Collapsible" }
            VStack { id: "banner-collapsible", gap: SpacingStep::Three,
                h4 { "Starts open" }
                ConfigurationBanner { id: "banner-starts-open", initial_disclosure: BannerCollapsible::Uncontrolled { default_is_open: true } }
                h4 { "Always visible (no toggle)" }
                ConfigurationBanner { id: "banner-always-visible", initial_disclosure: BannerCollapsible::Disabled }
            }
            h3 { "Banner — Controlled disclosure" }
            ControlledBanner {}
            h3 { "Announce an async outcome from its transition handler" }
            SaveSettings {}
            h3 { "Urgent message with retry" }
            UrgentBanner {}
        }
    }
}

#[component]
fn ConfigurationBanner(id: &'static str, initial_disclosure: BannerCollapsible) -> Element {
    rsx! {
        Banner {
            id,
            status: BannerStatus::WARNING,
            title: "Configuration changes detected",
            description: rsx! { "Review the changes before they take effect." },
            end_content: rsx! { Button { label: "Review", variant: ButtonVariant::Secondary, size: ButtonSize::Small } },
            is_dismissable: true,
            collapsible: initial_disclosure,
            VStack { gap: SpacingStep::Two,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Changed settings:" }
                List { density: ListDensity::Compact,
                    ListItem { label: "Authentication method updated" }
                    ListItem { label: "Rate limits modified" }
                }
            }
        }
    }
}

#[component]
fn ControlledBanner() -> Element {
    let mut is_open = use_signal(|| false);
    let mut should_apply = use_signal(|| false);
    let mut request_count = use_signal(|| 0);
    let mut dismiss_count = use_signal(|| 0);
    let on_open_change = use_callback(move |requested_open| {
        request_count += 1;
        if should_apply() {
            is_open.set(requested_open);
        }
    });
    rsx! {
        VStack { gap: SpacingStep::Two,
            label {
                input { id: "banner-apply-toggle", r#type: "checkbox", checked: should_apply(), onchange: move |event| should_apply.set(event.checked()) }
                " Apply disclosure requests"
            }
            Banner {
                id: "banner-controlled",
                status: BannerStatus::INFO,
                title_content: rsx! { strong { "Review sync settings" } },
                icon: rsx! { Icon { icon: "check" } },
                collapsible: BannerCollapsible::Controlled { is_open: is_open(), on_open_change },
                is_dismissable: true,
                dismiss_label: "Hide sync notice",
                on_dismiss: move |_| dismiss_count += 1,
                p { "Sync runs automatically every hour." }
            }
            p { id: "banner-request-count", "Disclosure requests: {request_count}" }
            p { id: "banner-dismiss-count", "Dismissals: {dismiss_count}" }
        }
    }
}

#[component]
fn SaveSettings() -> Element {
    let announce = use_announce("banner-save-settings");
    let mut should_fail = use_signal(|| false);
    let mut result = use_signal(|| None::<bool>);
    rsx! {
        VStack { id: "banner-save-settings", gap: SpacingStep::Two,
            label {
                input { r#type: "checkbox", checked: should_fail(), onchange: move |event| should_fail.set(event.checked()) }
                " Simulate a save failure"
            }
            Button {
                label: "Save settings",
                click_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                    let should_fail = should_fail();
                    Box::pin(async move {
                        let is_saved = save_settings(should_fail).await.is_ok();
                        result.set(Some(is_saved));
                        announce.call(if is_saved { "Settings saved" } else { "Settings could not be saved" }.into());
                    })
                },
            }
            if let Some(is_saved) = result() {
                Banner {
                    status: if is_saved { BannerStatus::SUCCESS } else { BannerStatus::ERROR },
                    title: if is_saved { "Settings saved" } else { "Save failed" },
                }
            }
        }
    }
}

async fn save_settings(should_fail: bool) -> Result<(), ()> {
    // The example simulates a request without depending on a backend.
    document::eval(
        "let timer; try { await Promise.race([new Promise(resolve => timer = setTimeout(resolve, 300)), dioxus.recv().catch(() => null)]); } finally { clearTimeout(timer); } return true;",
    )
    .await
    .map_err(|_| ())?;
    if should_fail { Err(()) } else { Ok(()) }
}

#[component]
fn UrgentBanner() -> Element {
    let mut retried = use_signal(|| false);
    rsx! {
        Banner { id: "payment-banner", status: BannerStatus::ERROR, title: "Payment failed.", is_urgent: true, is_dismissable: true,
            description: rsx! { "Check your payment details." },
            end_content: rsx! { Button { label: "Retry", variant: ButtonVariant::Ghost, onclick: move |_| retried.set(true) } },
            p { "Retrying will not charge you twice." }
        }
        output { id: "banner-demo-result", if retried() { "Retry requested" } }
    }
}
