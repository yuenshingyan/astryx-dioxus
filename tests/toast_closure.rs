use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    ShowToastFn, Toast, ToastCollisionBehavior, ToastDismissReason, ToastOptions, ToastViewport,
    use_toast,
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
