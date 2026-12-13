use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/dialog.rs"]
mod showcase;

use showcase::DialogExamples;

fn render_examples() -> String {
    let mut dom = VirtualDom::new(|| rsx! { DialogExamples {} });
    dom.rebuild_in_place();
    render(&dom)
}

fn modal<'a>(html: &'a str, title_id: &str) -> &'a str {
    html.split("<dialog ")
        .skip(1)
        .map(|surface| surface.split_once("</dialog>").unwrap().0)
        .find(|surface| surface.contains(&format!("aria-labelledby=\"{title_id}\"")))
        .unwrap()
}

#[test]
fn basic_recipe_composes_a_named_header_body_and_non_submit_close() {
    let html = render_examples();
    let dialog = modal(&html, "dialog-preview-title");
    for fragment in [
        "data-purpose=\"info\"",
        "data-open=\"false\"",
        "<h2 ",
        "id=\"dialog-preview-title\"",
        "tabindex=\"-1\"",
        "Modal Title",
        "Review the workspace details.",
        "aria-label=\"Close\"",
        "type=\"button\"",
    ] {
        assert!(dialog.contains(fragment), "missing {fragment}: {dialog}");
    }
    assert_eq!(dialog.matches("<button ").count(), 1, "{dialog}");
    assert!(
        dialog.find("class=\"astryx-dialog-header\"").unwrap()
            < dialog.find("astryx-layout-content ").unwrap()
    );
    assert!(!dialog.contains("astryx-layout-footer"), "{dialog}");
}

#[test]
fn required_recipe_offers_only_explicit_cancel_and_transfer_actions() {
    let html = render_examples();
    let dialog = modal(&html, "transfer-project-title");
    for fragment in [
        "data-purpose=\"required\"",
        "role=\"alertdialog\"",
        "data-open=\"false\"",
        "Transfer project ownership",
        "This action requires confirmation from the new owner",
        "You are about to transfer Marketing Dashboard to Sarah Chen. Once accepted, you will lose admin access.",
        ">Cancel<",
        ">Transfer<",
    ] {
        assert!(dialog.contains(fragment), "missing {fragment}: {dialog}");
    }
    assert!(!dialog.contains("aria-label=\"Close\""), "{dialog}");
    // The existing controlled recipe uses Secondary explicitly for Cancel and by default
    // for Transfer; primary emphasis belongs to the pinned appearance comparison.
    assert_eq!(
        dialog.matches("data-variant=\"secondary\"").count(),
        2,
        "{dialog}"
    );
    assert_eq!(dialog.matches("<button ").count(), 2, "{dialog}");
    assert_eq!(dialog.matches("type=\"button\"").count(), 2, "{dialog}");
    assert!(
        dialog.find("class=\"astryx-dialog-header\"").unwrap()
            < dialog.find("astryx-layout-content ").unwrap()
    );
    assert!(
        dialog.find("astryx-layout-content ").unwrap()
            < dialog.find("astryx-layout-footer ").unwrap()
    );
    assert!(dialog.find(">Cancel<").unwrap() < dialog.find(">Transfer<").unwrap());
}

#[test]
fn confirmation_recipe_names_the_irreversible_action_and_explicit_choices() {
    let html = render_examples();
    let dialog = modal(&html, "delete-project-title");
    assert!(dialog.contains("data-purpose=\"form\""), "{dialog}");
    assert!(dialog.contains("data-open=\"false\""), "{dialog}");
    assert!(dialog.contains("Delete project?"), "{dialog}");
    assert!(dialog.contains("This action cannot be undone."), "{dialog}");
    assert!(
        dialog.contains("permanently delete Marketing Dashboard"),
        "{dialog}"
    );
    assert!(dialog.find(">Cancel<").unwrap() < dialog.find(">Delete<").unwrap());
    assert!(dialog.contains("astryx-button--destructive"), "{dialog}");
    assert!(!html.contains("id=\"dialog-deletion-status\""), "{html}");
}

#[test]
fn form_recipe_combines_inline_editing_with_a_protected_modal_draft() {
    let html = render_examples();
    let dialog = modal(&html, "edit-profile-title");
    for fragment in [
        "data-purpose=\"form\"",
        "--_dialog-width:480px",
        "Update your display name and bio",
        "Display name",
        "<input ",
        "data-autofocus=\"true\"",
        "Bio",
        "<textarea ",
        ">Cancel<",
        ">Save<",
    ] {
        assert!(dialog.contains(fragment), "missing {fragment}: {dialog}");
    }
    let inline = html
        .split("<dialog ")
        .find(|part| part.contains("Edit profile (inline preview)"))
        .unwrap();
    assert!(inline.contains("<div class=\"astryx-dialog "), "{inline}");
    assert!(inline.contains("value=\"Ruby Cheung\""), "{inline}");
    assert!(inline.contains("id=\"dialog-form-trigger\""), "{inline}");
}

#[test]
fn fullscreen_recipe_renders_the_document_viewer_and_explicit_close() {
    let html = render_examples();
    let dialog = modal(&html, "documentation-title");
    assert!(dialog.contains("data-variant=\"fullscreen\""), "{dialog}");
    assert!(
        dialog.contains("Everything you need to get started"),
        "{dialog}"
    );
    for title in [
        "Getting started",
        "Team members",
        "Billing",
        "API access",
        "Data export",
    ] {
        assert!(dialog.contains(title), "missing article {title}: {dialog}");
    }
    assert_eq!(dialog.matches("<strong>").count(), 5, "{dialog}");
    assert!(dialog.contains(">Close<"), "{dialog}");
}

#[test]
fn scrollable_recipe_bounds_the_long_body_without_putting_actions_inside_it() {
    let html = render_examples();
    let dialog = modal(&html, "dialog-terms-title");
    for fragment in [
        "--_dialog-max-height:50dvh",
        "astryx-layout-content--scrollable",
        "aria-label=\"Terms and Conditions\"",
        "max-block-size: min(32dvh, 18rem)",
        ">Decline<",
        ">Accept<",
    ] {
        assert!(dialog.contains(fragment), "missing {fragment}: {dialog}");
    }
    assert_eq!(dialog.matches("<li>").count(), 15, "{dialog}");
    assert!(
        dialog.contains("without prior notice or refund."),
        "{dialog}"
    );
    assert!(dialog.find("</ol>").unwrap() < dialog.find("astryx-layout-footer ").unwrap());
}
