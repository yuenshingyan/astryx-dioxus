use dioxus::prelude::*;

use astryx_dioxus::{
    CommandPaletteItem, CommandPaletteItemRenderProps, CommandPaletteList,
    CommandPaletteWithOptions, Dialog, Kbd, Text, TextType, TypeaheadOption, create_static_source,
};

#[component]
pub(super) fn CommandPaletteItemExamples() -> Element {
    let mut picked = use_signal(String::new);
    let on_select = EventHandler::new(move |value| picked.set(value));
    rsx! {
        section { id: "command-palette-item-examples", "data-astryx-theme": "neutral",
            h2 { "CommandPaletteItem" }
            p { "Standalone pointer examples. Keyboard navigation is owned by the parent palette." }
            section { id: "command-palette-item-basic", "aria-labelledby": "command-palette-item-basic-title",
                h3 { id: "command-palette-item-basic-title", "CommandPaletteItem — Basic" }
                CommandPaletteList { style: "max-width:360px",
                    CommandPaletteItem { value: "new-file", on_select, "New File" }
                    CommandPaletteItem { value: "open-recent", on_select, is_highlighted: true, "Open Recent" }
                    CommandPaletteItem { value: "save-all", on_select, "Save All" }
                    CommandPaletteItem { value: "publish", on_select, is_disabled: true, "Publish (disabled)" }
                }
            }
            h3 { "Standalone shortcut rows" }
            CommandPaletteList { style: "max-width:360px",
                for (value, label, keys) in [
                    ("save", "Save File", "mod+s"),
                    ("find", "Find in Files", "mod+shift+f"),
                    ("palette", "Command Palette", "mod+shift+p"),
                    ("terminal", "Toggle Terminal", "ctrl+`"),
                    ("sidebar", "Toggle Sidebar", "mod+b"),
                ] {
                    CommandPaletteItem { key: "{value}", value, on_select, is_selected: picked() == value,
                        span { style: "flex:1", "{label}" }
                        Kbd { keys }
                    }
                }
            }
            p { id: "command-palette-item-picked", "{picked}" }
            InlineShowcase {}
            InteractionProbe {}
            PickerProbe {}
            InlineScrollProbe {}
        }
    }
}

#[component]
fn InteractionProbe() -> Element {
    let mut is_highlighted = use_signal(|| false);
    let mut should_cancel = use_signal(|| false);
    let mut is_disabled = use_signal(|| false);
    let mut events = use_signal(Vec::<String>::new);
    let mut mounts = use_signal(|| 0);
    rsx! {
        section { id: "command-palette-item-probe",
            h3 { "Item interaction verification" }
            button { id: "command-item-toggle-highlight", onclick: move |_| is_highlighted.toggle(), "Toggle highlight" }
            button { id: "command-item-toggle-cancel", onclick: move |_| should_cancel.toggle(), "Toggle cancellation" }
            button { id: "command-item-toggle-disabled", onclick: move |_| is_disabled.toggle(), "Toggle disabled" }
            div { id: "command-item-scroll-host", style: "height:96px;overflow:auto",
                div { style: "height:240px" }
                CommandPaletteItem { id: "command-item-probe-row", value: "probe", tabindex: 0,
                    is_highlighted: is_highlighted(), is_selected: false, is_disabled: is_disabled(),
                    onclick: move |event: MouseEvent| { events.write().push("click".to_owned()); if should_cancel() { event.prevent_default(); } },
                    on_select: move |value| events.write().push(format!("select:{value}")),
                    attributes: vec![onmounted(move |_: MountedEvent| mounts += 1)],
                    "Probe command"
                }
                div { style: "height:240px" }
            }
            output { id: "command-item-probe-events", hidden: true, "{events():?}" }
            output { id: "command-item-probe-mounts", "{mounts()}" }
        }
    }
}

#[component]
fn InlineScrollProbe() -> Element {
    let mut is_highlighted = use_signal(|| true);
    rsx! {
        section { id: "command-item-inline-scroll-probe",
            button { id: "command-item-inline-toggle", onclick: move |_| is_highlighted.toggle(), "Toggle inline highlight" }
            Dialog { is_open: true, is_inline: true, on_open_change: |_| {}, label: "Inline scroll probe",
                div { id: "command-item-inline-scroll-host", style: "height:96px;overflow:auto",
                    div { style: "height:240px" }
                    CommandPaletteItem { id: "command-item-inline-row", value: "inline-probe", is_highlighted: is_highlighted(), "Inline command" }
                    div { style: "height:240px" }
                }
            }
        }
    }
}

#[component]
fn PickerProbe() -> Element {
    let mut is_open = use_signal(|| true);
    let mut value = use_signal(|| "beta".to_owned());
    let mut requested = use_signal(String::new);
    let mut closes = use_signal(|| 0);
    let source = use_hook(|| {
        create_static_source(
            [
                ("alpha", "Alpha command", false),
                ("disabled", "Unavailable command", true),
                ("beta", "Beta command", false),
                ("gamma", "Gamma command", false),
            ]
            .into_iter()
            .map(|(id, label, is_disabled)| TypeaheadOption {
                id: id.to_owned(),
                label: label.to_owned(),
                is_disabled,
                description: None,
                group: None,
                element: None,
            })
            .collect(),
        )
        .try_into_search_source()
    });
    rsx! {
        section { id: "command-palette-item-picker",
            h3 { "Controlled picker verification" }
            button { id: "command-item-picker-open", onclick: move |_| is_open.set(true), "Reopen picker" }
            button { id: "command-item-picker-commit", onclick: move |_| value.set(requested()), "Commit requested value" }
            output { id: "command-item-picker-value", "{value()}" }
            output { id: "command-item-picker-requested", "{requested()}" }
            output { id: "command-item-picker-closes", "{closes()}" }
            match source {
                Ok(source) => rsx! {
                    CommandPaletteWithOptions { is_open: is_open(), is_inline: true, search_source: source, value: value(),
                        on_value_change: move |next| requested.set(next),
                        on_open_change: move |next| { closes += 1; is_open.set(next); },
                    }
                },
                Err(err) => rsx! { p { role: "alert", "{err}" } },
            }
        }
    }
}

#[component]
fn InlineShowcase() -> Element {
    let source = use_hook(|| {
        create_static_source(
            [
                ("save", "Save File"),
                ("find", "Find in Files"),
                ("palette", "Command Palette"),
                ("terminal", "Toggle Terminal"),
                ("sidebar", "Toggle Sidebar"),
            ]
            .into_iter()
            .map(|(id, label)| TypeaheadOption {
                id: id.to_owned(),
                label: label.to_owned(),
                description: None,
                group: None,
                is_disabled: false,
                element: None,
            })
            .collect(),
        )
        .try_into_search_source()
    });
    match source {
        Ok(source) => rsx! {
            section { id: "command-palette-item-inline",
                h3 { "CommandPaletteItem" }
                CommandPaletteWithOptions { is_open: true, is_inline: true, on_open_change: |_| {},
                    search_source: source,
                    render_item: move |props: CommandPaletteItemRenderProps| {
                        let keys = match props.item.id.as_str() {
                            "save" => "mod+s", "find" => "mod+shift+f", "palette" => "mod+shift+p",
                            "terminal" => "ctrl+`", "sidebar" => "mod+b", _ => "",
                        };
                        rsx! {
                            Text { text_type: TextType::BODY, style: "flex-grow:1", "{props.item.label}" }
                            if !keys.is_empty() { Kbd { keys } }
                        }
                    }
                }
            }
        },
        Err(err) => rsx! { p { role: "alert", "{err}" } },
    }
}
