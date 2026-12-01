use dioxus::html::FileData;
use dioxus::prelude::*;

use astryx_dioxus::{
    FieldStatusInput, FieldStatusPlacement, FileInput, FileInputProps, InputStatusType,
};

#[component]
pub(super) fn FileInputExamples() -> Element {
    let mut count = use_signal(|| 0);
    let mut is_loading = use_signal(|| false);
    rsx! {
        section { id: "file-input-examples",
            h2 { "File Input" }
            FileInputBasic {}
            FileInputShowcase {}
            form { enctype: "multipart/form-data",
                FileInput { label: "Upload file", width: Some(350.into()), html_name: "attachment",
                    description: "Choose a local file. This demo does not upload it.",
                    accept: ".txt", is_required: true, is_loading: is_loading(),
                    on_change: move |files: Vec<FileData>| count.set(files.len()),
                }
                output { id: "file-input-count", "{count()} selected" }
                button { id: "file-input-toggle-loading", r#type: "button", onclick: move |_| is_loading.toggle(), "Toggle simulated loading" }
                FileInput { label: "Attachments", html_name: "attachments", is_multiple: true,
                    description: "Use the project’s current documents.", status_variant: FieldStatusPlacement::Detached,
                    status: FieldStatusInput { status_type: InputStatusType::Error,
                        message: Some("The previous attachments are out of date.".into()), message_id: Some("attachment-status".into()) },
                }
                FileInput { label: "Unavailable upload", html_name: "unavailable", is_disabled: true,
                    disabled_message: "Uploads are unavailable in this example." }
            }
        }
    }
}

#[component]
fn FileInputBasic() -> Element {
    let mut value = use_signal(|| None::<FileData>);
    rsx! {
        section { id: "file-input-basic",
            h3 { "FileInput — Basic" }
            FileInput { label: "Resume", width: Some(350.into()),
                selection: FileInputProps::single_selection(value(), Callback::new(move |next| value.set(next))),
                accept: ".pdf,.docx", description: "PDF or Word document, up to 5 MB", max_size: Some(5 * 1024 * 1024),
            }
        }
    }
}

#[component]
fn FileInputShowcase() -> Element {
    let mut value = use_signal(|| None::<FileData>);
    rsx! {
        section { id: "file-input-showcase",
            h3 { "FileInput" }
            FileInput { label: "Upload file", width: Some(350.into()),
                selection: FileInputProps::single_selection(value(), Callback::new(move |next| value.set(next))),
                placeholder: "Drag files here or click to browse",
            }
        }
    }
}
