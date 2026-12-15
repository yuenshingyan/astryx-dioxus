use dioxus::prelude::*;

use astryx_dioxus::{
    Button, CodeBlockProps, CodeBlockWithLanguage, Dialog, DialogHeader, DialogPosition,
    DialogPurpose, DialogVariant, ImperativeDialogOptions, Layout, LayoutContent, LayoutFooter,
    LayoutHeight, SizeValue, Text, use_imperative_dialog, use_imperative_dialog_with_options,
};

/// Functional fixture: one hook retains options across replacement and reopen.
#[component]
pub(super) fn ImperativeDialogExamples() -> Element {
    let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
        label: Some("Imperative dialog contract".to_owned()),
        ..Default::default()
    });
    let show = dialog.show;
    let hide = dialog.hide;
    rsx! {
        section { id: "imperative-dialog-examples", "data-open": dialog.is_open.to_string(),
            h3 { "useImperativeDialog" }
            for (id, title, purpose, variant) in [
                ("info", "Open info", DialogPurpose::Info, DialogVariant::Standard),
                ("form", "Open form", DialogPurpose::Form, DialogVariant::Standard),
                ("required", "Open required", DialogPurpose::Required, DialogVariant::Standard),
                ("fullscreen", "Open fullscreen", DialogPurpose::Info, DialogVariant::Fullscreen),
            ] {
                button { id: "imperative-dialog-{id}", onclick: move |_| {
                    show.call((rsx! {
                        p { "Arbitrary caller content" }
                        label { "Edit value" input { id: "imperative-dialog-input" } }
                        button { id: "imperative-dialog-replace", onclick: move |_| {
                            show.call((rsx! {
                                strong { "Replacement content" }
                                button { id: "imperative-dialog-hide", onclick: move |_| hide.call(()), "Hide" }
                            }, None));
                        }, "Replace content" }
                        button { id: "imperative-dialog-hide", onclick: move |_| hide.call(()), "Hide" }
                    }, Some(ImperativeDialogOptions {
                        purpose: Some(purpose),
                        variant: Some(variant),
                        ..Default::default()
                    })));
                }, "{title}" }
            }
            button { id: "imperative-dialog-reopen", onclick: move |_| {
                show.call((rsx! {
                    em { "Reopened content" }
                    button { id: "imperative-dialog-hide", onclick: move |_| hide.call(()), "Hide" }
                }, None));
            }, "Reopen with stored options" }
            {dialog.element}
        }
        ImperativeDialogSourceExamples {}
        ImperativeDialogUnmountFixture {}
        LayerResetFixture {}
        DialogNamingExample {}
        DialogNamingTransitions {}
    }
}

const IMPERATIVE_DIALOG_OUTPUT: &str = "$ cargo fmt --check\nFormatting is up to date.";

/// Recovered source patterns, separate from the functional regression fixtures.
#[component]
pub(super) fn ImperativeDialogSourceExamples() -> Element {
    let dialog = use_imperative_dialog();
    let show = dialog.show;
    let hide = dialog.hide;
    let output = use_imperative_dialog();
    let show_output = output.show;
    let hide_output = output.hide;
    rsx! {
        section { id: "imperative-dialog-source-examples", "data-open": dialog.is_open.to_string(),
            "data-output-open": output.is_open.to_string(),
            h3 { "useImperativeDialog source examples" }
            Button { id: "imperative-dialog-open", label: "Open", onclick: move |_| {
                show.call((rsx! { MyContent { on_close: hide } }, None));
            } }
            Button { id: "imperative-dialog-output", label: "Show output", onclick: move |_| {
                show_output.call((rsx! {
                    Layout { height: LayoutHeight::Auto,
                        header: rsx! { DialogHeader { title: rsx! { "Command output" }, on_open_change: move |_| hide_output.call(()) } },
                        LayoutContent {
                            CodeBlockWithLanguage {
                                language: "bash",
                                block: CodeBlockProps::builder().code(IMPERATIVE_DIALOG_OUTPUT).build(),
                            }
                        }
                    }
                }, Some(ImperativeDialogOptions {
                    width: Some(SizeValue::from("36rem")),
                    position: Some(DialogPosition {
                        start: Some(SizeValue::from("var(--spacing-4)")),
                        top: Some(SizeValue::from("10dvh")),
                        ..Default::default()
                    }),
                    ..Default::default()
                })));
            } }
            {dialog.element}
            {output.element}
        }
    }
}

