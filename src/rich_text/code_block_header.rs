use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::editor_nodes::CodeHeader;
use crate::hooks::use_announce::ANNOUNCE_CONTROLLER;
use crate::i18n::use_message;
use crate::icon::global_icon_registry::resolve_icon;
use crate::{ButtonSize, ButtonVariant, Icon, IconButton, IconRequest, IconSize};

#[component]
pub(super) fn CodeBlockHeaders(headers: Vec<CodeHeader>) -> Element {
    let id = format!("astryx-rich-text-code-{}", current_scope_id().0);
    let mount_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { id, class: "astryx-rich-text__code-headers",
            onmounted: move |_| {
                let eval = document::eval(include_str!("position_code_headers.js"));
                if eval.send(&mount_id).is_ok() {
                    controller.set(Some(eval));
                }
            },
            for (index, header) in headers.into_iter().enumerate() {
                CodeBlockHeader { key: "{index}", index, header }
            }
        }
    }
}

#[component]
fn CodeBlockHeader(index: usize, header: CodeHeader) -> Element {
    let copy_label = use_message("@astryx.codeBlock.copyCode", "Copy code");
    let copied_label = use_message("@astryx.codeBlock.copied", "Copied");
    let button_id = format!("astryx-rich-text-copy-{}", current_scope_id().0);
    let mut reset = use_signal(|| None::<(u64, document::Eval)>);
    use_drop(move || {
        if let Some((_, eval)) = *reset.peek() {
            let _ = eval.send(());
        }
    });
    let CodeHeader {
        language,
        label,
        source,
    } = header;
    let language = language.as_deref();
    let copied = reset.read().is_some();
    let glyph = resolve_icon(
        if copied { "check" } else { "copy" },
        IconRequest {
            size: IconSize::Small,
            variant: None,
        },
        rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                stroke_linecap: "round", stroke_linejoin: "round",
                if copied {
                    path { d: "M5 13l4 4L19 7" }
                } else {
                    path { d: "M8 4v12a2 2 0 002 2h8a2 2 0 002-2V7.242a2 2 0 00-.602-1.43L16.083 2.57A2 2 0 0014.685 2H10a2 2 0 00-2 2z" }
                    path { d: "M16 18v2a2 2 0 01-2 2H6a2 2 0 01-2-2V9a2 2 0 012-2h2" }
                }
            }
        },
    );
    rsx! {
        div { class: "astryx-rich-text__code-header", "data-richtext-code-header": index.to_string(),
            "data-language": language,
            if let Some(label) = label {
                span { class: "astryx-rich-text__language", "{label}" }
            }
            IconButton { variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                id: button_id.clone(), class: "astryx-rich-text__copy",
                style: "color:var(--color-syntax-comment, var(--color-text-secondary));",
                label: if copied { copied_label.clone() } else { copy_label.clone() },
                tooltip: copy_label,
                icon: rsx! { Icon { size: IconSize::Small, icon: glyph } },
                onclick: move |_| {
                    let write = document::eval(include_str!("copy_stored_code.js"));
                    if write.send(&source).is_err() { return; }
                    let announcement = (button_id.clone(), copied_label.clone());
                    spawn(async move {
                        if !write.join::<bool>().await.unwrap_or(false) { return; }
                        let generation = reset.peek().map_or(0, |(generation, previous)| {
                            let _ = previous.send(());
                            generation.wrapping_add(1)
                        });
                        let timer = document::eval(&format!("{ANNOUNCE_CONTROLLER}\n{}", include_str!("reset_copy_feedback.js")));
                        if timer.send(announcement).is_err() { return; }
                        reset.set(Some((generation, timer)));
                        if timer.join::<bool>().await.unwrap_or(false)
                            && reset.peek().is_some_and(|(current, _)| current == generation)
                        {
                            reset.set(None);
                        }
                    });
                },
            }
        }
    }
}
