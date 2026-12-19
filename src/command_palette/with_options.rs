use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::command_palette_context::{CommandPaletteState, use_command_palette_provider};
use super::command_palette_list::{CommandPaletteListSurface, DEFAULT_LIST_LABEL};
use super::{
    CommandPaletteEmpty, CommandPaletteFooter, CommandPaletteGroup, CommandPaletteInput,
    CommandPaletteItem,
};
use crate::hooks::use_announce::use_announce;
use crate::hooks::use_announce_rendered_text::use_announce_rendered_text_on_occasion;
use crate::typeahead::{SearchPhase, is_ecmascript_whitespace, use_search_state};
use crate::{
    CheckIndicator, CheckIndicatorState, Dialog, LayoutFooter, LayoutHeader, SizeValue,
    SpacingStep, StaticTypeaheadSource, TypeaheadOption, TypeaheadSearchSource,
    create_static_source,
};

/// Option content and its persistent selection, independently of keyboard highlight.
pub struct CommandPaletteItemRenderProps {
    /// Source entry, including its group and optional metadata.
    pub item: TypeaheadOption,
    /// Whether the controlled picker value identifies this entry.
    pub is_selected: bool,
}

/// A source-backed command launcher or controlled single-value picker.
///
/// This additive API leaves the flat `CommandPalette` API unchanged. Retain the
/// source across renders. Caller-owned pending sources use the existing
/// Typeahead request engine; obsolete requests are cancelled on close,
/// replacement and owner removal. Option children must be non-interactive.
#[component]
pub fn CommandPaletteWithOptions(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    search_source: TypeaheadSearchSource,
    /// Omit for a launcher; supply a value (including an empty value) for a picker.
    #[props(default)]
    value: Option<String>,
    /// Reports activation without committing a controlled picker value.
    #[props(default)]
    on_value_change: Option<EventHandler<String>>,
    #[props(default)] is_inline: bool,
    #[props(default = "Command palette".to_owned())] label: String,
    #[props(default = SizeValue::from(640), into)] width: SizeValue,
    #[props(default = SizeValue::from(480), into)] max_height: SizeValue,
    /// Replacement input; a CommandPaletteInput inherits the current context.
    #[props(default)]
    input: Option<Element>,
    #[props(default)] footer: Option<Element>,
    /// Replaces option content, not its owned role, interaction or state.
    #[props(default)]
    render_item: Option<Callback<CommandPaletteItemRenderProps, Element>>,
    #[props(default)] empty_search_text: Option<Element>,
    #[props(default)] empty_bootstrap_text: Option<Element>,
    /// Localized settled-result count. Omit for the English fallback.
    #[props(default)]
    format_result_count: Option<Callback<usize, String>>,
) -> Element {
    let id = use_hook(|| format!("astryx-command-palette-{}", current_scope_id().0));
    let root_id = format!("{id}-root");
    let empty_id = format!("{id}-empty");
    let mut query = use_signal(String::new);
    let mut highlight = use_signal(|| None::<Highlight>);
    let mut source_owner = use_signal(|| PaletteSession::Initial);
    let mut revision = use_signal(|| 0_u64);
    let mut committed_revision = use_signal(|| None::<u64>);
    let mut committed = use_signal(CommittedSearch::default);
    let mut bridge = use_signal(|| None::<document::Eval>);
    let search = use_search_state();
    let announce = use_announce(&root_id);
    let format_count = use_callback(move |count| {
        format_result_count.map_or_else(
            || {
                if count == 1 {
                    "1 result".to_owned()
                } else {
                    format!("{count} results")
                }
            },
            |format| format.call(count),
        )
    });
    use_drop(move || {
        if let Some(bridge) = *bridge.peek() {
            let _ = bridge.send("dispose");
        }
    });
    let close = use_callback(move |()| {
        search.cancel();
        query.set(String::new());
        highlight.set(None);
        source_owner.set(PaletteSession::Closed);
        committed.set(CommittedSearch::default());
        committed_revision.set(None);
        revision += 1;
        announce.call(String::new());
        on_open_change.call(false);
    });
    use_effect(use_reactive(
        (&is_open, &search_source),
        move |(open, source)| {
            highlight.set(None);
            if !open {
                search.cancel();
                query.set(String::new());
                source_owner.set(PaletteSession::Closed);
                committed.set(CommittedSearch::default());
                committed_revision.set(None);
                announce.call(String::new());
                return;
            }
            if !matches!(&*source_owner.peek(), PaletteSession::Active(_)) {
                query.set(String::new());
            }
            revision += 1;
            source_owner.set(PaletteSession::Active(source.clone()));
            match &source {
                TypeaheadSearchSource::Local(_) => search.cancel(),
                TypeaheadSearchSource::Custom { .. } => {
                    search.start(source, search_query(&query.peek()), 0, usize::MAX);
                }
            }
        },
    ));
    // Only a settled request becomes the basis for subsequent optimistic narrowing.
    // Reading the query here cannot restart a request; dispatch belongs to handlers.
    use_effect(use_reactive(
        (&is_open, &search_source),
        move |(open, source)| {
            let answer = (search.answer)();
            let current_query = query();
            let current_revision = revision();
            if !open
                || !source_owner.read().owns(&source)
                || *committed_revision.peek() == Some(current_revision)
            {
                return;
            }
            let items = match &source {
                TypeaheadSearchSource::Local(items) => local_matches(items, &current_query),
                TypeaheadSearchSource::Custom { .. } if answer.phase == SearchPhase::Settled => {
                    answer.items
                }
                TypeaheadSearchSource::Custom { .. } => return,
            };
            if current_query.is_empty() {
                announce.call(String::new());
            } else if !items.is_empty() {
                announce.call(format_count.call(items.len()));
            }
            committed.set(CommittedSearch {
                query: current_query,
                source: create_static_source(items),
            });
            committed_revision.set(Some(current_revision));
        },
    ));
    let current_query = query();
    let answer = (search.answer)();
    let snapshot = committed();
    let (items, phase) = match &search_source {
        _ if matches!(&*source_owner.read(), PaletteSession::Closed) => {
            (Vec::new(), SearchPhase::Idle)
        }
        TypeaheadSearchSource::Local(items) => {
            (local_matches(items, &current_query), SearchPhase::Settled)
        }
        TypeaheadSearchSource::Custom { .. } if !source_owner.read().owns(&search_source) => {
            (snapshot.source.search(&current_query), SearchPhase::Idle)
        }
        TypeaheadSearchSource::Custom { .. }
            if answer.phase == SearchPhase::Busy && answer.items.is_empty() =>
        {
            (snapshot.source.search(&current_query), answer.phase)
        }
        TypeaheadSearchSource::Custom { .. } => (answer.items, answer.phase),
    };
    let is_busy = phase == SearchPhase::Busy;
    let has_query = !current_query.is_empty();
    let has_results = !items.is_empty();
    let should_show_empty =
        !has_query || phase == SearchPhase::Settled || !snapshot.query.is_empty();
    let on_empty_mounted = use_announce_rendered_text_on_occasion(
        format!("#{empty_id}"),
        is_open && has_query && !has_results && phase == SearchPhase::Settled,
        String::new(),
        current_query.clone(),
    );
    let groups = group_items(&items);
    let selectable = groups
        .iter()
        .flat_map(|(_, entries)| entries.iter().copied())
        .filter(|(_, item)| !item.is_disabled)
        .collect::<Vec<_>>();
    let by_value = Rc::new(
        selectable
            .iter()
            .enumerate()
            .map(|(position, (_, item))| (item.id.clone(), position))
            .collect::<HashMap<_, _>>(),
    );
    let highlighted = highlight();
    let active = highlighted
        .as_ref()
        .map(Highlight::value)
        .or(value.as_deref().filter(|_| !has_query));
    let active_position = active.and_then(|active| by_value.get(active).copied());
    let active_id = active_position.map(|position| format!("{id}-{}", selectable[position].0));
    let scroll_target = active_id.clone().filter(|_| match &highlighted {
        Some(Highlight::Keyboard(_)) => true,
        Some(Highlight::Pointer(_)) => false,
        None => !is_inline,
    });
    use_effect(use_reactive(
        (&is_open, &scroll_target),
        move |(open, target)| {
            if open && let (Some(bridge), Some(target)) = (*bridge.read(), target) {
                let _ = bridge.send(("scroll", target));
            }
        },
    ));
    let select = use_callback(move |id: String| {
        if let Some(handler) = on_value_change {
            handler.call(id);
        }
        close.call(());
    });
    let values = selectable
        .iter()
        .map(|(_, item)| item.id.clone())
        .collect::<Vec<_>>();
    let keyboard_lookup = by_value.clone();
    let keyboard_value = value.clone();
    let handle_key = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() || event.is_composing() {
            return;
        }
        if event.key() == Key::Escape && is_inline {
            event.prevent_default();
            close.call(());
            return;
        }
        // Multiple key events can arrive before the next render. Read the live
        // highlight instead of reusing the previous frame's active position.
        let position = if !is_open || matches!(&*source_owner.peek(), PaletteSession::Closed) {
            None
        } else {
            let current = highlight.peek();
            current
                .as_ref()
                .map(Highlight::value)
                .or(keyboard_value
                    .as_deref()
                    .filter(|_| query.peek().is_empty()))
                .and_then(|value| keyboard_lookup.get(value).copied())
        };
        if event.key() == Key::Enter {
            event.prevent_default();
            if let Some(index) = position {
                select.call(values[index].clone());
            }
            return;
        }
        let count = values.len();
        if count == 0 || !is_open || matches!(&*source_owner.peek(), PaletteSession::Closed) {
            return;
        }
        let index = match event.key() {
            Key::ArrowDown => position.map_or(0, |index| (index + 1) % count),
            Key::ArrowUp => position.map_or(count - 1, |index| (index + count - 1) % count),
            Key::PageUp => 0,
            Key::PageDown => count - 1,
            _ => return,
        };
        event.prevent_default();
        highlight.set(Some(Highlight::Keyboard(values[index].clone())));
    });
    let set_query = use_callback(move |text: String| {
        if !is_open || text == *query.peek() {
            return;
        }
        highlight.set(None);
        query.set(text.clone());
        revision += 1;
        source_owner.set(PaletteSession::Active(search_source.clone()));
        if matches!(search_source, TypeaheadSearchSource::Custom { .. }) {
            search.start(search_source.clone(), search_query(&text), 0, usize::MAX);
        }
    });
    let on_hover = use_callback(move |value: String| {
        if is_open
            && by_value.contains_key(&value)
            && *highlight.peek() != Some(Highlight::Pointer(value.clone()))
        {
            highlight.set(Some(Highlight::Pointer(value)));
        }
    });
    use_command_palette_provider(CommandPaletteState {
        query: current_query,
        set_query,
        handle_key,
        listbox_id: (has_results && is_open).then(|| id.clone()),
        active_option_id: active_id.filter(|_| is_open),
        item_ids: Rc::new(
            selectable
                .iter()
                .map(|(index, item)| (item.id.clone(), format!("{id}-{index}")))
                .collect(),
        ),
        selected_value: value.clone(),
        select_item: select,
        is_inline,
        is_busy: is_open && is_busy,
    });
    let render_option = |(index, item): (usize, &TypeaheadOption)| {
        let is_selected = value.as_deref() == Some(item.id.as_str());
        let content = render_item.map_or_else(
            || rsx! { "{item.label}" },
            |render| {
                render.call(CommandPaletteItemRenderProps {
                    item: item.clone(),
                    is_selected,
                })
            },
        );
        rsx! {
            CommandPaletteItem { key: "{item.id}", id: "{id}-{index}", value: item.id.clone(),
                is_disabled: item.is_disabled,
                attributes: vec![onmousedown(move |event: MouseEvent| event.prevent_default())],
                span { class: "astryx-command-palette__item-content", {content} }
                if is_selected { CheckIndicator { state: CheckIndicatorState::Checked } }
            }
        }
    };
    let bridge_id = id.clone();
    rsx! {
        Dialog { id: root_id, is_open, is_inline, label, width, max_height,
            padding: SpacingStep::Zero,
            on_open_change: move |open| { if open { on_open_change.call(true); } else { close.call(()); } },
            LayoutHeader { has_divider: true, padding: SpacingStep::Zero,
                {input.unwrap_or_else(|| rsx! { CommandPaletteInput {} })}
            }
            CommandPaletteListSurface { id: id.clone(), label: has_results.then(|| DEFAULT_LIST_LABEL.to_owned()),
                "aria-busy": (is_open && is_busy).then_some("true"),
                attributes: vec![onmounted(move |event: MountedEvent| {
                    on_empty_mounted.call(event);
                    if let Some(previous) = bridge.write().take() { let _ = previous.send("dispose"); }
                    let mut controller = document::eval(include_str!("source_list.js"));
                    let _ = controller.send(bridge_id.clone());
                    bridge.set(Some(controller));
                    spawn(async move { while let Ok(value) = controller.recv::<String>().await { on_hover.call(value); } });
                })],
                if has_results {
                    for (heading, entries) in groups {
                        if let Some(heading) = heading {
                            CommandPaletteGroup { key: "{heading}", heading,
                                for entry in entries { {render_option(entry)} }
                            }
                        } else { for entry in entries { {render_option(entry)} } }
                    }
                } else if should_show_empty {
                    CommandPaletteEmpty { id: empty_id,
                        if has_query { {empty_search_text.unwrap_or_else(|| rsx! { "No results" })} }
                        else { {empty_bootstrap_text.unwrap_or_else(|| rsx! { "Type to search" })} }
                    }
                } else { CommandPaletteEmpty { "aria-hidden": "true", "\u{a0}" } }
            }
            LayoutFooter { has_divider: true, padding: SpacingStep::Zero,
                {footer.unwrap_or_else(|| rsx! { CommandPaletteFooter {} })}
            }
        }
    }
}

