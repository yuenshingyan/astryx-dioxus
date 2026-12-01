use astryx_dioxus::{
    MenuPressElement, UseListFocusOptions, UseMenuPressOptions, is_menu_press_activation,
    use_list_focus, use_menu_press,
};
use dioxus::prelude::*;

#[component]
pub(super) fn UseMenuPressExamples() -> Element {
    rsx! {
        section { id: "use-menu-press-examples",
            h2 { "useMenuPress" }
            CustomMenu {}
            CustomListbox {}
        }
    }
}

#[component]
fn CustomMenu() -> Element {
    const ROWS: &str = "[role=menuitem]:not(:disabled)";
    let mut is_open = use_signal(|| false);
    let mut action = use_signal(|| "No action yet");
    let mut should_focus_first = use_signal(|| false);
    let focus = use_list_focus(UseListFocusOptions {
        item_selector: ROWS.into(),
        ..UseListFocusOptions::default()
    });
    let navigation = focus.clone();
    use_effect(move || {
        if is_open() && should_focus_first() {
            navigation.focus_first();
            should_focus_first.set(false);
        }
    });

    let mut options = UseMenuPressOptions::new(ROWS);
    options.on_trigger_press = Some(use_callback(move |_| {
        let opens = !is_open();
        is_open.set(opens);
        opens
    }));
    options.on_dismiss = Some(use_callback(move |()| is_open.set(false)));
    let press = use_menu_press(options);
    let trigger_press = press.clone();
    let escape_press = press.clone();

    rsx! {
        h3 { "Custom menu" }
        style { "#press-demo-menu [role=menuitem]:focus {{ background-color: var(--color-overlay-hover); }}" }
        button { id: "press-demo-trigger", r#type: "button", aria_haspopup: "menu",
            aria_controls: "press-demo-menu", aria_expanded: is_open().to_string(),
            onclick: move |_| {
                if trigger_press.is_trigger_click_from_press() { return; }
                trigger_press.cancel();
                should_focus_first.set(!is_open());
                is_open.toggle();
            },
            ..press.trigger_props(),
            "Document actions"
        }
        div { id: "press-demo-menu", role: "menu", tabindex: -1,
            aria_labelledby: "press-demo-trigger", hidden: !is_open(),
            style: "touch-action: pinch-zoom",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    escape_press.cancel();
                    is_open.set(false);
                    return;
                }
                focus.handle_key_down.call(event);
            },
            ..press.menu_props(),
            div { role: "none", onmounted: focus.list_ref,
                button { role: "menuitem", r#type: "button", tabindex: -1,
                    onclick: move |_| {
                        action.set(if is_menu_press_activation() { "Renamed by press" } else { "Renamed" });
                        is_open.set(false);
                    }, "Rename"
                }
                div { role: "separator" }
                button { role: "menuitem", r#type: "button", tabindex: -1, disabled: true, "Archive" }
                button { role: "menuitem", r#type: "button", tabindex: -1,
                    onclick: move |_| { action.set("Exported"); is_open.set(false); }, "Export"
                }
            }
        }
        p { role: "status", "{action}" }
    }
}

#[component]
fn CustomListbox() -> Element {
    const LABELS: [&str; 6] = ["Oak", "Elm", "Ash", "Pine", "Maple", "Birch"];
    let mut is_open = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    let mut selection = use_signal(|| 0);
    let mut options = UseMenuPressOptions::new("[role=option]");
    options.on_highlight = Some(use_callback(move |row: Option<MenuPressElement>| {
        active.set(
            row.and_then(|row| row.id())
                .and_then(|id| id.strip_prefix("press-demo-option-")?.parse::<usize>().ok()),
        );
    }));
    options.on_dismiss = Some(use_callback(move |()| {
        active.set(None);
        is_open.set(false);
    }));
    // The trigger is click-opened to demonstrate using the menu bindings alone.
    let press = use_menu_press(options);
    let key_press = press.clone();
    let click_press = press.clone();
    let active_id = if is_open() {
        active().map(|index| format!("press-demo-option-{index}"))
    } else {
        None
    };

    rsx! {
        h3 { "Custom listbox" }
        button { r#type: "button", role: "combobox", aria_label: "Tree species",
            aria_controls: "press-demo-listbox", aria_expanded: is_open().to_string(),
            aria_activedescendant: active_id,
            onclick: move |_| {
                click_press.cancel();
                active.set((!is_open()).then(|| selection()));
                is_open.toggle();
            },
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key();
                match key {
                    Key::ArrowDown | Key::ArrowUp => {
                        let index = active().unwrap_or_else(|| selection());
                        let count = LABELS.len();
                        let step = if key == Key::ArrowDown { 1 } else { count - 1 };
                        active.set(Some(if is_open() { (index + step) % count } else { index }));
                        is_open.set(true);
                    }
                    Key::Enter | Key::Character(_) if is_open() && (key == Key::Enter || key == Key::Character(" ".into())) => {
                        if let Some(index) = active() { selection.set(index); }
                        key_press.cancel();
                        is_open.set(false);
                    }
                    Key::Escape if is_open() => {
                        key_press.cancel();
                        is_open.set(false);
                    }
                    _ => return,
                }
                event.prevent_default();
            },
            {LABELS[selection()]}
        }
        div { id: "press-demo-listbox", role: "listbox", aria_label: "Tree species", hidden: !is_open(),
            style: "max-height: 7rem; overflow-y: auto; touch-action: pan-y pinch-zoom; overscroll-behavior: contain",
            ..press.menu_props(),
            for (index, label) in LABELS.into_iter().enumerate() {
                div { id: "press-demo-option-{index}", role: "option", aria_selected: (selection() == index).to_string(),
                    style: if active() == Some(index) { "padding: .5rem; background: var(--color-overlay-hover)" } else { "padding: .5rem" },
                    onclick: move |_| { selection.set(index); is_open.set(false); },
                    "{label}"
                }
            }
        }
    }
}