#[component]
fn MyContent(on_close: EventHandler<()>) -> Element {
    rsx! {
        Layout { height: LayoutHeight::Auto,
            header: rsx! { DialogHeader { title: rsx! { "Workspace details" },
                subtitle: rsx! { "Current workspace" }, on_open_change: move |_| on_close.call(()) } },
            footer: rsx! { LayoutFooter {
                Button { id: "imperative-dialog-done", label: "Done", onclick: move |_| on_close.call(()) }
            } },
            LayoutContent {
                p { "Your workspace is ready." }
                ul { li { "Members can review shared projects." } }
            }
        }
    }
}

/// Separate fixture: removing the hook owner must release a pending entrance.
#[component]
fn ImperativeDialogUnmountFixture() -> Element {
    let mut has_dialog = use_signal(|| true);
    rsx! {
        section { id: "imperative-dialog-mount", "data-mounted": has_dialog.to_string(),
            h3 { "Dialog owner lifetime" }
            button { id: "imperative-dialog-mount-toggle", onclick: move |_| {
                let should_mount = !has_dialog();
                has_dialog.set(should_mount);
            }, if has_dialog() { "Unmount hook" } else { "Mount hook" } }
            if has_dialog() {
                MountedImperativeDialog { on_unmount: move |_| has_dialog.set(false) }
            }
        }
    }
}

#[component]
fn MountedImperativeDialog(on_unmount: EventHandler<()>) -> Element {
    let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
        label: Some("Mounted entrance lifecycle".to_owned()),
        ..Default::default()
    });
    let show = dialog.show;
    let hide = dialog.hide;
    rsx! {
        button { id: "imperative-dialog-mounted-open", onclick: move |_| {
            show.call((rsx! {
                p { "Mounted hook content" }
                button { id: "imperative-dialog-mounted-hide", onclick: move |_| hide.call(()), "Hide" }
                button { id: "imperative-dialog-mounted-unmount", onclick: move |_| on_unmount.call(()), "Unmount owner" }
            }, None));
        }, "Open mounted dialog" }
        {dialog.element}
    }
}

/// Source-derived Layer reset fixture, independent of the lifecycle fixtures above.
#[component]
fn LayerResetFixture() -> Element {
    let mut is_alternate_theme = use_signal(|| false);
    let mut has_caller_class = use_signal(|| false);
    // The initial None remains unstored: changed defaults can then supply or remove
    // the caller class without a show patch permanently taking ownership of it.
    let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
        label: Some("Layer reset modal".to_owned()),
        class: has_caller_class().then(|| "layer-reset-caller".to_owned()),
        ..Default::default()
    });
    let show = dialog.show;
    let hide = dialog.hide;
    let tokens = if is_alternate_theme() {
        "--font-family-body:monospace;--text-body-size:19px;--text-body-weight:600;--text-body-leading:1.7;--color-text-primary:rgb(92, 31, 143)"
    } else {
        "--font-family-body:serif;--text-body-size:15px;--text-body-weight:400;--text-body-leading:1.4;--color-text-primary:rgb(24, 75, 98)"
    };
    rsx! {
        section {
            id: "layer-reset-example",
            style: tokens,
            "data-open": dialog.is_open.to_string(),
            "data-alternate-theme": is_alternate_theme().to_string(),
            "data-caller-class": has_caller_class().to_string(),
            h3 { "Layer text and structural resets" }
            button { id: "layer-reset-open", onclick: move |_| {
                show.call((rsx! {
                    LayerResetProbe { prefix: "layer-reset-modal" }
                    div { style: "writing-mode:horizontal-tb;direction:ltr;text-indent:0;white-space:normal",
                        button { id: "layer-reset-theme", onclick: move |_| {
                            let next = !is_alternate_theme();
                            is_alternate_theme.set(next);
                        }, "Toggle local body tokens" }
                        button { id: "layer-reset-class", onclick: move |_| {
                            let next = !has_caller_class();
                            has_caller_class.set(next);
                        }, "Toggle caller class" }
                        button { id: "layer-reset-hide", onclick: move |_| hide.call(()), "Hide layer reset modal" }
                    }
                }, None));
            }, "Open layer reset modal" }
            // Sixteen pinned text properties plus Dialog's existing primary color.
            div {
                id: "layer-reset-reference",
                style: "font-family:var(--font-family-body);font-size:var(--text-body-size);font-weight:var(--text-body-weight);line-height:var(--text-body-leading);font-style:normal;text-align:start;text-align-last:auto;text-indent:0;text-transform:none;letter-spacing:normal;word-spacing:normal;text-shadow:none;white-space:normal;word-break:normal;overflow-wrap:normal;hyphens:manual;color:var(--color-text-primary)",
                "Active body typography reference"
            }
            div {
                id: "layer-reset-hostile",
                dir: "rtl",
                style: "writing-mode:vertical-rl;font-family:cursive;font-size:27px;font-weight:900;line-height:2.3;font-style:italic;text-align:center;text-align-last:justify;text-indent:23px;text-transform:uppercase;letter-spacing:4px;word-spacing:9px;text-shadow:2px 3px 1px red;white-space:pre-wrap;word-break:break-all;overflow-wrap:anywhere;hyphens:auto;color:rgb(173, 18, 27);--step-connector-gap:17px;--_astryx-text-overflow-wrap:anywhere;--layer-reset-unrelated:retained;--step-unrelated:29px",
                {dialog.element}
                Dialog {
                    id: "layer-reset-inline",
                    label: "Layer reset inline preview",
                    is_open: true,
                    is_inline: true,
                    on_open_change: |_| {},
                    LayerResetProbe { prefix: "layer-reset-inline" }
                }
            }
        }
    }
}

