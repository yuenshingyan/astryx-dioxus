use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    ShowToastFn, Toast, ToastCollisionBehavior, ToastContentRenderProps, ToastDismissReason,
    ToastOptions, ToastType, ToastViewport, use_toast,
};

thread_local! {
    static SHOW: RefCell<Option<ShowToastFn>> = const { RefCell::new(None) };
}

#[component]
fn Capture() -> Element {
    SHOW.set(use_toast());
    rsx! { main { "Operation owner" } }
}

fn host() -> Element {
    rsx! { ToastViewport { max_visible: 2, Capture {} } }
}

fn setup() -> (VirtualDom, ShowToastFn) {
    let mut dom = VirtualDom::new(host);
    dom.rebuild_in_place();
    let show = SHOW.take().expect("viewport provides use_toast");
    (dom, show)
}

fn persistent(body: &str) -> ToastOptions {
    let body = body.to_owned();
    ToastOptions {
        is_auto_hide: Some(false),
        ..ToastOptions::new(rsx! { "{body}" })
    }
}

fn render(dom: &mut VirtualDom) -> String {
    dom.render_immediate_to_vec();
    dioxus_ssr::render(dom)
}

#[test]
fn types_defaults_time_info_and_keep_error_persistent() {
    let (mut dom, show) = setup();
    let info = show(ToastOptions::new(rsx! { "Changes saved successfully." }));
    let error = show(ToastOptions {
        r#type: ToastType::Error,
        ..ToastOptions::new(rsx! { "Failed to save changes." })
    });
    let html = render(&mut dom);
    let rows: Vec<_> = html
        .split("class=\"astryx-toast-viewport__row\"")
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 2, "{html}");
    assert!(rows[0].contains("Changes saved successfully."));
    assert!(rows[0].contains("data-type=\"info\""));
    assert!(rows[0].contains("data-duration=\"5000\""));
    assert!(rows[1].contains("Failed to save changes."));
    assert!(rows[1].contains("data-type=\"error\""));
    assert!(!rows[1].contains("data-duration="));
    info();
    assert!(render(&mut dom).contains("Failed to save changes."));
    error();
    assert!(!render(&mut dom).contains("data-toast-id="));
}

