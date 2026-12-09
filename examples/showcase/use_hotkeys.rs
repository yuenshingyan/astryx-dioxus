use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

use astryx_dioxus::{
    Button, Card, CommandPalette, CommandPaletteOption, Dialog, DialogHeader, HStack, Hotkey, Kbd,
    Layout, LayoutContent, SizeValue, SpacingStep, StackCrossAlignment, StackItem, StackItemSize,
    Switch, TextInput, VStack, use_hotkeys,
};

const SEARCH: &str = "/";
const HELP: &str = "?";
const PALETTE: &str = "mod+k";
const CLOSE: &str = "escape";
const PREVIOUS: &str = "alt+up";
const NEXT: &str = "alt+down";
const SEARCH_ID: &str = "hotkeys-search";
const PROJECTS: [&str; 3] = ["Atlas", "Beacon", "Cedar"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShortcutSurface {
    Help,
    Palette,
}

#[component]
pub fn UseHotkeysExamples() -> Element {
    let mut is_shown = use_signal(|| true);
    rsx! {
        section { id: "use-hotkeys-examples",
            h2 { "useHotkeys" }
            Button { id: "hotkeys-toggle-examples",
                label: if is_shown() { "Hide shortcut examples" } else { "Show shortcut examples" },
                "aria-expanded": is_shown().to_string(),
                "aria-controls": "hotkeys-examples-body",
                onclick: move |_| is_shown.toggle(),
            }
            div { id: "hotkeys-examples-body",
                if is_shown() { ShortcutExamples {} }
            }
        }
    }
}

#[component]
fn ShortcutExamples() -> Element {
    let mut query = use_signal(String::new);
    let mut has_shortcuts = use_signal(|| true);
    let mut surface = use_signal(|| None);
    let mut project = use_signal(|| 0_usize);
    let project_index = project();
    let project_name = PROJECTS[project_index];
    let is_help_open = surface() == Some(ShortcutSurface::Help);
    let is_palette_open = surface() == Some(ShortcutSurface::Palette);
    let has_overlay = surface().is_some();
    let has_single_key_shortcuts = has_shortcuts();

    let show_help = move || {
        let mut surface = surface;
        surface.set(Some(ShortcutSurface::Help));
    };
    let show_palette = move || {
        let mut surface = surface;
        surface.set(Some(ShortcutSurface::Palette));
    };
    let go_to = move |index| {
        let mut project = project;
        project.set(index);
    };

    let mut search = Hotkey::new(SEARCH, |_| focus_search());
    let mut help = Hotkey::new(HELP, move |_| show_help());
    search.is_disabled = !has_single_key_shortcuts || has_overlay;
    help.is_disabled = search.is_disabled;
    let mut palette = Hotkey::new(PALETTE, move |_| show_palette());
    palette.is_disabled = has_overlay;
    let mut close = Hotkey::new(CLOSE, move |_| {
        let mut surface = surface;
        surface.set(None);
    });
    // The modal owns Escape even when focus is on an editor inside it.
    close.allow_in_inputs = true;
    close.is_disabled = !is_help_open;
    let mut previous = Hotkey::new(PREVIOUS, move |_| {
        go_to((project_index + PROJECTS.len() - 1) % PROJECTS.len());
    });
    let mut next = Hotkey::new(NEXT, move |_| go_to((project_index + 1) % PROJECTS.len()));
    previous.is_disabled = has_overlay;
    next.is_disabled = has_overlay;
    use_hotkeys([search, help, palette, close, previous, next]);

    rsx! {
        h3 { "useHotkeys — Search and Help Shortcuts" }
        Card { width: SizeValue::from(480), padding: SpacingStep::Four,
            VStack { gap: SpacingStep::Three,
                HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                    StackItem { size: StackItemSize::Fill,
                        TextInput { id: SEARCH_ID.to_owned(), label: "Search", is_label_hidden: true,
                            placeholder: "Search projects", value: query(),
                            on_change: move |value| query.set(value),
                        }
                    }
                    Button { id: "hotkeys-open-help", label: "Shortcuts", onclick: move |_| show_help() }
                }
                Switch { id: "hotkeys-single-keys", label: "Single-key shortcuts",
                    value: has_single_key_shortcuts, on_change: move |value| has_shortcuts.set(value),
                }
            }
        }
        Dialog { id: "hotkeys-help", is_open: is_help_open, labelled_by: "hotkeys-help-title",
            on_open_change: move |_| surface.set(None),
            Layout {
                header: rsx! {
                    DialogHeader { title: rsx! { "Keyboard shortcuts" }, title_id: "hotkeys-help-title",
                        on_open_change: move |_| surface.set(None),
                    }
                },
                content: rsx! {
                    LayoutContent {
                        VStack { gap: SpacingStep::Two,
                            HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                                Kbd { keys: SEARCH.to_owned() } span { "Focus search" }
                            }
                            HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                                Kbd { keys: HELP.to_owned() } span { "Show this help" }
                            }
                            HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                                Kbd { keys: CLOSE.to_owned() } span { "Close this help" }
                            }
                        }
                    }
                },
            }
        }
        h3 { "Command Palette and Project Navigation" }
        HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
            Button { id: "hotkeys-open-palette", label: "Open command palette", onclick: move |_| show_palette() }
            Kbd { id: "hotkeys-mod-display", keys: PALETTE.to_owned() }
        }
        p { "Switch projects globally with " Kbd { keys: PREVIOUS.to_owned() } " or " Kbd { keys: NEXT.to_owned() } "." }
        Button { label: "Previous project", onclick: move |_| go_to((project_index + PROJECTS.len() - 1) % PROJECTS.len()) }
        Button { label: "Next project", onclick: move |_| go_to((project_index + 1) % PROJECTS.len()) }
        p { id: "hotkeys-project", role: "status", "Project: {project_name}" }
        CommandPalette { label: "Project command palette", is_open: is_palette_open,
            on_open_change: move |_| surface.set(None),
            options: PROJECTS.iter().enumerate().map(|(index, label)| CommandPaletteOption {
                value: index.to_string(), label: (*label).to_owned(),
            }).collect(),
            on_select: move |value: String| {
                if let Ok(index) = value.parse::<usize>() && index < PROJECTS.len() {
                    project.set(index);
                }
            },
        }
    }
}

fn focus_search() {
    #[cfg(target_arch = "wasm32")]
    if let Some(input) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.get_element_by_id(SEARCH_ID))
        .and_then(|input| input.dyn_into::<HtmlElement>().ok())
    {
        let _ = input.focus();
    }
}
