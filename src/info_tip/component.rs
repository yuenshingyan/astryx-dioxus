use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::tooltip::use_tooltip::tooltip_element;
use crate::{Icon, IconSize};

#[cfg(target_arch = "wasm32")]
mod browser;

const DEFAULT_LABEL: &str = "More information";

/// Icon size for the help trigger.
pub type InfoTipSize = IconSize;

/// Reveals noninteractive help on hover or focus, and pins it on activation.
#[component]
pub fn InfoTip(
    /// Short, noninteractive help text.
    content: String,
    /// Accessible name of the trigger. A blank or omitted name uses the localized
    /// `@astryx.infoTip.label` message, or “More information” if it is missing or blank.
    #[props(default)]
    label: String,
    #[props(default = IconSize::Small)] size: InfoTipSize,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let localized_label = use_message("@astryx.infoTip.label", DEFAULT_LABEL);
    let label = if label.trim().is_empty() {
        if localized_label.trim().is_empty() {
            DEFAULT_LABEL.to_owned()
        } else {
            localized_label
        }
    } else {
        label
    };
    let id = use_hook(|| format!("astryx-info-tip-{}", current_scope_id().0));
    #[cfg(target_arch = "wasm32")]
    let (mount, toggle) = browser::use_info_tip(&id, &content);
    let attributes = attributes
        .into_iter()
        .filter(|attr| attr.name.starts_with("data-") && attr.name != "data-astryx-info-tip-id")
        .collect::<Vec<_>>();
    rsx! {
        button {
            r#type: "button", class: "astryx-info-tip {class}", style,
            "data-astryx-info-tip-id": id.clone(), "aria-label": label,
            "aria-describedby": (!content.trim().is_empty()).then(|| format!("{id}-tooltip")),
            "aria-expanded": "false",
            onmounted: move |event| {
                #[cfg(target_arch = "wasm32")]
                mount.call(event.clone());
                if let Some(handler) = onmounted { handler.call(event); }
            },
            onclick: move |event| {
                event.stop_propagation();
                event.prevent_default();
                #[cfg(target_arch = "wasm32")]
                toggle.call(());
            },
            ..attributes,
            Icon { size, icon: rsx! {
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
                    circle { cx: "12", cy: "12", r: "9" }
                    path { d: "M12 11v5m0-8h.01" }
                }
            } }
        }
        {tooltip_element(&id, (!content.trim().is_empty()).then_some(content.as_str()))}
    }
}
