use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::editor_nodes::CodeHeader;
use crate::i18n::use_message;
use crate::icon::global_icon_registry::resolve_icon;
use crate::{ButtonSize, ButtonVariant, Icon, IconButton, IconRequest, IconSize};

#[cfg(target_arch = "wasm32")]
#[path = "code_block_header/copy.rs"]
mod copy;
#[cfg(target_arch = "wasm32")]
#[path = "code_block_header/position.rs"]
mod position;

#[component]
pub(super) fn CodeBlockHeaders(headers: Vec<CodeHeader>) -> Element {
    let id = format!("astryx-rich-text-code-{}", current_scope_id().0);
    #[cfg(target_arch = "wasm32")]
    let mount = position::use_position_headers(id.clone());
    #[cfg(not(target_arch = "wasm32"))]
    let mount = |_: MountedEvent| {};
    rsx! {
        div { id, class: "astryx-rich-text__code-headers", onmounted: mount,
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
    let CodeHeader {
        language,
        label,
        source,
    } = header;
    let language = language.as_deref();
    #[cfg(target_arch = "wasm32")]
    let (copied, copy_code) = copy::use_copy_code(button_id.clone(), source, copied_label.clone());
    #[cfg(not(target_arch = "wasm32"))]
    let (copied, copy_code) = {
        let _ = source;
        (false, use_callback(|_: MouseEvent| {}))
    };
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
                onclick: copy_code,
            }
        }
    }
}
