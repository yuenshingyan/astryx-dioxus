use dioxus::core::current_scope_id;
use dioxus::html::FileData;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, FocusOptions, HtmlInputElement};

use crate::field::input_clear_button::InputClearButton;
use crate::field_status::status_icon;
use crate::form_layout::form_layout_context::{FormLayoutContext, FormLayoutDirection};
use crate::hooks::use_announce::use_announce;
use crate::hooks::use_resolved_required::use_resolved_required;
use crate::i18n::use_message;
use crate::input_group::input_group_internal_context::InputGroupInternalContext;
use crate::utils::disabled_interaction::cancel_disabled_key;
use crate::{
    Field, FieldStatusInput, FieldStatusPlacement, Icon, IconSize, InfoTip, InputStatusType,
    SizeValue, Spinner, SpinnerSize,
};

use super::selection::validate_files;
use super::{FileInputChangeAction, FileInputMode, FileInputSelection, FileInputStatusPlacement};

impl FileInputProps {
    /// Pair a controlled single-file value with the handler for picks and clears.
    pub fn single_selection(
        value: Option<FileData>,
        on_change: EventHandler<Option<FileData>>,
    ) -> FileInputSelection {
        FileInputSelection::Single { value, on_change }
    }

    /// Pair a controlled multi-file value with the handler for picks and clears.
    pub fn multiple_selection(
        value: Vec<FileData>,
        on_change: EventHandler<Vec<FileData>>,
    ) -> FileInputSelection {
        FileInputSelection::Multiple { value, on_change }
    }
}

