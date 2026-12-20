use dioxus::events::{
    onclick as click_attribute, onmounted as mounted_attribute, onpointerdown as pointer_attribute,
};
use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Badge, BadgeVariant, ClickableContainerRef, Icon, IconSize, ItemAlign,
    ItemLabel, List, ListDensity, ListItem, Text, TextColor,
};

#[component]
pub(super) fn ListItemExamples() -> Element {
    rsx! {
        section { id: "list-item-examples",
            h2 { "ListItem" }
            ListItemShowcase {}
            h3 { "List Item — Basic" }
            ListItemBasicItem {}
            h3 { "List Item — Media" }
            ListItemWithMedia {}
            h3 { "List Item — Metadata" }
            ListItemWithMetadata {}
            h3 { "Alignment and overflow" }
            ListItemAlignment {}
            h3 { "Static rows" }
            ListItemStatic {}
            h3 { "Action and delegation diagnostics" }
            ListItemActionProbes {}
        }
    }
}

#[component]
fn ListItemBasicItem() -> Element {
    rsx! {
        List { id: "list-item-basic", header: rsx! { "Account settings" }, has_dividers: true,
            ListItem { label: "Profile", description: Some("Name, avatar, and bio".into()) }
            ListItem { label: "Notifications", description: Some("Email and push alerts".into()) }
            ListItem { label: "Security", description: Some("Password and two-factor auth".into()) }
        }
    }
}

