use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{DialogPurpose, Drawer, DrawerExperimental, SizeValue, SpacingStep};

#[path = "../examples/showcase/drawer.rs"]
mod drawer_examples;

use drawer_examples::DrawerExamples;

#[test]
fn basic_and_scrim_showcases_compose_named_drawers_with_layout_and_close() {
    let html = render_element(rsx! { DrawerExamples {} });
    for name in ["Details", "Edit details", "Inspector"] {
        let (_, drawer) = html
            .split_once(&format!("aria-label=\"{name}\""))
            .unwrap_or_else(|| panic!("missing {name}: {html}"));
        let (drawer, _) = drawer.split_once("</dialog>").expect("drawer end");
        assert!(drawer.contains("astryx-layout"), "{drawer}");
        assert!(drawer.contains("astryx-drawer-header"), "{drawer}");
        assert!(drawer.contains(&format!(">{name}</h2>")), "{drawer}");
        assert!(drawer.contains("astryx-layout-content"), "{drawer}");
        assert_eq!(
            drawer.matches("aria-label=\"Close\"").count(),
            1,
            "{drawer}"
        );
    }
    assert!(html.contains("id=\"drawer-preview-trigger\""), "{html}");
    assert!(html.contains("Modal or non-modal (hasScrim)"), "{html}");
    assert!(html.contains("Use page action"), "{html}");
}

#[test]
fn start_showcase_composes_logical_navigation_with_caller_exit() {
    let html = render_element(rsx! { DrawerExamples {} });
    let (_, panel) = html
        .split_once("aria-label=\"Navigation\"")
        .expect("named start panel");
    let (panel, _) = panel.split_once("</dialog>").expect("panel end");
    // Root attributes precede aria-label, so inspect the root independently.
    let root = html
        .split("<dialog ")
        .find(|panel| {
            panel
                .split('>')
                .next()
                .is_some_and(|root| root.contains("aria-label=\"Navigation\""))
        })
        .expect("navigation root")
        .split('>')
        .next()
        .expect("root attributes");
    assert!(root.contains("data-side=\"start\""), "{root}");
    assert!(root.contains("--_drawer-width:400px;"), "{root}");
    for marker in [
        "astryx-layout",
        "astryx-drawer-header",
        "astryx-layout-content",
        "<nav aria-label=\"Drawer examples\"",
        "href=\"#drawer-examples\"",
        "href=\"#drawer-width-example\"",
    ] {
        assert!(panel.contains(marker), "missing {marker}: {panel}");
    }
    assert_eq!(panel.matches("aria-label=\"Close\"").count(), 1, "{panel}");
}

#[test]
fn width_showcase_exposes_pixel_rem_and_percentage_budgets() {
    let html = render_element(rsx! { DrawerExamples {} });
    let (_, example) = html
        .split_once("id=\"drawer-width-example\"")
        .expect("width example");
    let (example, _) = example.split_once("</section>").expect("width section end");
    for label in ["320px", "32rem", "50%"] {
        assert!(example.contains(&format!(">{label}</span>")), "{example}");
    }
    assert!(example.contains("aria-label=\"Width budget\""), "{example}");
    assert!(example.contains("--_drawer-width:320px;"), "{example}");
    assert!(
        example.contains("The budget also caps the drawer on mobile."),
        "{example}"
    );
}

#[test]
fn form_showcase_has_form_purpose_fields_and_ordered_footer_actions() {
    let html = render_element(rsx! { DrawerExamples {} });
    let (_, form) = html
        .split_once("id=\"drawer-form-example\"")
        .expect("form example");
    let (form, _) = form.split_once("</section>").expect("form section end");
    assert!(form.contains("data-purpose=\"form\""), "{form}");
    assert!(form.contains("aria-label=\"Edit host\""), "{form}");
    for marker in ["Name", "Owner", "web-prod-04", "Platform team"] {
        assert!(form.contains(marker), "missing {marker}: {form}");
    }
    let (_, footer) = form.split_once("astryx-layout-footer").expect("footer");
    let cancel = footer.find(">Cancel</span>").expect("Cancel action");
    let save = footer.find(">Save</span>").expect("Save action");
    assert!(cancel < save, "Cancel precedes Save: {footer}");
    assert!(footer.contains("astryx-button--secondary"), "{footer}");
    assert!(footer.contains("astryx-button--primary"), "{footer}");
}