#[derive(Clone)]
enum PaletteSession {
    Initial,
    Active(TypeaheadSearchSource),
    Closed,
}
impl PaletteSession {
    fn owns(&self, source: &TypeaheadSearchSource) -> bool {
        matches!(self, Self::Active(current) if current == source)
    }
}

#[derive(Clone)]
struct CommittedSearch {
    query: String,
    source: StaticTypeaheadSource,
}
impl Default for CommittedSearch {
    fn default() -> Self {
        Self {
            query: String::new(),
            source: create_static_source(Vec::new()),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum Highlight {
    Keyboard(String),
    Pointer(String),
}
impl Highlight {
    fn value(&self) -> &str {
        match self {
            Self::Keyboard(value) | Self::Pointer(value) => value,
        }
    }
}
fn search_query(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}
fn local_matches(items: &[TypeaheadOption], query: &str) -> Vec<TypeaheadOption> {
    let query = query.to_lowercase();
    let needle = query.trim_matches(is_ecmascript_whitespace);
    let mut ids = HashSet::new();
    items
        .iter()
        .filter(|item| item.label.to_lowercase().contains(needle) && ids.insert(item.id.as_str()))
        .cloned()
        .collect()
}
type Group<'a> = (Option<&'a str>, Vec<(usize, &'a TypeaheadOption)>);
fn group_items(items: &[TypeaheadOption]) -> Vec<Group<'_>> {
    let mut groups = Vec::<Group<'_>>::new();
    let mut positions = HashMap::<&str, usize>::new();
    let mut ungrouped = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if let Some(heading) = item.group.as_deref() {
            let position = *positions.entry(heading).or_insert_with(|| {
                groups.push((Some(heading), Vec::new()));
                groups.len() - 1
            });
            groups[position].1.push((index, item));
        } else {
            ungrouped.push((index, item));
        }
    }
    if !ungrouped.is_empty() {
        groups.push((None, ungrouped));
    }
    groups
}