/// File picker with an opt-in controlled selection. The caller owns all file
/// reading and uploading. Without `selection`, the legacy native picker and
/// vector callback remain available.
#[component]
pub fn FileInput(
    label: String,
    #[props(default)] on_change: Option<EventHandler<Vec<FileData>>>,
    #[props(default)] html_name: Option<String>,
    #[props(default)] accept: Option<String>,
    #[props(default)] description: Option<String>,
    /// Caller-supplied feedback overrides local validation feedback.
    #[props(default)]
    status: Option<FieldStatusInput>,
    /// Legacy inline placement. Use `status_placement` to explicitly attach a
    /// dropzone message or to put the message in a tooltip.
    #[props(default)]
    status_variant: FieldStatusPlacement,
    #[props(default)] is_multiple: bool,
    #[props(default)] is_required: bool,
    #[props(default)] is_disabled: bool,
    /// Block new selections while caller-owned work is in progress.
    #[props(default)]
    is_loading: bool,
    #[props(default)] is_label_hidden: bool,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] mode: FileInputMode,
    /// Controlled value and callback. The variant determines multiplicity and
    /// takes precedence over `is_multiple` and the legacy `on_change`.
    #[props(default)]
    selection: Option<FileInputSelection>,
    #[props(default)] is_optional: bool,
    #[props(default)] label_tooltip: Option<String>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] status_placement: Option<FileInputStatusPlacement>,
    /// Maximum size of each file, in bytes.
    #[props(default)]
    max_size: Option<u64>,
    /// Maximum number of accepted files per selection in multiple mode.
    #[props(default)]
    max_files: Option<usize>,
    #[props(default)] change_action: Option<FileInputChangeAction>,
    #[props(default)] disabled_message: Option<String>,
    /// Styles the entire field, except inside InputGroup or horizontal-labels FormLayout.
    #[props(default)]
    container_class: String,
    #[props(default)] container_style: String,
    /// Styles the visible control box, not the native input.
    #[props(default)]
    control_class: String,
    #[props(default)] control_style: String,
) -> Element {
    let id = use_hook(|| format!("astryx-file-input-{}", current_scope_id().0));
    let mut native_input = use_signal(|| None::<MountedEvent>);
    let mut local_files = use_signal(Vec::<FileData>::new);
    let mut pending = use_signal(|| None::<Vec<FileData>>);
    let mut validation_error = use_signal(|| None::<String>);
    let mut is_drag_over = use_signal(|| false);
    let announce = use_announce(&id);

    let layout = try_consume_context::<FormLayoutContext>().map(|context| context());
    let group = try_consume_context::<InputGroupInternalContext>();
    let is_horizontal =
        layout.is_some_and(|layout| layout.direction == FormLayoutDirection::HorizontalLabels);
    let conveys_required = use_resolved_required(is_required, is_optional);
    let is_required = is_required && !is_optional;
    let is_disabled = is_disabled || group.is_some_and(|group| (group.0)().is_disabled);
    let is_multiple = selection.as_ref().map_or(is_multiple, |selection| {
        matches!(selection, FileInputSelection::Multiple { .. })
    });
    let is_dropzone = mode == FileInputMode::Dropzone;
    let is_controlled = selection.is_some();
    // Keep the native filename and reset semantics of the existing named form picker.
    let has_custom_display = is_controlled
        || is_dropzone
        || placeholder.is_some()
        || change_action.is_some()
        || html_name.is_none();
    let disabled_message =
        disabled_message.filter(|message| is_disabled && !message.trim().is_empty());
    let is_native_disabled = is_disabled && disabled_message.is_none();
    // Controlled file handles are never copied into the native input. An empty
    // form association also keeps focusable disabled controls out of FormData.
    let form = (is_controlled || (is_disabled && !is_native_disabled)).then_some("");
    let description = description.filter(|text| !text.is_empty());
    let description_id = description.as_ref().map(|_| format!("{id}-description"));
    let disabled_id = disabled_message.as_ref().map(|_| format!("{id}-disabled"));
    let required_id = conveys_required.then(|| format!("{id}-required"));
    let status = status
        .or_else(|| {
            validation_error().map(|message| FieldStatusInput {
                status_type: InputStatusType::Error,
                message: Some(message),
                message_id: None,
            })
        })
        .map(|mut status| {
            status.message = status.message.filter(|message| !message.trim().is_empty());
            status.message_id = status.message.as_ref().map(|_| {
                status
                    .message_id
                    .filter(|id| {
                        !id.is_empty() && !id.bytes().any(|byte| byte.is_ascii_whitespace())
                    })
                    .unwrap_or_else(|| format!("{id}-status"))
            });
            status
        });
    let severity = status.as_ref().map(|status| status.status_type);
    let status_id = status.as_ref().and_then(|status| status.message_id.clone());
    let described_by = [
        description_id.as_deref(),
        status_id.as_deref(),
        required_id.as_deref(),
        disabled_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let status_placement = resolve_status_placement(mode, status_variant, status_placement);
    let field_placement = match status_placement {
        FileInputStatusPlacement::Attached => FieldStatusPlacement::Attached,
        FileInputStatusPlacement::Detached | FileInputStatusPlacement::Tooltip => {
            FieldStatusPlacement::Detached
        }
    };
    let tooltip_status = (status_placement == FileInputStatusPlacement::Tooltip)
        .then(|| status.as_ref()?.message.clone().zip(status_id.clone()))
        .flatten();
    let inline_status = (status_placement != FileInputStatusPlacement::Tooltip)
        .then_some(status)
        .flatten();
    let is_busy = is_loading || pending.read().is_some();
    let is_blocked = is_disabled || is_busy;
    use_effect(use_reactive!(|(is_dropzone, is_blocked)| {
        if !is_dropzone || is_blocked {
            is_drag_over.set(false);
        }
    }));
    let (has_files, file_names) = {
        let optimistic = pending.read();
        let local = local_files.read();
        let files = optimistic.as_deref().unwrap_or_else(|| {
            selection
                .as_ref()
                .map_or(local.as_slice(), FileInputSelection::files)
        });
        let names = files.iter().map(FileData::name).collect::<Vec<_>>();
        (!names.is_empty(), names.join(", "))
    };
    let default_placeholder = if is_multiple {
        use_message("@astryx.fileInput.placeholderMultiple", "Choose files")
    } else {
        use_message("@astryx.fileInput.placeholder", "Choose file")
    };
    let label = if label.trim().is_empty() {
        default_placeholder.clone()
    } else {
        label
    };
    let display_text = if is_dropzone && !is_blocked && is_drag_over() && !has_files {
        use_message("@astryx.fileInput.dropHint", "Drop files here")
    } else if has_files {
        file_names.clone()
    } else {
        placeholder.unwrap_or(default_placeholder)
    };
    let accessible_name = has_custom_display.then(|| {
        if has_files {
            use_message("@astryx.fileInput.triggerWithFiles", "{label}: {fileNames}")
                .replace("{label}", &label)
                .replace("{fileNames}", &file_names)
        } else {
            label.clone()
        }
    });
    let clear_label =
        use_message("@astryx.fileInput.clearLabel", "Clear {label}").replace("{label}", &label);
    let can_override_container = !is_horizontal && group.is_none();
    let container_class = if can_override_container {
        format!("astryx-file-input {container_class}")
    } else {
        "astryx-file-input".to_owned()
    };
    let control_class = format!("astryx-file-input__entry {control_class}");

    let report = use_callback(move |(files, should_run_action): (Vec<FileData>, bool)| {
        if has_custom_display && selection.is_none() {
            local_files.set(files.clone());
        }
        let action = change_action.filter(|_| should_run_action);
        if action.is_some() {
            pending.set(Some(files.clone()));
        }
        if let Some(selection) = &selection {
            selection.report(&files);
        } else if let Some(on_change) = on_change {
            on_change.call(files.clone());
        }
        if let Some(action) = action {
            let operation = action.call(files);
            spawn(async move {
                operation.await;
                pending.set(None);
            });
        }
    });
    let receive = use_callback({
        let accept = accept.clone();
        move |(files, is_picker): (Vec<FileData>, bool)| {
            if is_blocked || pending.peek().is_some() {
                return;
            }
            let count = files.len();
            let (files, errors) =
                validate_files(files, accept.as_deref(), max_size, max_files, is_multiple);
            if is_picker && (is_controlled || count != files.len()) {
                reset_picker(native_input.peek().as_ref(), false);
            }
            if has_custom_display && errors.is_empty() && !files.is_empty() {
                let message = if files.len() == 1 {
                    use_message(
                        "@astryx.fileInput.fileSelected",
                        "File selected: {fileName}",
                    )
                    .replace("{fileName}", &files[0].name())
                } else {
                    use_message("@astryx.fileInput.filesSelected", "{count} files selected")
                        .replace("{count}", &files.len().to_string())
                };
                announce.call(message);
            }
            validation_error.set((!errors.is_empty()).then(|| errors.join(" ")));
            let should_run_action = !files.is_empty();
            report.call((files, should_run_action));
        }
    });

    rsx! {
        Field { class: container_class, style: if can_override_container { container_style } else { String::new() },
            label, input_id: id.clone(), is_label_hidden, is_optional, is_required, is_disabled,
            width, description, description_id, label_tooltip,
            status: inline_status, status_variant: field_placement,
            div { class: control_class, style: (!control_style.is_empty()).then_some(control_style),
                "data-mode": if is_dropzone { "dropzone" } else { "input" },
                "data-custom-display": has_custom_display.then_some("true"),
                "data-status": severity.map(InputStatusType::as_str),
                "data-loading": is_busy.then_some("true"), "data-disabled": is_disabled.then_some("true"),
                "data-drag-over": (is_dropzone && !is_blocked && is_drag_over()).then_some("true"),
                ondragenter: move |event: DragEvent| {
                    if is_dropzone {
                        event.prevent_default();
                        event.stop_propagation();
                        is_drag_over.set(!is_blocked);
                    }
                },
                ondragover: move |event: DragEvent| {
                    if is_dropzone {
                        event.prevent_default();
                        event.stop_propagation();
                        event.data_transfer().set_drop_effect(if is_blocked { "none" } else { "copy" });
                        if !is_blocked && !*is_drag_over.peek() { is_drag_over.set(true); }
                    }
                },
                ondragleave: move |event: DragEvent| {
                    if is_dropzone {
                        event.stop_propagation();
                        is_drag_over.set(false);
                    }
                },
                ondrop: move |event: DragEvent| {
                    if is_dropzone || is_blocked {
                        event.prevent_default();
                    }
                    if is_dropzone {
                        event.stop_propagation();
                        is_drag_over.set(false);
                        if !is_blocked {
                            let files = event.data_transfer().files();
                            if !files.is_empty() { receive.call((files, false)); }
                        }
                    }
                },
                input { class: "astryx-file-input__control", id, r#type: "file", name: html_name, form,
                    accept, multiple: is_multiple, required: is_required && form.is_none(), disabled: is_native_disabled,
                    "aria-label": accessible_name,
                    "aria-describedby": (!described_by.is_empty()).then_some(described_by),
                    "aria-invalid": (severity == Some(InputStatusType::Error)).then_some("true"),
                    "aria-disabled": ((is_disabled && !is_native_disabled) || is_busy).then_some("true"),
                    "aria-busy": is_busy.then_some("true"),
                    onmounted: move |event| native_input.set(Some(event)),
                    onkeydown: move |event| { if is_blocked || pending.peek().is_some() { cancel_disabled_key(&event); } },
                    onclick: move |event| { if is_blocked || pending.peek().is_some() { event.prevent_default(); } },
                    ondrop: move |event| { if !is_dropzone || is_blocked { event.prevent_default(); } },
                    onchange: move |event| receive.call((event.files(), true)),
                }
                if is_busy {
                    Spinner { size: if is_dropzone { SpinnerSize::Medium } else { SpinnerSize::Small }, is_decorative: true }
                } else if has_custom_display && (!is_dropzone || !has_files) {
                    UploadIcon { is_dropzone }
                }
                if has_custom_display && (!is_dropzone || !is_busy) {
                    span { class: "astryx-file-input__text", "aria-hidden": "true", "data-placeholder": (!has_files).then_some("true"), "{display_text}" }
                }
                if has_custom_display && has_files && !is_blocked {
                    InputClearButton { label: clear_label, onclick: move |_| {
                        if pending.peek().is_some() { return; }
                        validation_error.set(None);
                        reset_picker(native_input.peek().as_ref(), true);
                        report.call((Vec::new(), true));
                    } }
                }
                if let Some((message, message_id)) = tooltip_status {
                    InfoTip { class: "astryx-file-input__status", content: message.clone(),
                        label: use_message("@astryx.fileInput.statusTooltip", "File selection status") }
                    span { id: message_id, hidden: true, "{message}" }
                } else if !is_dropzone && !is_busy && let Some(severity) = severity {
                    Icon { class: "astryx-file-input__status-icon", size: IconSize::Small,
                        color: "var(--_file-input-border)", icon: status_icon(severity) }
                }
                if let (Some(message), Some(id)) = (disabled_message, disabled_id) {
                    span { class: "astryx-file-input__disabled-reason", id, role: "tooltip", "{message}" }
                }
            }
            if let Some(id) = required_id {
                span { id, hidden: true, {use_message("@astryx.fileInput.required", "Required")} }
            }
        }
    }
}

fn resolve_status_placement(
    mode: FileInputMode,
    legacy: FieldStatusPlacement,
    explicit: Option<FileInputStatusPlacement>,
) -> FileInputStatusPlacement {
    explicit.unwrap_or(match (mode, legacy) {
        (FileInputMode::Input, FieldStatusPlacement::Attached) => {
            FileInputStatusPlacement::Attached
        }
        _ => FileInputStatusPlacement::Detached,
    })
}

#[component]
fn UploadIcon(is_dropzone: bool) -> Element {
    rsx! {
        Icon { class: "astryx-file-input-icon", size: if is_dropzone { IconSize::Medium } else { IconSize::Small },
            color: "var(--color-icon-secondary)", icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                    stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: "M12 16V3m-5 5 5-5 5 5M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4" }
                }
            }
        }
    }
}