#[test]
fn omitted_options_lower_to_end_modal_info_without_a_builtin_exit() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Drawer { is_open: true, on_open_change: |_| {}, label: "Host details",
                "Caller content"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let root = html.split_once('>').expect("native host").0;
    assert!(root.starts_with("<dialog "), "{html}");
    for attribute in [
        "data-side=\"end\"",
        "data-has-scrim=\"true\"",
        "data-purpose=\"info\"",
        "data-open=\"true\"",
        "aria-label=\"Host details\"",
    ] {
        assert!(root.contains(attribute), "missing {attribute}: {html}");
    }
    assert!(
        !root.contains(" open"),
        "SSR must not claim native presence: {html}"
    );
    assert!(!root.contains("aria-modal"), "{html}");
    assert!(!root.contains("role="), "{html}");
    assert!(
        !html.contains("<button"),
        "Drawer must not invent an exit: {html}"
    );
    assert!(html.contains("Caller content"), "{html}");
}

#[test]
fn every_padding_step_lowers_to_its_container_token() {
    for (padding, token) in [
        (SpacingStep::Zero, "0"),
        (SpacingStep::Half, "0-5"),
        (SpacingStep::One, "1"),
        (SpacingStep::OneAndHalf, "1-5"),
        (SpacingStep::Two, "2"),
        (SpacingStep::Three, "3"),
        (SpacingStep::Four, "4"),
        (SpacingStep::Five, "5"),
        (SpacingStep::Six, "6"),
        (SpacingStep::Eight, "8"),
        (SpacingStep::Ten, "10"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |padding: SpacingStep| {
                rsx! {
                    Drawer { is_open: false, on_open_change: |_| {}, label: "Insets", padding,
                        "Retained selection"
                    }
                }
            },
            padding,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains(&format!("--_drawer-padding:var(--spacing-{token});")),
            "{html}"
        );
        assert!(html.contains("Retained selection"), "{html}");
    }
}

#[test]
fn width_budgets_and_experimental_default_lower_without_overriding_theme_padding() {
    for (width, expected) in [
        (None, "400px"),
        (Some(SizeValue::from(320)), "320px"),
        (Some(SizeValue::from("32rem")), "32rem"),
        (Some(SizeValue::from("50%")), "50%"),
    ] {
        for experimental in [None, Some(DrawerExperimental::default())] {
            let mut dom = VirtualDom::new_with_props(
                |(width, experimental): (Option<SizeValue>, Option<DrawerExperimental>)| {
                    rsx! {
                        Drawer { is_open: false, on_open_change: |_| {}, label: "Budget",
                            width, experimental, "Content"
                        }
                    }
                },
                (width.clone(), experimental),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let root = html.split_once('>').expect("native host").0;
            assert!(
                root.contains(&format!("--_drawer-width:{expected};")),
                "{html}"
            );
            assert!(!root.contains("--_drawer-padding:"), "{html}");
            assert!(!root.contains("data-full-width"), "{html}");
        }
    }
}

#[test]
fn purpose_and_scrim_matrix_only_marks_required_modal_as_alertdialog() {
    for has_scrim in [true, false] {
        for (purpose, name) in [
            (DialogPurpose::Info, "info"),
            (DialogPurpose::Form, "form"),
            (DialogPurpose::Required, "required"),
        ] {
            let mut dom = VirtualDom::new_with_props(
                |(has_scrim, purpose): (bool, DialogPurpose)| {
                    rsx! {
                        Drawer { is_open: false, on_open_change: |_| {},
                            label: "Caller named panel", has_scrim, purpose,
                            button { "Caller exit" }
                        }
                    }
                },
                (has_scrim, purpose),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let root = html.split_once('>').expect("native host").0;
            assert!(root.contains(&format!("data-purpose=\"{name}\"")), "{html}");
            assert!(
                root.contains(&format!("data-has-scrim=\"{has_scrim}\"")),
                "{html}"
            );
            assert!(root.contains("data-open=\"false\""), "{html}");
            assert_eq!(
                root.contains("role=\"alertdialog\""),
                has_scrim && purpose == DialogPurpose::Required,
                "{html}"
            );
            assert!(!root.contains(" open"), "{html}");
            assert!(!root.contains("aria-modal"), "{html}");
            assert_eq!(html.matches("<button").count(), 1, "{html}");
            assert!(html.contains("Caller exit</button>"), "{html}");
        }
    }
}
