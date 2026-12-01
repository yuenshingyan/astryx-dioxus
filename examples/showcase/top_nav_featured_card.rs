use dioxus::prelude::*;

use astryx_dioxus::{TopNav, TopNavMegaMenu, TopNavMegaMenuFeaturedCard, TopNavMegaMenuItem};

const ART: Asset = asset!("/tests/fixtures/media-theme/light-scene-horizontal-1.png");

#[component]
pub(super) fn TopNavFeaturedCardExamples() -> Element {
    rsx! {
        section { id: "top-nav-featured-card-examples", "data-astryx-theme": "neutral",
            h2 { "TopNavMegaMenuFeaturedCard" }
            h3 { "TopNavMegaMenuFeaturedCard — Basic" }
            TopNavMegaMenuFeaturedCard { id: "featured-card-basic", style: "max-width:320px",
                title: "What's New", description: "Check out the latest features and improvements in the Q2 release.",
                link_label: "Read the changelog", link_href: "#changelog",
            }
            h3 { "Top Nav Mega Menu Featured Card" }
            TopNav { label: "Featured card showcase",
                start_content: rsx! {
                    TopNavMegaMenu { label: "Products",
                        items: rsx! {
                            TopNavMegaMenuItem { title: "Changelog", href: "#changelog" }
                        },
                        featured: rsx! {
                            TopNavMegaMenuFeaturedCard { id: "featured-card-release",
                                title: "Introducing v2.0",
                                description: "Our biggest release yet with new components, faster builds, and a refreshed design language.",
                                link_label: "Explore the release", link_href: "#release",
                            }
                        },
                    }
                },
            }
            p { id: "changelog", "Q2 changelog" }
            p { id: "release", "Release v2.0" }
            h3 { "Informative image and custom content" }
            TopNavMegaMenuFeaturedCard { id: "featured-card-informative", style: "max-width:320px",
                title: "Photo of the week", description: "From the travel collection.",
                image: ART.to_string(), image_alt: "Waves breaking below a coastal bluff",
                small { "Gallery picks are updated every Friday." }
            }
            h3 { "Decorative image and RTL" }
            TopNavMegaMenuFeaturedCard { id: "featured-card-rtl", dir: "rtl", style: "width:240px;max-width:100%",
                title: "أخبار المنتج", link_label: "اقرأ المزيد", link_href: "#release", image: ART.to_string(),
            }
        }
    }
}
