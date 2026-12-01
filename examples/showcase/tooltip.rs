use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Center, HStack, LayerPlacement, PopoverAlignment, SpacingStep, Text,
    Tooltip, TooltipProps,
};

#[component]
pub(super) fn TooltipExamples() -> Element {
    rsx! {
        section { id: "tooltip-examples",
            h2 { "Tooltip" }
            TooltipShowcase {}
            TooltipActionBarTooltips {}
            TooltipHookUsage {}
            TooltipInlineTextTooltips {}
            TooltipInteractionOptions {}
        }
    }
}

#[component]
fn TooltipShowcase() -> Element {
    TooltipProps::wrap(
        TooltipProps::options(),
        rsx! { "This is a helpful tooltip" },
        rsx! { Button { id: "tooltip-showcase-trigger", label: "Hover me" } },
    )
}

#[component]
fn TooltipActionBarTooltips() -> Element {
    rsx! {
        div {
            h3 { "Tooltip — Action Bar" }
            Center {
                HStack { gap: SpacingStep::Four,
                    {TooltipProps::wrap(TooltipProps::options(), rsx! { "Save your changes" }, rsx! { Button { label: "Save" } })}
                    {TooltipProps::wrap(TooltipProps::options(), rsx! { "Discard changes" }, rsx! { Button { label: "Cancel" } })}
                    {TooltipProps::wrap(TooltipProps::options(), rsx! { "Delete permanently" }, rsx! { Button { label: "Delete", variant: ButtonVariant::Destructive } })}
                }
            }
        }
    }
}

#[component]
fn TooltipHookUsage() -> Element {
    let mut options = TooltipProps::options();
    options.delay = 100;
    let tooltip = TooltipProps::use_tooltip(options);
    let show_tooltip = tooltip.clone();
    let hide_tooltip = tooltip.clone();
    rsx! {
        div {
            h3 { "Tooltip — Hook Usage" }
            Center {
                HStack { gap: SpacingStep::Four,
                    Button { id: tooltip.trigger_id.clone(), label: "Using hook directly" }
                    {tooltip.render_tooltip(rsx! { "Tooltip via hook" })}
                    Button { id: "tooltip-hook-show", label: "Show help", onclick: move |_| show_tooltip.show() }
                    Button { id: "tooltip-hook-hide", label: "Hide help", onclick: move |_| hide_tooltip.hide() }
                }
            }
        }
    }
}

#[component]
fn TooltipInlineTextTooltips() -> Element {
    rsx! {
        div {
            h3 { "Tooltip — Inline Text" }
            Text {
                "Learn more about our "
                Tooltip { text: "privacy policy", content: "Your data is encrypted and never shared" }
                " and "
                Tooltip { text: "terms of service", content: "Standard 30-day agreement" }
                "."
            }
        }
    }
}

#[component]
fn TooltipInteractionOptions() -> Element {
    let mut is_open = use_signal(|| false);
    let mut last_request = use_signal(|| "No visibility request");
    let mut controlled = TooltipProps::options();
    controlled.is_open = Some(is_open());
    controlled.on_open_change = Some(EventHandler::new(move |next: bool| {
        last_request.set(if next {
            "Open requested or shown"
        } else {
            "Close requested or hidden"
        });
    }));
    let mut tap = TooltipProps::options();
    tap.touch_trigger = TooltipProps::TOUCH_TAP;
    tap.has_hover_indication = Some(true);
    let mut none = TooltipProps::options();
    none.touch_trigger = TooltipProps::TOUCH_NONE;
    none.focus_trigger = TooltipProps::FOCUS_NEVER;
    let mut logical = TooltipProps::options();
    logical.placement = LayerPlacement::Start;
    logical.alignment = PopoverAlignment::End;
    rsx! {
        details { id: "tooltip-options",
            summary { "Tooltip interaction options" }
            HStack { gap: SpacingStep::Four,
                {TooltipProps::wrap(controlled, rsx! { strong { "Controlled help" } }, rsx! {
                    button { id: "tooltip-controlled-trigger", r#type: "button", "Controlled trigger" }
                })}
                button { id: "tooltip-controlled-open", r#type: "button", onclick: move |_| is_open.set(true), "Set open" }
                button { id: "tooltip-controlled-close", r#type: "button", onclick: move |_| is_open.set(false), "Set closed" }
                output { id: "tooltip-controlled-request", "{last_request}" }
            }
            HStack { gap: SpacingStep::Four,
                {TooltipProps::wrap(TooltipProps::options(), rsx! { "Select a document first" }, rsx! {
                    button { id: "tooltip-disabled-control", r#type: "button", "aria-disabled": "true", "Archive" }
                })}
                {TooltipProps::wrap(tap, rsx! { "Tap again to hide this hint" }, rsx! {
                    button { id: "tooltip-tap-trigger", r#type: "button", "Reveal hint" }
                })}
                {TooltipProps::inline(none, rsx! { "Available on hover only" }, "Hover only".to_owned())}
            }
            div { dir: "rtl", style: "text-align:center",
                {TooltipProps::wrap(logical, rsx! { "Place on logical start" }, rsx! {
                    button { id: "tooltip-logical-trigger", r#type: "button", "Logical placement" }
                })}
            }
        }
    }
}
