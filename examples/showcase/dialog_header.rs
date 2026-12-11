use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, Button, Card, CardVariant, Dialog, DialogHeader, Icon, IconSize, Layout, LayoutContent,
    LayoutHeight, Link, Text, TextColor,
};

#[component]
fn Preview(
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    children: Element,
) -> Element {
    rsx! {
        div { id,
            Dialog { is_open: true, is_inline: true, on_open_change: |_| {},
                Layout {
                    header: rsx! { DialogHeader { title: rsx! { "{title}" }, subtitle: rsx! { "{subtitle}" },
                        is_inline: true, on_open_change: |_| {},
                    } },
                    content: rsx! { LayoutContent { {children} } },
                }
            }
        }
    }
}

#[component]
pub(super) fn DialogHeaderExamples() -> Element {
    let mut is_open = use_signal(|| false);
    let mut close_requests = use_signal(|| 0_u32);
    let mut requested_open = use_signal(|| None::<bool>);
    rsx! {
        section { id: "dialog-header-examples", "data-astryx-theme": "neutral",
            h2 { "DialogHeader" }
            p { "Inline header previews and a standalone title-focus probe." }
            h3 { "Basic template preview" }
            Preview { id: "dialog-header-template-basic",
                title: "Invite teammates", subtitle: "Send invitations to join your workspace",
                Text { color: TextColor::SECONDARY, "Dialog body content goes here." }
            }
            h3 { "Showcase" }
            Preview { id: "dialog-header-template-showcase",
                title: "Edit Profile", subtitle: "Update your personal information",
                Card { variant: CardVariant::MUTED,
                    Text { color: TextColor::SECONDARY, "Dialog body content goes here." }
                }
            }
            div { id: "dialog-header-inline-basic",
                h3 { "Basic" }
                Layout { height: LayoutHeight::Auto, style: "max-width:420px",
                    header: rsx! {
                        DialogHeader { title: rsx! { "Delete file?" },
                            subtitle: rsx! { "This action cannot be undone." }, is_inline: true,
                        }
                    },
                }
            }
            div { id: "dialog-header-inline-close",
                h3 { "With close button" }
                Layout { height: LayoutHeight::Auto, style: "max-width:420px",
                    header: rsx! {
                        DialogHeader { title: rsx! { "Settings" }, is_inline: true,
                            on_open_change: move |next| {
                                requested_open.set(Some(next));
                                close_requests += 1;
                            },
                        }
                    },
                }
                output { id: "dialog-header-close-result",
                    "data-count": "{close_requests}",
                    "data-requested-open": requested_open().map(|value| value.to_string()),
                    "Close requests: {close_requests}"
                }
            }
            div { id: "dialog-header-inline-link",
                h3 { "With a link in the subtitle" }
                Layout { height: LayoutHeight::Auto, style: "max-width:420px",
                    header: rsx! {
                        DialogHeader { title: rsx! { "Share conversation" }, is_inline: true,
                            subtitle: rsx! {
                                "Anyone with the link can view it. Review the "
                                Link { href: "#sharing-policy", "sharing policy" }
                                " first."
                            },
                        }
                    },
                }
            }
            div { id: "dialog-header-inline-slots",
                h3 { "With start and end content" }
                Layout { height: LayoutHeight::Auto, style: "max-width:420px",
                    header: rsx! {
                        DialogHeader { title: rsx! { "Notifications" }, is_inline: true,
                            start_content: rsx! { Icon { icon: "chevronLeft", size: IconSize::Small } },
                            end_content: rsx! { Badge { label: "3" } },
                        }
                    },
                }
            }
            h3 { "Title focus" }
            Button { id: "dialog-header-open", label: "Mount header", onclick: move |_| is_open.set(true) }
            if is_open() {
                div { role: "dialog", "aria-labelledby": "dialog-header-test-title",
                    DialogHeader { title: rsx! { "Details" }, title_id: "dialog-header-test-title", on_open_change: move |next| is_open.set(next) }
                }
            }
        }
    }
}
