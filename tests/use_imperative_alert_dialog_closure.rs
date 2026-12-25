use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{AlertDialogOptions, ButtonVariant, use_imperative_alert_dialog};

#[path = "../examples/showcase/use_imperative_alert_dialog.rs"]
mod delete_example;
#[path = "../examples/showcase/demo_async.rs"]
mod demo_async;

use delete_example::UseImperativeAlertDialogExample;

#[test]
fn unnamed_delete_example_renders_trigger_beside_initially_empty_alert() {
    let mut dom = VirtualDom::new(UseImperativeAlertDialogExample);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"use-imperative-alert-dialog-example\""));
    assert!(html.contains("id=\"imperative-alert-delete\""));
    assert!(html.contains(">Delete<"));
    assert!(html.contains("id=\"imperative-alert-status\""));
    assert!(html.contains("Ready"));
    assert!(!html.contains("<dialog"));
    assert!(!html.contains("Deleting"));
}

#[test]
fn hook_starts_closed_and_options_preserve_caller_content_and_action() {
    let mut dom = VirtualDom::new(|| {
        let alert = use_imperative_alert_dialog();
        assert!(!alert.is_open);
        let calls = Rc::new(Cell::new(0));
        let action_calls = calls.clone();
        let action = use_callback(move |()| action_calls.set(action_calls.get() + 1));
        let options = AlertDialogOptions::new(
            "Delete item?",
            "This action cannot be undone.",
            "Delete",
            action,
        );
        assert_eq!(options.title, "Delete item?");
        assert_eq!(options.description, "This action cannot be undone.");
        assert_eq!(options.action_label, "Delete");
        assert_eq!(options.action_variant, ButtonVariant::Destructive);
        assert!(!options.is_inline);
        assert!(!options.is_action_loading);
        options.on_action.call(());
        assert_eq!(calls.get(), 1);
        alert.element
    });
    dom.rebuild_in_place();
    assert!(!render(&dom).contains("<dialog"));
}
