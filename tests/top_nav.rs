use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Button, TopNav, TopNavHeading, TopNavItem};

#[test]
fn explicit_start_wins_and_empty_slots_are_omitted() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNav { start_content: rsx! { "Primary" }, "Ignored alias" }
            TopNav { "Fallback start" }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("aria-label=\"Top navigation\""), "{html}");
    assert!(
        html.contains("Primary") && html.contains("Fallback start"),
        "{html}"
    );
    assert!(
        !html.contains("Ignored alias") && !html.contains("astryx-top-nav__end"),
        "{html}"
    );
}

#[test]
fn custom_landmark_keeps_links_and_actions_in_slot_order() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TopNav { label: "Workspace navigation",
                heading: rsx! { TopNavHeading { heading: "Workspace", heading_href: "#workspace" } },
                start_content: rsx! { a { href: "#projects", "Projects" } },
                center_content: rsx! { TopNavItem { label: "Overview", href: "#overview", is_selected: true } },
                end_content: rsx! { Button { label: "Search" } },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (landmark, slots) = html.split_once('>').unwrap();
    assert!(landmark.starts_with("<nav "), "{html}");
    assert!(
        landmark.contains("aria-label=\"Workspace navigation\""),
        "{html}"
    );
    let heading = slots.find("href=\"#workspace\"").unwrap();
    let start = slots.find("href=\"#projects\"").unwrap();
    let center = slots.find("href=\"#overview\"").unwrap();
    let end = slots.find("<button").unwrap();
    assert!(heading < start && start < center && center < end, "{html}");
    assert!(
        slots[start..end].contains("aria-current=\"page\""),
        "{html}"
    );
    assert!(slots[end..].contains("Search"), "{html}");
}
