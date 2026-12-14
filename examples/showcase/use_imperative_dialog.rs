use dioxus::prelude::*;

use astryx_dioxus::{
    DialogPurpose, DialogVariant, ImperativeDialogOptions, use_imperative_dialog_with_options,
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
    }
}
