use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Banner, BannerContainer, BannerStatus, Button, Elevation};

#[path = "../examples/showcase/banner.rs"]
mod banner_showcase;
#[path = "../examples/showcase/demo_async.rs"]
mod demo_async;

use banner_showcase::BannerExamples;

#[test]
fn custom_identifiers_have_no_implied_icon_or_live_role() {
    assert!(BannerStatus::new("error;").is_err());
    assert!(BannerContainer::new("").is_err());
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Banner { title: "Custom notice", status: BannerStatus::new("custom-status").expect("valid identifier") }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("custom-status") && html.contains("Custom notice"),
        "{html}"
    );
    assert!(
        !html.contains("<svg") && !html.contains("role=\"alert\""),
        "{html}"
    );
}

#[test]
fn urgent_message_owns_the_alert_and_its_aria_attributes() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Banner {
                id: "payment", role: "alert", aria_label: "Payment problem",
                status: BannerStatus::ERROR, title: "Payment failed",
                description: rsx! { "Check your details." },
                end_content: rsx! { Button { label: "Retry" } },
                is_dismissable: true, dismiss_label: "Close payment notice",
                collapsible: false,
                p { "Supporting payment details." }
            }
            Banner {
                id: "maintenance", role: "region", aria_label: "Maintenance notice",
                status: BannerStatus::WARNING, title: "Maintenance",
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (before_ordinary_id, _) = html
        .split_once("id=\"maintenance\"")
        .expect("ordinary banner");
    let ordinary_start = before_ordinary_id.rfind('<').expect("ordinary root tag");
    let (urgent, ordinary) = html.split_at(ordinary_start);
    let (message, controls) = urgent.split_once("astryx-banner-actions").expect("actions");
    let (frame, message) = message
        .split_once("astryx-banner-message")
        .expect("message");
    assert!(
        frame.contains("id=\"payment\"") && !frame.contains("role=\"alert\""),
        "{html}"
    );
    assert_eq!(html.matches("role=\"alert\"").count(), 1, "{html}");
    assert!(
        message.contains("aria-label=\"Payment problem\"")
            && message.contains("Check your details.")
            && !message.contains("Supporting payment details.")
            && !message.contains("<button"),
        "{html}"
    );
    assert!(
        controls.contains("Retry")
            && controls.contains("aria-label=\"Close payment notice\"")
            && controls.contains("Supporting payment details."),
        "{html}"
    );
    assert!(
        ordinary.contains("role=\"region\"")
            && ordinary.contains("aria-label=\"Maintenance notice\"")
            && !ordinary.contains("<button"),
        "{html}"
    );
}

#[test]
fn surfaces_reflect_container_and_elevation_without_adding_live_roles_or_dismiss_controls() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Banner { title: "Default card", status: BannerStatus::INFO }
            Banner { title: "Low card", status: BannerStatus::WARNING, elevation: Elevation::Low }
            Banner { title: "Med section", status: BannerStatus::ERROR, container: BannerContainer::SECTION, elevation: Elevation::Med }
            Banner { title: "High section", status: BannerStatus::SUCCESS, container: BannerContainer::SECTION, elevation: Elevation::High }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (elevation, container, status) in [
        ("none", "card", "info"),
        ("low", "card", "warning"),
        ("med", "section", "error"),
        ("high", "section", "success"),
    ] {
        let (before_frame_marker, _) = html
            .split_once(&format!("data-elevation=\"{elevation}\""))
            .expect(elevation);
        let start = before_frame_marker.rfind('<').expect("frame tag start");
        let (frame_attrs, header) = html[start..].split_once('>').expect("frame tag end");
        let header = header.split_once("</svg>").expect("status icon").0;
        let container_attr = format!("data-container=\"{container}\"");
        assert!(frame_attrs.contains(&container_attr), "{frame_attrs}");
        assert!(header.contains(&container_attr), "{header}");
        assert!(
            header.contains(&format!("data-status=\"{status}\"")),
            "{header}"
        );
    }
    for absent in ["role=", "aria-live=", "<button"] {
        assert!(!html.contains(absent), "{html}");
    }
}

#[test]
fn showcase_renders_seven_distinct_pinned_templates() {
    let mut dom = VirtualDom::new(BannerExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let templates: [(&str, &[&str]); 7] = [
        (
            "banner-status-showcase",
            &[
                "max-width: 800px;",
                "Upgrade to keep access",
                "Update your billing information",
            ],
        ),
        (
            "banner-statuses",
            &[
                "Version 2.4.1",
                "Changes saved",
                "Storage almost full",
                "Build failed",
            ],
        ),
        (
            "banner-dismiss",
            &[
                "Dismiss Deployment complete",
                "Dismiss Scheduled maintenance tonight",
                "Dismiss New feature available",
            ],
        ),
        (
            "banner-floating",
            &["data-elevation=\"med\"", "You have unsaved changes"],
        ),
        (
            "banner-full-width",
            &[
                "data-container=\"section\"",
                "Dismiss Scheduled downtime",
                "Take a tour",
            ],
        ),
        ("banner-action", &["Upgrade", "Renew key", "Retry"]),
        (
            "banner-collapsible",
            &[
                "banner-starts-open",
                "banner-always-visible",
                ">Review<",
                "Dismiss Configuration changes detected",
                "aria-expanded=\"true\"",
                "Authentication method updated",
                "Rate limits modified",
            ],
        ),
    ];
    for (id, expected) in templates {
        let (before_id, _) = html.split_once(&format!("id=\"{id}\"")).expect(id);
        let start = before_id.rfind('<').expect("template root tag");
        let (template, _) = html[start..].split_once("<h3>").expect("next example");
        for text in expected {
            assert!(
                template.contains(text),
                "missing {text} in {id}: {template}"
            );
        }
        assert!(!template.contains("role=\"alert\""), "{template}");
    }
    let (_, always_visible) = html
        .split_once("id=\"banner-always-visible\"")
        .expect("always-visible sample");
    let (always_visible, _) = always_visible.split_once("<h3>").expect("next example");
    assert!(
        always_visible.contains("Rate limits modified"),
        "{always_visible}"
    );
    assert!(
        !always_visible.contains("aria-expanded=") && !always_visible.contains("aria-controls="),
        "{always_visible}"
    );
    assert!(html.contains("Announce an async outcome from its transition handler"));
    assert!(html.contains("Save settings"));
}