fn reset_picker(input: Option<&MountedEvent>, should_focus: bool) {
    let Some(input) = input else {
        return;
    };
    #[cfg(target_arch = "wasm32")]
    if let Some(element) = input
        .data()
        .downcast::<DomElement>()
        .and_then(|element| element.dyn_ref::<HtmlInputElement>())
    {
        element.set_value("");
        if should_focus {
            let options = FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = element.focus_with_options(&options);
        }
        return;
    }
    if should_focus {
        let input = input.clone();
        spawn(async move {
            let _ = input.data().set_focus(true).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use dioxus_ssr::render;

    use crate::{FieldStatusInput, InputStatusType};

    use super::FileInput;
    use super::{
        FieldStatusPlacement, FileInputMode, FileInputStatusPlacement, resolve_status_placement,
    };

    #[test]
    fn both_modes_render_idle_disabled_and_loading_states() {
        for (mode, expected) in [
            (FileInputMode::Input, "input"),
            (FileInputMode::Dropzone, "dropzone"),
        ] {
            for (is_disabled, is_loading) in [(false, false), (true, false), (false, true)] {
                let mut dom = VirtualDom::new_with_props(
                    |element: Element| element,
                    rsx! { FileInput { label: "Evidence", mode, is_disabled, is_loading } },
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                let input = html
                    .split('<')
                    .find(|tag| tag.starts_with("input "))
                    .unwrap();
                assert!(
                    html.contains(&format!("data-mode=\"{expected}\"")),
                    "{html}"
                );
                assert_eq!(input.contains(" disabled"), is_disabled, "{input}");
                assert_eq!(input.contains("aria-busy=\"true\""), is_loading, "{input}");
                assert_eq!(html.contains("data-loading=\"true\""), is_loading, "{html}");
                assert_eq!(
                    html.contains("data-disabled=\"true\""),
                    is_disabled,
                    "{html}"
                );
                assert_eq!(html.contains("astryx-spinner"), is_loading, "{html}");
                assert!(!html.contains("data-drag-over=\"true\""), "{html}");
                if is_loading {
                    assert!(html.contains("aria-hidden=\"true\""), "{html}");
                    assert!(input.contains("aria-disabled=\"true\""), "{input}");
                }
            }
        }
    }

    #[test]
    fn status_placement_renders_defaults_and_all_explicit_modes() {
        for mode in [FileInputMode::Input, FileInputMode::Dropzone] {
            for placement in [
                None,
                Some(FileInputStatusPlacement::Attached),
                Some(FileInputStatusPlacement::Detached),
                Some(FileInputStatusPlacement::Tooltip),
            ] {
                let mut dom = VirtualDom::new_with_props(
                    |element: Element| element,
                    rsx! {
                        FileInput { label: "Evidence", mode, status_placement: placement,
                            status: FieldStatusInput { status_type: InputStatusType::Error,
                                message: Some("Review evidence".into()), message_id: Some("evidence-status".into()) },
                        }
                    },
                );
                dom.rebuild_in_place();
                let html = render(&dom);
                assert!(html.contains("aria-invalid=\"true\""), "{html}");
                assert!(
                    html.contains("aria-describedby=\"evidence-status\""),
                    "{html}"
                );
                assert!(html.contains("Review evidence"), "{html}");
                let resolved = placement.unwrap_or(if mode == FileInputMode::Input {
                    FileInputStatusPlacement::Attached
                } else {
                    FileInputStatusPlacement::Detached
                });
                if resolved == FileInputStatusPlacement::Tooltip {
                    assert!(html.contains("File selection status"), "{html}");
                    let description = html
                        .split('<')
                        .find(|tag| {
                            tag.starts_with("span ") && tag.contains("id=\"evidence-status\"")
                        })
                        .expect("tooltip status has a description element");
                    assert!(description.contains(" hidden"), "{html}");
                    assert!(!html.contains("astryx-field-status"), "{html}");
                } else {
                    let variant = if resolved == FileInputStatusPlacement::Attached {
                        "attached"
                    } else {
                        "detached"
                    };
                    assert!(
                        html.contains(&format!("data-variant=\"{variant}\"")),
                        "{html}"
                    );
                    assert!(!html.contains("File selection status"), "{html}");
                }
            }
        }
    }

    #[test]
    fn dropzone_defaults_to_detached_but_keeps_explicit_placements() {
        let legacy = FieldStatusPlacement::default();
        assert!(matches!(
            resolve_status_placement(FileInputMode::Dropzone, legacy, None),
            FileInputStatusPlacement::Detached
        ));
        for placement in [
            FileInputStatusPlacement::Attached,
            FileInputStatusPlacement::Detached,
            FileInputStatusPlacement::Tooltip,
        ] {
            assert!(
                resolve_status_placement(FileInputMode::Dropzone, legacy, Some(placement))
                    == placement
            );
        }
    }
}
