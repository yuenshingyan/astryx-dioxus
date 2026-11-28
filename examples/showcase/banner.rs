use dioxus::prelude::*;

use astryx_dioxus::{
    Banner, BannerContainer, BannerStatus, Button, ButtonSize, ButtonVariant, Elevation,
    SpacingStep, VStack,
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
            h3 { "Urgent message with retry" }
            UrgentBanner {}
        }
    }
}

#[component]
fn UrgentBanner() -> Element {
    let mut retried = use_signal(|| false);
    rsx! {
        Banner { id: "payment-banner", status: BannerStatus::ERROR, title: "Payment failed.", is_urgent: true, is_dismissable: true,
            description: rsx! { "Check your payment details." },
            end_content: rsx! { Button { label: "Retry", variant: ButtonVariant::Ghost, onclick: move |_| retried.set(true) } },
        }
        output { id: "banner-demo-result", if retried() { "Retry requested" } }
    }
}
