use dioxus::prelude::*;

/// A command option for a command palette list or group.
///
/// In a palette, the query field owns focus: arrows move its active descendant and Enter
/// reports selection through the parent callback. A standalone item has no keyboard model or
/// built-in tab stop.
#[component]
pub fn CommandPaletteItem(
    /// Item identifier reported on selection. Keep it unique within the result list.
    value: String,
    /// Non-interactive label, icon, description, or shortcut. Never nest buttons, links, or
    /// other controls: option semantics make descendants presentational.
    children: Element,
    /// Receives the item value on pointer activation, not on palette keyboard selection.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Runs before selection and may cancel it.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Marks the active result, independently of the chosen value. Defaults to `false`.
    #[props(default)]
    is_highlighted: bool,
    /// Marks the chosen value in picker mode, independently of highlight. Defaults to `false`.
    #[props(default)]
    is_selected: bool,
    /// Suppresses pointer activation. Defaults to `false`.
    #[props(default)]
    is_disabled: bool,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline root declarations.
    #[props(default)]
    style: Option<String>,
    /// Native attributes on the option, including mount and pointer events.
    #[props(extends = div, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| {
            !matches!(
                attr.name,
                "role"
                    | "aria-selected"
                    | "aria-disabled"
                    | "data-value"
                    | "data-highlighted"
                    | "data-selected"
                    | "data-disabled"
                    | "onclick"
            )
        })
        .collect();
    let activate = (!is_disabled).then(|| {
        EventHandler::new({
            let value = value.clone();
            move |event: MouseEvent| {
                if let Some(handler) = onclick {
                    handler.call(event.clone());
                }
                if event.default_action_enabled()
                    && let Some(handler) = on_select
                {
                    handler.call(value.clone());
                }
            }
        })
    });
    let mut attributes = attributes;
    if let Some(activate) = activate {
        attributes.push(dioxus::html::onclick(move |event| activate.call(event)));
    }
    rsx! {
        div { class: "astryx-command-palette-item {class}", style, role: "option",
            "aria-selected": if is_selected { "true" } else { "false" }, "aria-disabled": is_disabled.then_some("true"),
            "data-value": value,
            "data-highlighted": is_highlighted.then_some("highlighted"),
            "data-selected": is_selected.then_some("selected"), "data-disabled": is_disabled.then_some("disabled"),
            ..attributes, {children}
        }
    }
}
