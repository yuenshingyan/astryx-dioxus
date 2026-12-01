use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{TopNavMegaMenu, TopNavMegaMenuItem, TopNavRenderMode, TopNavRenderProvider};

fn attribute_value<'a>(tag: &'a str, prefix: &str) -> &'a str {
    tag.split_once(prefix).unwrap().1.split('"').next().unwrap()
}

#[test]
fn desktop_disclosure_labels_a_panel_with_arbitrary_slots() {
    let html = render_element(rsx! {
        TopNavMegaMenu { label: "Products",
            items: rsx! { a { href: "#catalog", "Catalog" } },
            featured: rsx! { aside { "Featured release" } },
        }
    });
    let (trigger, panel) = html.split_once("</button>").unwrap();
    let trigger_id = attribute_value(trigger, " id=\"");
    let panel_id = attribute_value(trigger, " aria-controls=\"");
    for expected in ["aria-expanded=\"false\"", "Products"] {
        assert!(trigger.contains(expected), "{html}");
    }
    for expected in [
        format!("id=\"{panel_id}\""),
        format!("aria-labelledby=\"{trigger_id}\""),
        "role=\"group\"".to_owned(),
        "popover=\"manual\"".to_owned(),
        "data-show-delay=\"150\"".to_owned(),
        "data-hide-delay=\"250\"".to_owned(),
    ] {
        assert!(panel.contains(&expected), "{expected}: {html}");
    }
    let items = panel.split_once("href=\"#catalog\"").unwrap().1;
    assert!(items.contains("<aside>Featured release</aside>"), "{html}");
}

#[test]
fn drawer_is_initially_collapsed_and_items_adapt_to_context() {
    let html = render_element(rsx! {
        TopNavRenderProvider { mode: TopNavRenderMode::Drawer,
            TopNavMegaMenu { label: "Products",
                items: rsx! {
                    TopNavMegaMenuItem { title: "Catalog", href: "#catalog" }
                    p { "Custom content" }
                },
                featured: rsx! { aside { "Featured release" } },
            }
        }
    });
    let (trigger, contents) = html.split_once("</button>").unwrap();
    assert!(trigger.contains("aria-expanded=\"false\""), "{html}");
    assert!(contents.contains("aria-hidden=\"true\""), "{html}");
    assert!(contents.contains(" inert"), "{html}");
    assert!(!contents.contains("popover="), "{html}");
    assert!(
        contents.contains("astryx-top-nav-mega-menu-item--drawer"),
        "{html}"
    );
    let after_custom = contents.split_once("Custom content").unwrap().1;
    assert!(
        after_custom.contains("<aside>Featured release</aside>"),
        "{html}"
    );
}

#[test]
fn mobile_bar_omits_the_mega_menu() {
    let html = render_element(rsx! {
        TopNavRenderProvider { mode: TopNavRenderMode::MobileBar,
            TopNavMegaMenu { label: "Products", items: rsx! { "Catalog" } }
        }
    });
    assert!(
        !html.contains("Products") && !html.contains("Catalog"),
        "{html}"
    );
}