#[test]
fn settings_save_id_replaces_success_with_failure_and_stale_undo_is_harmless() {
    let (mut dom, show) = setup();
    let success = || ToastOptions {
        unique_id: Some("settings-save".into()),
        end_content: Some(rsx! { button { r#type: "button", "Undo" } }),
        ..persistent("Settings saved")
    };
    let stale_undo = show(success());
    let current_undo = show(success());
    let html = render(&mut dom);
    assert_eq!(html.matches("data-toast-id=").count(), 1, "{html}");
    assert!(html.contains("<button type=\"button\">Undo</button>"));
    assert!(!html.contains("data-duration="));
    let failure = show(ToastOptions {
        unique_id: Some("settings-save".into()),
        r#type: ToastType::Error,
        ..ToastOptions::new(rsx! { "Could not save settings" })
    });
    stale_undo();
    current_undo();
    let html = render(&mut dom);
    assert_eq!(html.matches("data-toast-id=").count(), 1, "{html}");
    assert!(html.contains("Could not save settings"));
    assert!(html.contains("data-type=\"error\""));
    assert!(!html.contains("Settings saved"));
    assert!(!html.contains(">Undo<"));
    assert!(!html.contains("data-duration="));
    failure();
    assert!(!render(&mut dom).contains("data-toast-id="));
}

#[test]
fn action_button_and_link_are_persistent_native_controls() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toast { body: rsx! { "Item deleted" }, is_auto_hide: false,
                end_content: rsx! { button { r#type: "button", "Undo" } },
                on_dismiss: |_| {},
            }
            Toast { body: rsx! { "Your report is ready." }, is_auto_hide: false,
                end_content: rsx! { a { href: "#report", "View report" } },
                on_dismiss: |_| {},
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains("<button type=\"button\">Undo</button>"),
        "{html}"
    );
    assert!(
        html.contains("<a href=\"#report\">View report</a>"),
        "{html}"
    );
    assert!(!html.contains("data-duration="), "{html}");
    assert!(html.contains("Item deleted"));
    assert!(html.contains("Your report is ready."));
}

#[test]
fn per_toast_custom_layout_keeps_timing_and_dismisses_only_its_own_card() {
    let (mut dom, show) = setup();
    let custom_dismiss = Rc::new(RefCell::new(None));
    let captured_dismiss = custom_dismiss.clone();
    let reasons = Rc::new(RefCell::new(Vec::new()));
    let recorded_reasons = reasons.clone();
    show(ToastOptions {
        r#type: ToastType::Error,
        is_auto_hide: Some(true),
        auto_hide_duration: Some(2300),
        end_content: Some(rsx! { a { href: "#custom-report", "Read report" } }),
        render_content: Some(Rc::new(move |props: ToastContentRenderProps| {
            assert_eq!(props.r#type, ToastType::Error);
            assert!(props.is_auto_hide);
            assert_eq!(props.auto_hide_duration, 2300);
            captured_dismiss.replace(Some(props.dismiss.clone()));
            rsx! {
                article { "data-testid": "custom-toast-layout",
                    {props.body}
                    {props.end_content}
                    button { r#type: "button", onclick: move |_| (props.dismiss)(), "Close report" }
                }
            }
        })),
        on_hide: Some(Rc::new(move |reason| {
            recorded_reasons.borrow_mut().push(reason)
        })),
        ..ToastOptions::new(rsx! { strong { "Rich report body" } })
    });
    let ordinary = show(persistent("Ordinary library notice"));
    let html = render(&mut dom);
    let rows: Vec<_> = html
        .split("class=\"astryx-toast-viewport__row\"")
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 2, "{html}");
    let custom = rows[0];
    assert!(custom.contains("data-duration=\"2300\""), "{custom}");
    assert!(custom.contains("astryx-toast astryx-hosted-toast"));
    assert!(custom.contains("data-type=\"error\""));
    assert!(custom.contains("<strong>Rich report body</strong>"));
    assert!(custom.contains("<a href=\"#custom-report\">Read report</a>"));
    assert!(custom.contains("Close report"));
    assert_eq!(custom.matches("<button").count(), 1);
    for forbidden in [
        "astryx-hosted-toast__inner",
        "astryx-hosted-toast__actions",
        "aria-label=\"Dismiss\"",
        "role=\"alert\"",
        "role=\"status\"",
        "aria-live=",
    ] {
        assert!(!custom.contains(forbidden), "{forbidden}: {custom}");
    }
    assert!(rows[1].contains("Ordinary library notice"));
    assert!(rows[1].contains("astryx-hosted-toast__inner"));
    assert!(rows[1].contains("aria-label=\"Dismiss\""));
    let dismiss = custom_dismiss
        .borrow()
        .clone()
        .expect("renderer receives dismiss");
    dismiss();
    dismiss();
    let html = render(&mut dom);
    assert!(!html.contains("Rich report body"));
    assert!(html.contains("Ordinary library notice"));
    assert_eq!(*reasons.borrow(), [ToastDismissReason::Manual]);
    ordinary();
}

#[test]
fn custom_inline_layout_without_controls_gets_no_injected_close() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toast {
                body: rsx! { em { "Caller controls this layout" } },
                on_dismiss: |_| {},
                render_content: |props: ToastContentRenderProps| {
                    assert_eq!(props.r#type, ToastType::Info);
                    assert!(props.is_auto_hide);
                    assert_eq!(props.auto_hide_duration, 5000);
                    assert!(props.end_content.is_none());
                    rsx! { article { {props.body} } }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("astryx-toast astryx-toast-surface"));
    assert!(html.contains("data-duration=\"5000\""));
    assert!(html.contains("<article><em>Caller controls this layout</em></article>"));
    assert!(!html.contains("<button"));
    assert!(!html.contains("astryx-toast-surface__inner"));
    assert!(!html.contains("astryx-toast-surface__actions"));
}

#[test]
fn collision_defaults_to_overwrite_but_equal_bodies_without_ids_are_independent() {
    let (mut dom, show) = setup();
    assert_eq!(
        ToastCollisionBehavior::default(),
        ToastCollisionBehavior::Overwrite
    );
    let first = show(persistent("Same message"));
    let second = show(persistent("Same message"));
    let html = render(&mut dom);
    assert_eq!(html.matches("Same message").count(), 2, "{html}");
    first();
    assert_eq!(render(&mut dom).matches("Same message").count(), 1);
    second();
    let keyed = |body| ToastOptions {
        unique_id: Some("one-key".into()),
        ..persistent(body)
    };
    let stale = show(keyed("First keyed message"));
    let latest = show(keyed("Replacement keyed message"));
    stale();
    let html = render(&mut dom);
    assert_eq!(html.matches("data-toast-id=").count(), 1, "{html}");
    assert!(!html.contains("First keyed message"));
    assert!(html.contains("Replacement keyed message"));
    latest();
    assert!(!render(&mut dom).contains("data-toast-id="));
}

#[test]
fn repeated_ignore_keeps_original_and_overwrite_replaces_only_its_slot() {
    let (mut dom, show) = setup();
    let original = show(ToastOptions {
        unique_id: Some("offline".into()),
        ..persistent("First offline notice")
    });
    let stale = show(ToastOptions {
        unique_id: Some("progress".into()),
        ..persistent("Progress 0%")
    });
    for step in 1..=8 {
        let ignored = show(ToastOptions {
            unique_id: Some("offline".into()),
            collision_behavior: ToastCollisionBehavior::Ignore,
            ..persistent("Ignored offline replacement")
        });
        ignored();
        let latest = show(ToastOptions {
            unique_id: Some("progress".into()),
            collision_behavior: ToastCollisionBehavior::Overwrite,
            ..persistent(&format!("Progress {step}%"))
        });
        stale();
        let html = render(&mut dom);
        let current = format!("Progress {step}%");
        assert_eq!(html.matches("data-toast-id=").count(), 2, "{html}");
        assert!(!html.contains("Ignored offline replacement"));
        assert!(!html.contains("Progress 0%"));
        assert!(html.find("First offline notice").unwrap() < html.find(&current).unwrap());
        if step == 8 {
            latest();
        }
    }
    assert!(!render(&mut dom).contains("Progress"));
    original();
    assert!(!render(&mut dom).contains("role=\"region\""));
}

#[test]
fn long_operation_cleanup_is_idempotent_and_does_not_dismiss_the_next_operation() {
    let (mut dom, show) = setup();
    let reasons = Rc::new(RefCell::new(Vec::new()));
    for operation in 0..4 {
        let recorded = reasons.clone();
        let dismiss = show(ToastOptions {
            unique_id: Some("operation".into()),
            on_hide: Some(Rc::new(move |reason| recorded.borrow_mut().push(reason))),
            ..persistent("Uploading file…")
        });
        let html = render(&mut dom);
        assert!(html.contains("Uploading file…"));
        assert!(!html.contains("data-duration="));
        dismiss();
        dismiss();
        assert!(!render(&mut dom).contains("Uploading file…"));
        let next = show(persistent("Next operation"));
        dismiss();
        assert!(render(&mut dom).contains("Next operation"));
        next();
        assert_eq!(reasons.borrow().len(), operation + 1);
    }
    assert!(
        reasons
            .borrow()
            .iter()
            .all(|reason| *reason == ToastDismissReason::Manual)
    );
}

#[test]
fn repeated_queue_cycles_resurface_hidden_entries_and_leave_no_rows() {
    let (mut dom, show) = setup();
    for cycle in 0..4 {
        let oldest = show(persistent("Changes saved."));
        let middle = show(persistent("Failed to upload file."));
        let newest = show(persistent("Message sent to Sarah Chen."));
        let html = render(&mut dom);
        assert_eq!(
            html.matches("data-toast-id=").count(),
            2,
            "cycle {cycle}: {html}"
        );
        assert!(!html.contains("Changes saved."));
        assert!(
            html.find("Failed to upload file.").unwrap()
                < html.find("Message sent to Sarah Chen.").unwrap()
        );
        newest();
        let html = render(&mut dom);
        assert!(
            html.find("Changes saved.").unwrap() < html.find("Failed to upload file.").unwrap()
        );
        assert!(!html.contains("Message sent to Sarah Chen."));
        middle();
        oldest();
        let html = render(&mut dom);
        assert!(!html.contains("data-toast-id="), "cycle {cycle}: {html}");
        assert!(!html.contains("role=\"region\""));
    }
}
