use dioxus::prelude::*;

/// Optional keys delimiting contiguous runs of pinned Table columns.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct UseTableStickyColumnsConfig {
    /// Pin through the furthest matching column, inclusive, from inline-start.
    pub start_keys: Vec<String>,
    /// Pin from the earliest matching column, inclusive, through inline-end.
    pub end_keys: Vec<String>,
}

/// Sticky column configuration for the `sticky_columns` prop on `Table`.
#[derive(Clone, PartialEq, Eq)]
pub struct TableStickyColumns(UseTableStickyColumnsConfig);

/// Pin contiguous runs against the Table's own scroll viewport.
///
/// Set `data-column-key` on `TableHeaderCell`s in a full, unmerged header row
/// and pass the returned configuration to `Table::sticky_columns`. Body cells
/// follow the header's order. Unknown keys are ignored; start wins overlaps.
/// The default config pins nothing. Offsets use each table's rendered widths.
pub fn use_table_sticky_columns(config: UseTableStickyColumnsConfig) -> TableStickyColumns {
    TableStickyColumns(config)
}

pub(in crate::table) fn use_sticky_columns_controller(
    viewport_id: String,
    plugin: Option<TableStickyColumns>,
) -> EventHandler<MountedEvent> {
    let mut is_mounted = use_signal(|| false);
    let mut controller = use_signal(|| None::<document::Eval>);
    let keys = plugin
        .map(|TableStickyColumns(config)| (config.start_keys, config.end_keys))
        .unwrap_or_default();
    use_effect(use_reactive(&keys, move |keys| {
        if !is_mounted() {
            return;
        }
        let current = *controller.peek();
        if let Some(eval) = current {
            let _ = eval.send(keys);
        } else if !keys.0.is_empty() || !keys.1.is_empty() {
            let eval = document::eval(include_str!("sticky_columns.js"));
            if eval.send((&viewport_id, keys)).is_ok() {
                controller.set(Some(eval));
            }
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    EventHandler::new(move |_| is_mounted.set(true))
}