#[component]
fn LayerResetProbe(prefix: String) -> Element {
    rsx! {
        span { id: "{prefix}-plain", "Unstyled inherited body text" }
        Text { id: "{prefix}-text", "Text keeps its own break-word fallback" }
        div {
            id: "{prefix}-inner",
            style: "font-style:oblique;text-align:end;letter-spacing:2px;--step-connector-gap:31px;--_astryx-text-overflow-wrap:normal",
            Text { id: "{prefix}-inner-text", "Explicit inner formatting survives" }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogNamePolicy {
    Automatic,
    ExplicitLabel,
    LiteralDialog,
    EmptyLabel,
    ExplicitReference,
    LabelAndReference,
    EmptyReference,
}

impl DialogNamePolicy {
    fn options(self) -> (Option<String>, Option<String>) {
        match self {
            Self::Automatic => (None, None),
            Self::ExplicitLabel => (Some("Explicit workspace".to_owned()), None),
            Self::LiteralDialog => (Some("Dialog".to_owned()), None),
            Self::EmptyLabel => (Some(String::new()), None),
            Self::ExplicitReference => (None, Some("dialog-naming-reference".to_owned())),
            Self::LabelAndReference => (
                Some("Ignored label".to_owned()),
                Some("dialog-naming-reference".to_owned()),
            ),
            Self::EmptyReference => (Some("Reference fallback".to_owned()), Some(String::new())),
        }
    }
}

#[component]
fn DialogNamingExample() -> Element {
    let mut has_owner = use_signal(|| true);
    rsx! {
        section { id: "dialog-naming-example", "data-mounted": has_owner().to_string(),
            h3 { "Dialog accessible naming" }
            button { id: "dialog-naming-mount", onclick: move |_| has_owner.set(true),
                "Mount naming owner"
            }
            if has_owner() {
                DialogNamingOwner { on_unmount: move |_| has_owner.set(false) }
            }
        }
    }
}

#[component]
fn DialogNamingOwner(on_unmount: EventHandler<()>) -> Element {
    let policy = use_signal(|| DialogNamePolicy::Automatic);
    let (label, labelled_by) = policy().options();
    // Both fields start omitted and no show patch stores them. Live defaults can
    // therefore return to omission, unlike a permanently stored Some patch.
    let dialog = use_imperative_dialog_with_options(ImperativeDialogOptions {
        label,
        labelled_by,
        attributes: vec![Attribute::new("id", "dialog-naming-surface", None, false)],
        ..Default::default()
    });
    let show = dialog.show;
    let hide = dialog.hide;
    rsx! {
        button { id: "dialog-naming-open", onclick: move |_| {
            show.call((rsx! { DialogNamingContent { policy, hide, on_unmount } }, None));
        }, "Open naming dialog" }
        {dialog.element}
        // A distinct Dialog context outside the native subtree prevents this
        // visible preview from supplying either a modal name or focus target.
        Dialog { id: "dialog-naming-inline", is_inline: true, is_open: true,
            on_open_change: |_| {},
            DialogHeader { title: rsx! { "Inline workspace" } }
        }
    }
}

#[component]
fn DialogNamingContent(
    mut policy: Signal<DialogNamePolicy>,
    hide: Callback<()>,
    on_unmount: EventHandler<()>,
) -> Element {
    let mut is_revised = use_signal(|| false);
    let mut has_header = use_signal(|| true);
    let mut has_second_header = use_signal(|| false);
    let mut has_custom_id = use_signal(|| false);
    let title_id = has_custom_id().then(|| "dialog-naming-custom".to_owned());
    rsx! {
        div { id: "dialog-naming-content",
            if has_header() {
                div { id: "dialog-naming-primary",
                    DialogHeader { title_id,
                        title: rsx! { if is_revised() { "Workspace revised" } else { "Workspace details" } }
                    }
                }
            }
            if has_second_header() {
                div { id: "dialog-naming-second",
                    DialogHeader { title: rsx! { "Secondary workspace" } }
                }
            }
            label { r#for: "dialog-naming-input", "Workspace value" }
            input { id: "dialog-naming-input",
                // Native keyboard transitions let the suite observe naming
                // changes without moving focus away from this ordinary input.
                onkeydown: move |event| {
                    match event.key().to_string().as_str() {
                        "1" => policy.set(DialogNamePolicy::Automatic),
                        "2" => policy.set(DialogNamePolicy::ExplicitLabel),
                        "3" => policy.set(DialogNamePolicy::LiteralDialog),
                        "4" => policy.set(DialogNamePolicy::EmptyLabel),
                        "5" => policy.set(DialogNamePolicy::ExplicitReference),
                        "6" => policy.set(DialogNamePolicy::LabelAndReference),
                        "7" => policy.set(DialogNamePolicy::EmptyReference),
                        "r" => { let next = !is_revised(); is_revised.set(next); }
                        "h" => { let next = !has_header(); has_header.set(next); }
                        "s" => { let next = !has_second_header(); has_second_header.set(next); }
                        "c" => { let next = !has_custom_id(); has_custom_id.set(next); }
                        _ => {}
                    }
                }
            }
            p { id: "dialog-naming-reference", "Reference name" }
            for (name, next) in [
                ("automatic", DialogNamePolicy::Automatic),
                ("label", DialogNamePolicy::ExplicitLabel),
                ("literal", DialogNamePolicy::LiteralDialog),
                ("empty-label", DialogNamePolicy::EmptyLabel),
                ("reference", DialogNamePolicy::ExplicitReference),
                ("both", DialogNamePolicy::LabelAndReference),
                ("empty-reference", DialogNamePolicy::EmptyReference),
            ] {
                button { id: "dialog-naming-policy-{name}", onclick: move |_| policy.set(next), "{name}" }
            }
            button { id: "dialog-naming-rename", onclick: move |_| {
                let next = !is_revised(); is_revised.set(next);
            }, "Rename title (r)" }
            button { id: "dialog-naming-header", onclick: move |_| {
                let next = !has_header(); has_header.set(next);
            }, "Toggle primary Header (h)" }
            button { id: "dialog-naming-second-toggle", onclick: move |_| {
                let next = !has_second_header(); has_second_header.set(next);
            }, "Toggle second Header (s)" }
            button { id: "dialog-naming-custom-toggle", onclick: move |_| {
                let next = !has_custom_id(); has_custom_id.set(next);
            }, "Toggle custom title ID (c)" }
            button { id: "dialog-naming-hide", onclick: move |_| hide.call(()), "Hide naming dialog" }
            button { id: "dialog-naming-unmount", onclick: move |_| on_unmount.call(()), "Unmount naming owner" }
            Dialog { id: "dialog-naming-nested", is_open: false, on_open_change: |_| {},
                DialogHeader { title: rsx! { "Foreign nested workspace" } }
            }
            Dialog { id: "dialog-naming-inline-nested", is_inline: true, is_open: true,
                on_open_change: |_| {},
                DialogHeader { title: rsx! { "Foreign inline workspace" } }
            }
        }
    }
}

#[component]
fn DialogNamingTransitions() -> Element {
    let mut is_inline = use_signal(|| true);
    let mut is_open = use_signal(|| true);
    rsx! {
        section { id: "dialog-naming-transitions",
            h3 { "Dialog naming across presentation changes" }
            button { id: "dialog-naming-transition-open", onclick: move |_| {
                is_inline.set(false);
                is_open.set(true);
            }, "Open transition modal" }
            Dialog { id: "dialog-naming-transition", is_inline: is_inline(), is_open: is_open(),
                on_open_change: move |next| is_open.set(next),
                DialogHeader { title: rsx! { "Transition workspace" } }
                button { id: "dialog-naming-transition-inline", onclick: move |_| is_inline.set(true),
                    "Switch to inline"
                }
                button { id: "dialog-naming-transition-modal", onclick: move |_| is_inline.set(false),
                    "Switch to modal"
                }
                button { id: "dialog-naming-transition-hide", onclick: move |_| is_open.set(false), "Hide" }
            }
        }
    }
}
