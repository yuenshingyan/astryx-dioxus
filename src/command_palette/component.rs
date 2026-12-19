use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::command_palette_context::{CommandPaletteState, use_command_palette_provider};
use super::command_palette_list::{CommandPaletteListSurface, DEFAULT_LIST_LABEL};
use super::{CommandPaletteEmpty, CommandPaletteFooter, CommandPaletteInput, CommandPaletteItem};
use crate::hooks::use_announce_rendered_text::use_announce_rendered_text;
use crate::{Dialog, LayoutFooter, SizeValue, SpacingStep};

/// An entry in a local command source. Values are unique within the palette.
#[derive(Clone, PartialEq, Eq)]
pub struct CommandPaletteOption {
    /// Value sent to the selection callback.
    pub value: String,
    /// Text displayed and searched.
    pub label: String,
}

/// A controlled command palette with local, case-insensitive label search.
#[component]
pub fn CommandPalette(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    options: Vec<CommandPaletteOption>,
    on_select: EventHandler<String>,
    #[props(default)] is_inline: bool,
    #[props(default = "Command palette".to_owned())] label: String,
    /// Dialog width in pixels or an open-ended CSS dimension, validated by `Dialog`.
    #[props(default = SizeValue::from(640))]
    width: SizeValue,
    /// Maximum dialog height in pixels or an open-ended CSS dimension.
    #[props(default = SizeValue::from(480))]
    max_height: SizeValue,
    /// Overrides the accessible name of the default input.
    #[props(default)]
    input_label: String,
    /// Replaces the default query field. A `CommandPaletteInput` in this slot reads and writes
    /// the palette query unless its value or change handler is provided explicitly.
    #[props(default)]
    input: Option<Element>,
    /// Shows a pending indicator in the query field while caller-owned options are loading.
    #[props(default)]
    is_busy: bool,
    /// Plain-text fallback for an empty search result when `empty_search_text` is omitted.
    #[props(default = "No results".to_owned())]
    empty_label: String,
    /// Content shown when there is no query and the command source is empty.
    #[props(default)]
    empty_bootstrap_text: Option<Element>,
    /// Content shown when the entered query has no matching commands.
    #[props(default)]
    empty_search_text: Option<Element>,
    /// Replaces the built-in keyboard guidance. Omit this slot to show the default footer.
    #[props(default)]
    footer: Option<Element>,
) -> Element {
    let id = use_hook(|| format!("astryx-command-palette-{}", current_scope_id().0));
    let mut query = use_signal(String::new);
    let mut active = use_signal(|| 0_usize);
    use_effect(use_reactive((&is_open,), move |(open,)| {
        if !open {
            query.set(String::new());
            active.set(0);
        }
    }));
    let current_query = query();
    let needle = current_query.trim().to_lowercase();
    let matches: Vec<_> = options
        .iter()
        .enumerate()
        .filter(|(_, option)| option.label.to_lowercase().contains(&needle))
        .collect();
    let count = matches.len();
    let has_results = count > 0;
    let has_query = !current_query.is_empty();
    let empty_id = format!("{id}-empty");
    // Bootstrap guidance is ordinary content; only a settled search is announced.
    let on_results_mounted = use_announce_rendered_text(
        format!("#{empty_id}"),
        is_open && has_query && !has_results && !is_busy,
        String::new(),
    );
    let index = active().min(count.saturating_sub(1));
    let active_id = matches
        .get(index)
        .map(|(source_index, _)| format!("{id}-{source_index}"));
    let active_value = matches.get(index).map(|(_, option)| option.value.clone());
    let select = use_callback(move |value: String| {
        on_select.call(value);
        if !is_inline {
            on_open_change.call(false);
        }
    });
    let set_query = use_callback(move |text: String| {
        query.set(text);
        active.set(0);
    });
    let handle_key = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() || event.is_composing() || count == 0 {
            return;
        }
        match event.key() {
            Key::ArrowDown => active.set((index + 1) % count),
            Key::ArrowUp => active.set((index + count - 1) % count),
            Key::Enter => {
                if let Some(value) = &active_value {
                    select.call(value.clone());
                }
            }
            // Home and End keep their native caret behavior.
            _ => return,
        }
        event.prevent_default();
    });
    use_command_palette_provider(CommandPaletteState {
        query: current_query,
        set_query,
        handle_key,
        listbox_id: (has_results && is_open).then(|| id.clone()),
        active_option_id: active_id,
        item_ids: Rc::new(
            matches
                .iter()
                .map(|(source_index, option)| {
                    (option.value.clone(), format!("{id}-{source_index}"))
                })
                .collect(),
        ),
        selected_value: None,
        select_item: select,
        is_inline,
        is_busy: is_open && is_busy,
    });
    let input = input.unwrap_or_else(|| rsx! { CommandPaletteInput { label: input_label } });
    let footer = footer.unwrap_or_else(|| rsx! { CommandPaletteFooter {} });
    rsx! {
        Dialog { is_open, on_open_change, is_inline, label, width, max_height, padding: SpacingStep::Zero,
            {input}
            CommandPaletteListSurface { id: id.clone(), label: has_results.then(|| DEFAULT_LIST_LABEL.to_owned()),
                attributes: vec![onmounted(move |event: MountedEvent| on_results_mounted.call(event))],
                "aria-busy": (is_open && is_busy).then_some("true"),
                if has_results {
                    for (source_index, option) in matches {
                        CommandPaletteItem { key: "{option.value}", id: "{id}-{source_index}", value: option.value.clone(),
                            attributes: vec![onmousedown(move |event: MouseEvent| event.prevent_default())],
                            "{option.label}"
                        }
                    }
                } else {
                    CommandPaletteEmpty { id: empty_id,
                        if has_query {
                            {empty_search_text.unwrap_or_else(|| rsx! { "{empty_label}" })}
                        } else {
                            {empty_bootstrap_text.unwrap_or_else(|| rsx! { "Type to search" })}
                        }
                    }
                }
            }
            LayoutFooter { has_divider: true, padding: SpacingStep::Zero, {footer} }
        }
    }
}
