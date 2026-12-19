use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub(super) struct CommandPaletteState {
    pub(super) query: String,
    pub(super) set_query: EventHandler<String>,
    pub(super) handle_key: EventHandler<KeyboardEvent>,
    pub(super) listbox_id: Option<String>,
    pub(super) active_option_id: Option<String>,
    pub(super) item_ids: Rc<HashMap<String, String>>,
    pub(super) selected_value: Option<String>,
    pub(super) select_item: EventHandler<String>,
    pub(super) is_inline: bool,
    pub(super) is_busy: bool,
}

#[derive(Clone, Copy)]
struct CommandPaletteContext(Signal<CommandPaletteState>);

pub(super) fn use_command_palette_provider(state: CommandPaletteState) {
    let CommandPaletteContext(mut context) =
        use_context_provider(|| CommandPaletteContext(Signal::new(state.clone())));
    if *context.peek() != state {
        context.set(state);
    }
}

pub(super) fn use_command_palette_context() -> Option<CommandPaletteState> {
    try_consume_context::<CommandPaletteContext>().map(|context| (context.0)())
}
