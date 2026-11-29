use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarPixelSize, AvatarSize, Badge, List, ListDensity, ListEdge, ListItem,
    ListMarkerStyle,
};

#[component]
pub(super) fn ListExamples() -> Element {
    rsx! {
        section { id: "list-examples",
            h2 { "List" }
            ListShowcase { id: "settings-list" }
            h3 { "List — Basic" }
            ListBasicList {}
            h3 { "List — Bulleted Features" }
            ListBulletedFeatures {}
            h3 { "List — Message List" }
            ListMessageList {}
            h3 { "List — Ordered Steps" }
            ListOrderedSteps {}
            List { id: "native-rows-list", header: rsx! { h3 { "Setup resources" } }, list_style: ListMarkerStyle::Decimal,
                density: ListDensity::Compact, start: 3,
                li { a { href: "#settings-list", "Review settings" } }
                li { a { href: "#steps-list", "Read the installation steps" } }
            }
            h3 { "ListItem: Bullets and dividers" }
            List { id: "list-item-features", list_style: ListMarkerStyle::Circle,
                edge: ListEdge::Flush, density: ListDensity::Spacious, has_dividers: true,
                ListItem { label: "Notifications" }
                ListItem { label: "Privacy" }
            }
        }
    }
}

#[component]
fn ListShowcase(#[props(into)] id: String) -> Element {
    rsx! {
        List { id,
            ListItem { label: "Notifications", description: Some("Manage your alerts".into()) }
            ListItem { label: "Privacy", description: Some("Control your data".into()) }
            ListItem { label: "Security", description: Some("Password and 2FA".into()) }
        }
    }
}

#[component]
fn ListBasicList() -> Element {
    rsx! { ListShowcase { id: "list-basic" } }
}

#[component]
fn ListBulletedFeatures() -> Element {
    rsx! {
        List { id: "list-bulleted-features", list_style: ListMarkerStyle::Disc,
            ListItem { label: "Accessible by default" }
            ListItem { label: "Themeable with StyleX" }
            ListItem { label: "Composable and extensible" }
        }
    }
}

#[component]
fn ListMessageList() -> Element {
    let messages = [
        (
            "Alex Johnson",
            "Hey, are we still on for lunch tomorrow?",
            Some("2"),
        ),
        (
            "Sam Rivera",
            "I pushed the latest changes to the repo",
            None,
        ),
        (
            "Jordan Lee",
            "Can you review the design spec when you get a chance?",
            Some("5"),
        ),
    ];
    rsx! {
        List { id: "list-messages", has_dividers: true,
            for (name, preview, unread) in messages {
                ListItem { key: "{name}", label: name, description: Some(preview.into()),
                    start_content: rsx! { Avatar { name, size: AvatarSize::Pixels(AvatarPixelSize::Px40) } },
                    end_content: unread.map(|count| rsx! { Badge { label: count } }),
                }
            }
        }
    }
}

#[component]
fn ListOrderedSteps() -> Element {
    rsx! {
        List { id: "steps-list", list_style: ListMarkerStyle::Decimal,
            ListItem { label: "Install the package", description: Some("npm install @astryxdesign/core".into()) }
            ListItem { label: "Import components", description: Some("import { List } from '@astryxdesign/core'".into()) }
            ListItem { label: "Start building", description: Some("Use components in your app".into()) }
        }
    }
}
