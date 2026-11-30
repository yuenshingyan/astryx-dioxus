use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Link, MetadataList, MetadataListItem, MetadataListLabelConfig,
    MetadataListLabelPosition,
};

fn mark_mounted_item(_event: MountedEvent) {
    #[cfg(target_arch = "wasm32")]
    if let Some(element) = _event.data().downcast::<web_sys::Element>() {
        let _ = element.set_attribute("data-metadata-mounted", "true");
    }
}

#[component]
pub(super) fn MetadataListItemExamples() -> Element {
    rsx! {
        section { id: "metadata-list-item-examples", "data-astryx-theme": "neutral",
            h2 { "MetadataListItem examples" }
            h3 { "MetadataListItem — Basic" }
            MetadataList { id: "metadata-deployment",
                title: rsx! { "Deployment" },
                MetadataListItem { label: "Environment", "data-testid": "metadata-environment", "Production" }
                MetadataListItem { label: "Status", Badge { label: "Healthy", variant: BadgeVariant::GREEN } }
                MetadataListItem { label: "Version", "v2.14.0" }
                MetadataListItem { label: "Last deployed", "June 12, 2026" }
            }
            h3 { "MetadataListItem" }
            MetadataList { id: "metadata-project",
                title: rsx! { "Project Details" },
                MetadataListItem { label: "Name", "Design System v2" }
                MetadataListItem { label: "Status", Badge { label: "Active", variant: BadgeVariant::GREEN } }
                MetadataListItem { label: "Owner", Link { href: "#", "Alice Johnson" } }
                MetadataListItem { label: "Created", "January 15, 2025" }
                MetadataListItem { label: "Priority", Badge { label: "High", variant: BadgeVariant::RED } }
                MetadataListItem { label: "Repository", Link { href: "#", "github.com/org/design-system" } }
            }
            MetadataListItemLayoutProbe {}
        }
    }
}

#[component]
fn MetadataListItemLayoutProbe() -> Element {
    let mut is_stacked = use_signal(|| false);
    let mut clicks = use_signal(|| 0);
    rsx! {
        h3 { "Item layout and caller attributes" }
        button { id: "metadata-item-layout-toggle", r#type: "button", onclick: move |_| is_stacked.toggle(), "Toggle label position" }
        MetadataList { id: "metadata-item-layout",
            label: MetadataListLabelConfig {
                position: Some(if is_stacked() { MetadataListLabelPosition::Top } else { MetadataListLabelPosition::Start }),
                width: None,
            },
            MetadataListItem {
                label: "Region", id: "metadata-item-root", "data-testid": "metadata-item-region",
                class: "metadata-item-probe", style: "outline-offset:3px",
                attributes: vec![
                    Attribute::new("class", "metadata-item-raw", None, false),
                    Attribute::new("outline-offset", "0px", Some("style"), false),
                    Attribute::new("style", "outline-offset:1px", None, false),
                    Attribute::new("margin-block-start", "0px", Some("style"), false),
                    onmounted(mark_mounted_item),
                    onclick(move |_| clicks += 1),
                ],
                icon: rsx! { span { "aria-hidden": "true", "◆" } },
                "North America"
            }
        }
        output { id: "metadata-item-clicks", "{clicks}" }
    }
}
