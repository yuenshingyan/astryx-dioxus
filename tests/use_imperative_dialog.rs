use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ButtonGroup, DialogHeader, DialogPosition, DialogPurpose, DialogVariant, ElementSize,
    ImperativeDialogOptions, SizeValue, SpacingStep, use_imperative_dialog,
    use_imperative_dialog_with_options,
};

#[path = "../examples/showcase/use_imperative_dialog.rs"]
mod source_examples;

use source_examples::{ImperativeDialogExamples, ImperativeDialogSourceExamples};

#[test]
fn source_recipes_mount_two_independent_initially_closed_hooks() {
    let mut dom = VirtualDom::new(|| rsx! { ImperativeDialogSourceExamples {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "id=\"imperative-dialog-source-examples\"",
        "data-open=\"false\"",
        "data-output-open=\"false\"",
        "id=\"imperative-dialog-open\"",
        "id=\"imperative-dialog-output\"",
        ">Open<",
        ">Show output<",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    assert_eq!(html.matches("<dialog ").count(), 2, "{html}");
    assert!(!html.contains("Workspace details"), "{html}");
    assert!(!html.contains("Formatting is up to date."), "{html}");
}

#[test]
fn source_recipes_do_not_replace_functional_and_lifetime_fixtures() {
    let mut dom = VirtualDom::new(|| rsx! { ImperativeDialogExamples {} });
    dom.rebuild_in_place();
    let html = render(&dom);
    for id in [
        "imperative-dialog-examples",
        "imperative-dialog-source-examples",
        "imperative-dialog-mount",
        "layer-reset-example",
        "dialog-naming-example",
        "dialog-naming-transitions",
    ] {
        assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "{html}");
    }
}

#[test]
fn starts_closed_with_dialog_defaults_and_an_empty_renderable_surface() {
    let mut dom = VirtualDom::new(|| {
        let dialog = use_imperative_dialog();
        assert!(!dialog.is_open);
        dialog.element
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for fragment in [
        "<dialog ",
        "data-open=\"false\"",
        "data-variant=\"standard\"",
        "data-purpose=\"info\"",
        "--_dialog-width:400px",
        "--_dialog-max-height:75dvh",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    assert!(!html.contains(" open="), "{html}");
    assert!(!html.contains("--_dialog-explicit-padding"), "{html}");
}

#[test]
fn show_replaces_content_and_merges_options_across_hide_and_reopen() {
    let mut dom = VirtualDom::new(|| {
        let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
            variant: Some(DialogVariant::Fullscreen),
            purpose: Some(DialogPurpose::Required),
            is_inline: Some(true),
            width: Some(SizeValue::from("32rem")),
            max_height: Some(SizeValue::from("calc(100dvh - 24px)")),
            padding: Some(SpacingStep::Ten),
            position: Some(DialogPosition {
                start: Some(SizeValue::from("2rem")),
                ..Default::default()
            }),
            attributes: vec![Attribute::new("dir", "rtl", None, false)],
            ..Default::default()
        });
        use_context_provider(|| (dialog.show, dialog.hide));
        let is_open = dialog.is_open;
        rsx! { output { "{is_open}" } {dialog.element} }
    });
    dom.rebuild_in_place();
    let (show, hide) = dom.in_scope(ScopeId::APP, consume_context::<Commands>);
    let initial = render(&dom);
    assert!(initial.contains("<output>false</output>"), "{initial}");
    assert!(initial.contains("data-variant=\"fullscreen\""), "{initial}");
    assert!(initial.contains("hidden"), "{initial}");

    dom.in_scope(ScopeId::APP, || {
        show.call((
            rsx! { DialogHeader { title: rsx! { "First title" } } ul { li { "First content" } } },
            Some(ImperativeDialogOptions {
                padding: Some(SpacingStep::Zero),
                ..Default::default()
            }),
        ));
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("<output>true</output>"), "{html}");
    assert!(!html.contains("<dialog"), "{html}");
    for fragment in [
        "data-variant=\"fullscreen\"",
        "--_dialog-explicit-padding:var(--spacing-0)",
        "First title",
        "<li>First content</li>",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }

    dom.in_scope(ScopeId::APP, || {
        show.call((
            rsx! { strong { "Replacement" } },
            Some(ImperativeDialogOptions {
                is_inline: Some(false),
                variant: Some(DialogVariant::Standard),
                attributes: vec![Attribute::new("dir", "ltr", None, false)],
                ..Default::default()
            }),
        ));
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("<output>true</output>"), "{html}");
    assert!(!html.contains("First content"), "{html}");
    for fragment in [
        "<dialog ",
        "data-open=\"true\"",
        "data-purpose=\"required\"",
        "data-variant=\"standard\"",
        "role=\"alertdialog\"",
        "dir=\"ltr\"",
        "--_dialog-width:32rem",
        "--_dialog-max-height:calc(100dvh - 24px)",
        "--_dialog-explicit-padding:var(--spacing-0)",
        "inset-inline-start:2rem",
        "<strong>Replacement</strong>",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }

    dom.in_scope(ScopeId::APP, || hide.call(()));
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("<output>false</output>"), "{html}");
    assert!(html.contains("data-open=\"false\""), "{html}");

    dom.in_scope(ScopeId::APP, || {
        show.call((rsx! { p { "Reopened" } }, None))
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("data-open=\"true\""), "{html}");
    assert!(html.contains("data-purpose=\"required\""), "{html}");
    assert!(html.contains("dir=\"ltr\""), "{html}");
    assert!(!html.contains("dir=\"rtl\""), "{html}");
    assert!(
        html.contains("--_dialog-explicit-padding:var(--spacing-0)"),
        "{html}"
    );
    assert!(html.contains("Reopened"), "{html}");
    assert!(!html.contains("Replacement"), "{html}");
}

#[test]
fn dialog_content_starts_outside_parent_group_but_can_supply_its_own() {
    let mut dom = VirtualDom::new(|| {
        let dialog = use_imperative_dialog();
        let commands = (dialog.show, dialog.hide);
        use_context_provider(|| commands);
        rsx! {
            ButtonGroup { label: "Outer group", size: ElementSize::Large, is_disabled: true,
                Button { label: "Outer action" }
                {dialog.element}
            }
        }
    });
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let (show, _) = consume_context::<Commands>();
        show.call((
            rsx! {
                Button { label: "Standalone" }
                ButtonGroup { label: "Inner group", size: ElementSize::Small,
                    Button { label: "Inner action" }
                }
            },
            None,
        ));
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    let (outer, inner) = html.split_once("<dialog ").unwrap();
    assert!(outer.contains("aria-disabled=\"true\""), "{html}");
    assert!(outer.contains("data-size=\"lg\""), "{html}");
    assert!(!inner.contains("aria-disabled=\"true\""), "{html}");
    assert!(inner.contains("data-size=\"md\""), "{html}");
    assert!(inner.contains("data-size=\"sm\""), "{html}");
    assert_eq!(
        inner.matches("data-astryx-grouped=\"true\"").count(),
        1,
        "{html}"
    );
}

#[test]
fn every_padding_step_can_patch_the_hook_and_survives_reopen() {
    let mut dom = VirtualDom::new(|| {
        let dialog = use_imperative_dialog();
        use_context_provider(|| (dialog.show, dialog.hide));
        dialog.element
    });
    dom.rebuild_in_place();
    assert!(!render(&dom).contains("--_dialog-explicit-padding"));
    let (show, hide) = dom.in_scope(ScopeId::APP, consume_context::<Commands>);
    for (step, token) in [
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
        dom.in_scope(ScopeId::APP, || {
            show.call((
                rsx! { "Padding probe" },
                Some(ImperativeDialogOptions {
                    padding: Some(step),
                    ..Default::default()
                }),
            ));
        });
        dom.render_immediate_to_vec();
        let expected = format!("--_dialog-explicit-padding:var(--spacing-{token})");
        let html = render(&dom);
        assert!(html.contains(&expected), "{html}");
        assert_eq!(
            html.matches("--_dialog-explicit-padding:").count(),
            1,
            "{html}"
        );
        dom.in_scope(ScopeId::APP, || hide.call(()));
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert!(html.contains("data-open=\"false\""), "{html}");
        assert!(html.contains(&expected), "{html}");
        dom.in_scope(ScopeId::APP, || {
            show.call((rsx! { "Reopened padding" }, None))
        });
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert!(html.contains("data-open=\"true\""), "{html}");
        assert!(html.contains(&expected), "{html}");
    }
}

#[test]
fn attribute_patches_replace_matching_keys_and_cannot_override_dialog_owned_attributes() {
    let mut dom = VirtualDom::new(|| {
        let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
            label: Some("Explicit name".into()),
            labelled_by: Some("caller-title".into()),
            class: Some("caller-surface".into()),
            attributes: vec![
                Attribute::new("dir", "rtl", None, false),
                Attribute::new("lang", "en", None, false),
                Attribute::new("data-marker", "plain-old", None, false),
                Attribute::new("data-marker", "namespaced-kept", Some("urn:test"), false),
            ],
            ..Default::default()
        });
        use_context_provider(|| (dialog.show, dialog.hide));
        dialog.element
    });
    dom.rebuild_in_place();
    let (show, hide) = dom.in_scope(ScopeId::APP, consume_context::<Commands>);
    dom.in_scope(ScopeId::APP, || {
        show.call((
            rsx! { h2 { id: "caller-title", "Caller title" } },
            Some(ImperativeDialogOptions {
                attributes: vec![
                    Attribute::new("dir", "ltr", None, false),
                    Attribute::new("data-marker", "plain-new", None, false),
                    Attribute::new("data-marker", "plain-latest", None, false),
                    Attribute::new("title", "Additional hint", None, false),
                    Attribute::new("open", "forbidden-open", None, false),
                    Attribute::new("hidden", "forbidden-hidden", None, false),
                    Attribute::new("data-open", "forbidden-state", None, false),
                    Attribute::new("data-variant", "forbidden-variant", None, false),
                    Attribute::new("data-purpose", "forbidden-purpose", None, false),
                    Attribute::new("class", "forbidden-class", None, false),
                    Attribute::new("style", "forbidden-style", None, false),
                    Attribute::new("aria-label", "forbidden-name", None, false),
                    Attribute::new("aria-labelledby", "forbidden-title", None, false),
                ],
                ..Default::default()
            }),
        ));
    });
    dom.render_immediate_to_vec();
    for is_reopened in [false, true] {
        if is_reopened {
            dom.in_scope(ScopeId::APP, || hide.call(()));
            dom.render_immediate_to_vec();
            dom.in_scope(ScopeId::APP, || {
                show.call((rsx! { "Reopened attributes" }, None))
            });
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        for fragment in [
            "dir=\"ltr\"",
            "lang=\"en\"",
            "data-marker=\"plain-latest\"",
            "data-marker=\"namespaced-kept\"",
            "title=\"Additional hint\"",
            "aria-label=\"Explicit name\"",
            "aria-labelledby=\"caller-title\"",
            "astryx-dialog caller-surface",
            "data-open=\"true\"",
            "data-variant=\"standard\"",
            "data-purpose=\"info\"",
        ] {
            assert!(html.contains(fragment), "missing {fragment}: {html}");
        }
        for fragment in ["forbidden-", "plain-old", "plain-new", "dir=\"rtl\""] {
            assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
        }
        assert!(!html.contains(" open="), "{html}");
    }
}

#[test]
fn changing_defaults_fill_only_fields_and_attribute_keys_not_already_stored() {
    let mut dom = VirtualDom::new(|| {
        let stage = use_signal(|| 0_u8);
        let current = stage();
        let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
            width: Some(SizeValue::from(if current == 0 {
                "32rem"
            } else {
                "64rem"
            })),
            label: Some(
                if current == 0 {
                    "Initial name"
                } else {
                    "Changed name"
                }
                .into(),
            ),
            max_height: (current > 0)
                .then(|| SizeValue::from(if current == 1 { 300 } else { 600 })),
            padding: (current > 0).then_some(SpacingStep::Eight),
            class: (current > 0).then(|| "fresh-default".into()),
            attributes: if current == 0 {
                vec![Attribute::new("dir", "rtl", None, false)]
            } else {
                vec![
                    Attribute::new("dir", "ltr", None, false),
                    Attribute::new("lang", if current == 1 { "fr" } else { "de" }, None, false),
                ]
            },
            ..Default::default()
        });
        use_context_provider(|| ((dialog.show, dialog.hide), stage));
        dialog.element
    });
    dom.rebuild_in_place();
    let ((show, hide), mut stage) =
        dom.in_scope(ScopeId::APP, consume_context::<(Commands, Signal<u8>)>);
    dom.in_scope(ScopeId::APP, || stage.set(1));
    dom.render_immediate_to_vec();
    let html = render(&dom);
    for fragment in [
        "--_dialog-width:32rem",
        "--_dialog-max-height:300px",
        "--_dialog-explicit-padding:var(--spacing-8)",
        "aria-label=\"Initial name\"",
        "dir=\"rtl\"",
        "lang=\"fr\"",
        "astryx-dialog fresh-default",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    assert!(!html.contains("Changed name"), "{html}");
    dom.in_scope(ScopeId::APP, || stage.set(2));
    dom.render_immediate_to_vec();
    let html = render(&dom);
    for fragment in [
        "--_dialog-width:32rem",
        "--_dialog-max-height:600px",
        "lang=\"de\"",
        "dir=\"rtl\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    dom.in_scope(ScopeId::APP, || {
        show.call((
            rsx! { "Zero dimensions" },
            Some(ImperativeDialogOptions {
                width: Some(SizeValue::from(0)),
                max_height: Some(SizeValue::from(0)),
                padding: Some(SpacingStep::Zero),
                is_inline: Some(false),
                label: Some("Patched name".into()),
                class: Some(String::new()),
                attributes: vec![Attribute::new("lang", "es", None, false)],
                ..Default::default()
            }),
        ));
    });
    dom.render_immediate_to_vec();
    dom.in_scope(ScopeId::APP, || {
        hide.call(());
        stage.set(3);
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("data-open=\"false\""), "{html}");
    assert!(html.contains("Zero dimensions"), "{html}");
    dom.in_scope(ScopeId::APP, || {
        show.call((rsx! { "Current defaults and stored patches" }, None))
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    for fragment in [
        "<dialog ",
        "data-open=\"true\"",
        "--_dialog-width:0px",
        "--_dialog-max-height:0px",
        "--_dialog-explicit-padding:var(--spacing-0)",
        "aria-label=\"Patched name\"",
        "dir=\"rtl\"",
        "lang=\"es\"",
    ] {
        assert!(html.contains(fragment), "missing {fragment}: {html}");
    }
    for fragment in [
        "fresh-default",
        "64rem",
        "600px",
        "lang=\"de\"",
        "Zero dimensions",
    ] {
        assert!(!html.contains(fragment), "unexpected {fragment}: {html}");
    }
}

#[test]
fn purpose_and_all_logical_offsets_delegate_to_the_existing_dialog() {
    for (purpose, expected) in [
        (DialogPurpose::Info, "info"),
        (DialogPurpose::Form, "form"),
        (DialogPurpose::Required, "required"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |purpose: DialogPurpose| {
                let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
                    purpose: Some(purpose),
                    position: Some(DialogPosition {
                        start: Some(SizeValue::from(0)),
                        end: Some(SizeValue::from("2rem")),
                        top: Some(SizeValue::from(-2)),
                        bottom: Some(SizeValue::from("10vh")),
                    }),
                    ..Default::default()
                });
                dialog.element
            },
            purpose,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(
            html.contains(&format!("data-purpose=\"{expected}\"")),
            "{html}"
        );
        assert_eq!(
            html.contains("role=\"alertdialog\""),
            purpose == DialogPurpose::Required,
            "{html}"
        );
        for fragment in [
            "inset-inline-start:0px",
            "inset-inline-end:2rem",
            "inset-block-start:-2px",
            "inset-block-end:10vh",
        ] {
            assert!(html.contains(fragment), "missing {fragment}: {html}");
        }
    }
}

type Commands = (
    Callback<(Element, Option<ImperativeDialogOptions>)>,
    Callback<()>,
);
