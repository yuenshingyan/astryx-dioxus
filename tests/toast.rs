use dioxus::prelude::*;

use astryx_dioxus::{Toast, ToastContentRenderProps, ToastType};

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn inline_toast_resolves_type_and_timing_defaults_and_overrides() {
    let html = render(|| {
        rsx! {
            Toast { body: rsx! { "Saved" }, on_dismiss: |_| {} }
            Toast { body: rsx! { "Failed" }, r#type: ToastType::Error, on_dismiss: |_| {} }
            Toast { body: rsx! { "Read later" }, is_auto_hide: false, on_dismiss: |_| {} }
            Toast { body: rsx! { "Sample error" }, r#type: ToastType::Error,
                is_auto_hide: true, auto_hide_duration: 1200, on_dismiss: |_| {} }
        }
    });
    assert_eq!(html.matches("data-type=\"info\"").count(), 2, "{html}");
    assert_eq!(html.matches("data-type=\"error\"").count(), 2, "{html}");
    // The dismiss Buttons have their own loading status; check the toast bodies.
    for (message, role) in [
        ("Saved", "status"),
        ("Failed", "alert"),
        ("Read later", "status"),
        ("Sample error", "alert"),
    ] {
        let body =
            format!("<div class=\"astryx-toast-surface__body\" role=\"{role}\">{message}</div>");
        assert!(html.contains(&body), "missing {body}: {html}");
    }
    assert_eq!(html.matches("data-duration=").count(), 2, "{html}");
    assert!(html.contains("data-duration=\"5000\""), "{html}");
    assert!(html.contains("data-duration=\"1200\""), "{html}");
}

#[test]
fn inline_toast_accepts_rich_content_but_owns_its_root_semantics() {
    let html = render(|| {
        rsx! {
            Toast {
                body: rsx! { strong { "Your report is ready" } },
                end_content: rsx! { a { href: "#report", "View report" } },
                is_auto_hide: false,
                dismiss_label: "Close notification",
                on_dismiss: |_| {},
                role: "presentation",
                class: "caller-class",
                "aria-live": "off",
                attributes: vec![
                    Attribute::new("data-testid", "report-toast", None, false),
                    Attribute::new("data-type", "error", None, false),
                    Attribute::new("data-duration", "1", None, false),
                    Attribute::new("data-theme", "dark", None, false),
                    Attribute::new("data-astryx-theme", "neutral", None, false),
                ],
            }
        }
    });
    for expected in [
        "astryx-toast astryx-toast-surface",
        "data-testid=\"report-toast\"",
        "data-type=\"info\"",
        "class=\"astryx-toast-surface__body\" role=\"status\"><strong>Your report is ready</strong>",
        "href=\"#report\"",
        "aria-label=\"Close notification\"",
    ] {
        assert!(html.contains(expected), "{expected}: {html}");
    }
    for forbidden in [
        "caller-class",
        "role=\"presentation\"",
        "aria-live=\"off\"",
        "data-type=\"error\"",
        "data-duration=",
        "data-theme=",
        "data-astryx-theme=",
    ] {
        assert!(!html.contains(forbidden), "{forbidden}: {html}");
    }
}

#[test]
fn custom_inline_content_keeps_the_card_and_timer_but_owns_the_dismiss_control() {
    let html = render(|| {
        rsx! {
            Toast {
                body: rsx! { em { "Custom notice" } },
                end_content: rsx! { span { "Trailing content" } },
                r#type: ToastType::Error,
                is_auto_hide: true,
                auto_hide_duration: 1800,
                on_dismiss: |_| {},
                render_content: |props: ToastContentRenderProps| {
                    assert_eq!(props.r#type, ToastType::Error);
                    assert!(props.is_auto_hide);
                    assert_eq!(props.auto_hide_duration, 1800);
                    let dismiss = props.dismiss;
                    rsx! {
                        article {
                            {props.body}
                            {props.end_content}
                            button { onclick: move |_| dismiss(), "Close custom notice" }
                        }
                    }
                },
            }
        }
    });
    assert!(html.contains("astryx-toast astryx-toast-surface"), "{html}");
    assert!(html.contains("role=\"alert\""), "{html}");
    assert!(html.contains("data-duration=\"1800\""), "{html}");
    assert!(
        html.contains("<article><em>Custom notice</em><span>Trailing content</span>"),
        "{html}"
    );
    assert_eq!(html.matches("<button").count(), 1, "{html}");
    assert!(html.contains("Close custom notice"), "{html}");
    assert!(!html.contains("aria-label=\"Dismiss\""), "{html}");
}
