use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Banner, BannerContainer, BannerStatus, Button};

#[path = "../examples/showcase/banner.rs"]
mod banner_showcase;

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
            && message.contains("Check your details."),
        "{html}"
    );
    assert!(
        controls.contains("Retry") && controls.contains("aria-label=\"Close payment notice\""),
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
fn showcase_renders_six_distinct_pinned_templates() {
    let mut dom = VirtualDom::new(BannerExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let templates: [(&str, &[&str]); 6] = [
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
}
