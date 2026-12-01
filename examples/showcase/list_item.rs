use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Badge, BadgeVariant, Icon, IconSize, ItemAlign, ItemLabel, List,
    ListDensity, ListItem, Text, TextColor,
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
            ListItem { label: "Notifications", description: Some("Push, email, and SMS alerts".into()),
                start_content: rsx! { Icon { icon: "info" } },
                end_content: rsx! { Badge { label: "3 new", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: "Privacy", description: Some("Manage data sharing preferences".into()),
                start_content: rsx! { Icon { icon: "eyeSlash" } },
            }
            ListItem { label: "Appearance", description: Some("Theme, font size, and display".into()),
                start_content: rsx! { Icon { icon: "wrench" } },
            }
            ListItem { label: "Billing", description: Some("Plans and payment methods".into()),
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
            ListItem { label: "Ada Lovelace", description: Some("Design systems engineer".into()),
                start_content: rsx! { Avatar { name: "Ada Lovelace", size: AvatarSize::Small } },
                end_content: rsx! { Badge { label: "Owner", variant: BadgeVariant::PURPLE } },
            }
            ListItem { label: "Grace Hopper", description: Some("Platform infrastructure".into()),
                start_content: rsx! { Avatar { name: "Grace Hopper", size: AvatarSize::Small } },
                end_content: rsx! { Badge { label: "On call", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: "Invite teammate", description: Some("Send an invitation to collaborate".into()),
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
                start_content: rsx! { Icon { icon: "check", size: IconSize::Small, color: "success" } },
                end_content: rsx! { Badge { label: "3", variant: BadgeVariant::BLUE } },
            }
            ListItem { label: "Security review", description: Some("Waiting on approval".into()),
                start_content: rsx! { Icon { icon: "warning", size: IconSize::Small, color: "warning" } },
                end_content: rsx! { Text { color: TextColor::SECONDARY, "Yesterday" } },
            }
            ListItem { label: "Old incident report", description: Some("Archived and read-only".into()),
                start_content: rsx! { Icon { icon: "copy", size: IconSize::Small, color: "secondary" } },
                end_content: rsx! { Text { color: TextColor::SECONDARY, "Apr 12" } },
            }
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
