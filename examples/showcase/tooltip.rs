use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Center, HStack, LayerPlacement, PopoverAlignment, SpacingStep, Text,
    Tooltip, TooltipProps, TooltipRenderOptions,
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
            TooltipDisabledHook {}
            TooltipToggleTrigger {}
            TooltipControlledHook {}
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
fn TooltipDisabledHook() -> Element {
    let mut options = TooltipProps::options();
    options.is_enabled = false;
    let tooltip = TooltipProps::use_tooltip(options);
    let show_tooltip = tooltip.clone();
    rsx! {
        div { id: "tooltip-hook-disabled-example",
            h3 { "Tooltip — Disabled hook" }
            button { id: tooltip.trigger_id.clone(), r#type: "button", "Disabled hook trigger" }
            {tooltip.render_tooltip(rsx! { "Disabled hook help" })}
            Button { id: "tooltip-hook-disabled-show", label: "Show disabled help", onclick: move |_| show_tooltip.show() }
        }
    }
}

/// Custom compact-control pattern, not an information-icon replacement for InfoTip.
#[component]
fn TooltipToggleTrigger() -> Element {
    let mut is_expanded = use_signal(|| false);
    let mut options = TooltipProps::options();
    options.focus_trigger = TooltipProps::FOCUS_NEVER;
    options.on_open_change = Some(EventHandler::new(move |is_open: bool| {
        if !is_open {
            is_expanded.set(false);
        }
    }));
    let tooltip = TooltipProps::use_tooltip(options);
    let toggle = tooltip.clone();
    rsx! {
        div { id: "tooltip-toggle-example",
            h3 { "Tooltip — Custom toggle" }
            p { id: "tooltip-toggle-existing", "Optional keyboard shortcut" }
            button {
                id: tooltip.trigger_id.clone(),
                r#type: "button",
                "aria-label": "Toggle shortcut hint",
                "aria-describedby": format!("tooltip-toggle-existing {}", tooltip.described_by),
                "aria-controls": tooltip.described_by.clone(),
                "aria-expanded": is_expanded().to_string(),
                onclick: move |_| {
                    if is_expanded() {
                        toggle.hide();
                        is_expanded.set(false);
                    } else {
                        toggle.show();
                        is_expanded.set(true);
                    }
                },
                "Shortcut"
            }
            {tooltip.render_tooltip_with_options(
                rsx! { "Shift+S saves your changes" },
                TooltipRenderOptions {
                    placement: Some(LayerPlacement::Below),
                    alignment: Some(PopoverAlignment::Start),
                },
            )}
            button { id: "tooltip-toggle-next", r#type: "button", "Next control" }
        }
    }
}

#[component]
fn TooltipControlledHook() -> Element {
    let mut is_open = use_signal(|| false);
    let mut requests = use_signal(Vec::<bool>::new);
    let mut options = TooltipProps::options();
    options.is_open = Some(is_open());
    options.focus_trigger = TooltipProps::FOCUS_NEVER;
    options.on_open_change = Some(EventHandler::new(move |next| requests.write().push(next)));
    let tooltip = TooltipProps::use_tooltip(options);
    let show = tooltip.clone();
    let hide = tooltip.clone();
    rsx! {
        div { id: "tooltip-controlled-hook-example",
            h3 { "Tooltip — Controlled hook" }
            button { id: tooltip.trigger_id.clone(), r#type: "button", "Controlled hook trigger" }
            {tooltip.render_tooltip(rsx! { "Controlled hook help" })}
            button { id: "tooltip-controlled-hook-show", r#type: "button", onclick: move |_| show.show(), "Request show" }
            button { id: "tooltip-controlled-hook-hide", r#type: "button", onclick: move |_| hide.hide(), "Request hide" }
            button { id: "tooltip-controlled-hook-open", r#type: "button", onclick: move |_| is_open.set(true), "Commit open" }
            button { id: "tooltip-controlled-hook-close", r#type: "button", onclick: move |_| is_open.set(false), "Commit closed" }
            output { id: "tooltip-controlled-hook-requests", {format!("{:?}", requests())} }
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