#[component]
fn ListItemShowcase() -> Element {
    rsx! {
        List { id: "list-item-showcase", header: rsx! { "Settings" }, has_dividers: true,
            ListItem { label: "Notifications", description: Some("Push, email, and SMS alerts".into()), onclick: move |_| {},
                start_content: rsx! { Icon { icon: "info" } },
                end_content: rsx! { Badge { label: "3 new", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: "Privacy", description: Some("Manage data sharing preferences".into()), onclick: move |_| {},
                start_content: rsx! { Icon { icon: "eyeSlash" } },
            }
            ListItem { label: "Appearance", description: Some("Theme, font size, and display".into()), onclick: move |_| {},
                start_content: rsx! { Icon { icon: "wrench" } },
            }
            ListItem { label: "Billing", description: Some("Plans and payment methods".into()), onclick: move |_| {},
                start_content: rsx! { Icon { icon: "copy" } },
                end_content: rsx! { Badge { label: "Pro", variant: BadgeVariant::PURPLE } },
            }
        }
    }
}

#[component]
fn ListItemWithMedia() -> Element {
    rsx! {
        List { id: "list-item-media", header: rsx! { "Team" }, has_dividers: true,
            ListItem { label: "Ada Lovelace", description: Some("Design systems engineer".into()), onclick: move |_| {},
                start_content: rsx! { Avatar { name: "Ada Lovelace", size: AvatarSize::Small } },
                end_content: rsx! { Badge { label: "Owner", variant: BadgeVariant::PURPLE } },
            }
            ListItem { label: "Grace Hopper", description: Some("Platform infrastructure".into()), onclick: move |_| {},
                start_content: rsx! { Avatar { name: "Grace Hopper", size: AvatarSize::Small } },
                end_content: rsx! { Badge { label: "On call", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: "Invite teammate", description: Some("Send an invitation to collaborate".into()), onclick: move |_| {},
                start_content: rsx! { Icon { icon: "info", size: IconSize::Small, color: "secondary" } },
            }
        }
    }
}

#[component]
fn ListItemWithMetadata() -> Element {
    rsx! {
        List { id: "list-item-metadata", header: rsx! { "Inbox" }, density: ListDensity::Compact, has_dividers: true,
            ListItem { label: "Launch checklist", description: Some("3 tasks still need an owner".into()),
                is_selected: true, onclick: move |_| {},
                start_content: rsx! { Icon { icon: "check", size: IconSize::Small, color: "success" } },
                end_content: rsx! { Badge { label: "3", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: "Security review", description: Some("Waiting on approval".into()), onclick: move |_| {},
                start_content: rsx! { Icon { icon: "warning", size: IconSize::Small, color: "warning" } },
                end_content: rsx! { Text { color: TextColor::SECONDARY, "Yesterday" } },
            }
            ListItem { label: "Old incident report", description: Some("Archived and read-only".into()), is_disabled: true,
                start_content: rsx! { Icon { icon: "copy", size: IconSize::Small, color: "secondary" } },
                end_content: rsx! { Text { color: TextColor::SECONDARY, "Apr 12" } },
            }
        }
    }
}

#[component]
fn ListItemStatic() -> Element {
    rsx! {
        List { id: "list-item-static", has_dividers: true,
            ListItem { label: "Static label", description: Some("Static description".into()),
                start_content: rsx! { Icon { icon: "info" } },
                end_content: rsx! { Badge { label: "New", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: ItemLabel::Rich(rsx! { strong { "Static rich label" } }),
                description: Some(ItemLabel::Rich(rsx! { em { "Static rich description" } })),
                start_content: rsx! { Avatar { name: "Ada Lovelace", size: AvatarSize::Small } },
                end_content: rsx! { time { datetime: "2026-04-12", "Apr 12" } },
            }
        }
    }
}

// These probes exercise the public boundary independently of the source's no-op recipes.
#[component]
fn ListItemActionProbes() -> Element {
    let mut action_count = use_signal(|| 0_u32);
    let mut bubble_count = use_signal(|| 0_u32);
    let mut slot_count = use_signal(|| 0_u32);
    let mut payload = use_signal(String::new);
    let mut is_disabled = use_signal(|| true);
    let mut is_selected = use_signal(|| false);
    let mut should_cancel = use_signal(|| false);
    let interactive_ref = use_signal(ClickableContainerRef::default);
    let mut delegate_count = use_signal(|| 0_u32);
    let mut independent_count = use_signal(|| 0_u32);
    let mut ignored_count = use_signal(|| 0_u32);
    let mut root_count = use_signal(|| 0_u32);
    let mut pointer_count = use_signal(|| 0_u32);
    let mut mount_count = use_signal(|| 0_u32);
    let mut is_delegate_disabled = use_signal(|| false);
    rsx! {
        div { id: "list-item-action-probes",
            button { id: "list-item-before-disabled", "Before disabled rows" }
            List {
                ListItem { id: "list-item-disabled-action", label: "Toggleable action", is_disabled: is_disabled(),
                    onclick: move |_| action_count += 1,
                    end_content: rsx! { button { id: "list-item-disabled-slot", onclick: move |_| slot_count += 1, "Independent disabled-row slot" } },
                }
                ListItem { id: "list-item-disabled-link", label: "Toggleable link", is_disabled: is_disabled(),
                    href: "#list-item-link-destination", target: "_self", rel: "author",
                }
            }
            button { id: "list-item-after-disabled", "After disabled rows" }
            button { id: "list-item-toggle-disabled", onclick: move |_| is_disabled.toggle(), "Toggle disabled" }
            button { id: "list-item-toggle-selected", onclick: move |_| is_selected.toggle(), "Toggle selected" }
            button { id: "list-item-toggle-cancel", onclick: move |_| should_cancel.toggle(), "Toggle callback cancellation" }
            div { id: "list-item-callback-parent", onclick: move |_| bubble_count += 1,
                List {
                    ListItem { id: "list-item-enabled-action", label: "Native callback", is_selected: is_selected(),
                        onclick: move |event: MouseEvent| {
                            payload.set(format!("button:{:?};point:{},{};modifiers:{:?}",
                                event.trigger_button(), event.client_coordinates().x,
                                event.client_coordinates().y, event.modifiers()));
                            action_count += 1;
                            if should_cancel() { event.prevent_default(); event.stop_propagation(); }
                        },
                        start_content: rsx! { input { id: "list-item-action-slot", r#type: "checkbox", "aria-label": "Independent leading control",
                            onclick: move |_| slot_count += 1,
                        } },
                        end_content: rsx! { button { id: "list-item-action-end", onclick: move |_| slot_count += 1, "Independent trailing control" } },
                    }
                }
            }
            List {
                ListItem { id: "list-item-link-precedence", label: "Link wins over callback", href: "#list-item-link-destination",
                    target: "_self", onclick: move |_| ignored_count += 1,
                }
                ListItem { id: "list-item-blank-link", label: "Exact blank tokens", href: "#list-item-link-destination",
                    target: "_blank", rel: "nofollow NOOPENER noreferrer nofollow",
                }
                ListItem { id: "list-item-invalid-target", label: "Invalid target", href: "#list-item-link-destination", target: "other" }
                ListItem { id: "list-item-unsafe-link", label: "Unsafe link", href: "javascript:alert(1)",
                    target: "_blank", onclick: move |_| ignored_count += 1,
                }
            }
            button { id: "list-item-before-delegate", "Before delegated row" }
            List {
                ListItem { id: "list-item-delegate", label: "Delegated checkbox", interactive_ref,
                    is_disabled: is_delegate_disabled(), href: "#list-item-must-not-navigate",
                    onclick: move |_| ignored_count += 1,
                    attributes: vec![
                        click_attribute(move |_| root_count += 1),
                        mounted_attribute(move |_| mount_count += 1),
                        pointer_attribute(move |_| pointer_count += 1),
                    ],
                    start_content: rsx! { input { id: "list-item-delegate-control", r#type: "checkbox", "aria-label": "Delegated checkbox",
                        onmounted: move |event| interactive_ref.read().mount(event),
                        onclick: move |_| delegate_count += 1,
                    } },
                    end_content: rsx! { button { id: "list-item-delegate-independent", onclick: move |_| independent_count += 1, "Independent delegated-row slot" } },
                }
            }
            button { id: "list-item-after-delegate", "After delegated row" }
            button { id: "list-item-toggle-delegate", onclick: move |_| is_delegate_disabled.toggle(), "Toggle delegated surface disabled" }
            output { id: "list-item-action-count", "{action_count}" }
            output { id: "list-item-bubble-count", "{bubble_count}" }
            output { id: "list-item-slot-count", "{slot_count}" }
            output { id: "list-item-payload", "{payload}" }
            output { id: "list-item-delegate-count", "{delegate_count}" }
            output { id: "list-item-independent-count", "{independent_count}" }
            output { id: "list-item-ignored-count", "{ignored_count}" }
            output { id: "list-item-root-count", "{root_count}" }
            output { id: "list-item-pointer-count", "{pointer_count}" }
            output { id: "list-item-mount-count", "{mount_count}" }
            span { id: "list-item-link-destination", "Link destination" }
        }
    }
}

#[component]
fn ListItemAlignment() -> Element {
    rsx! {
        List { id: "list-item-alignment", style: "inline-size: min(100%, 240px)", has_dividers: true,
            for (example, align) in [("Center", ItemAlign::Center), ("Start", ItemAlign::Start), ("First line", ItemAlign::FirstLine)] {
                ListItem { key: "{example}", align,
                    label: ItemLabel::Rich(rsx! { strong { "{example}: a rich label that wraps naturally" } }),
                    description: Some(ItemLabel::Rich(rsx! { em { "A rich description can also wrap to more than one line." } })),
                    start_content: rsx! { Icon { icon: "info", size: IconSize::Small } },
                    end_content: rsx! { Icon { icon: "chevronRight", size: IconSize::Small } },
                }
            }
            ListItem { id: "list-item-plain-overflow",
                label: "Plain string labels stay on one line and use an ellipsis",
                description: Some("Plain string descriptions also stay on one line".into()),
            }
        }
    }
}
