# useTableSelectionState checkpoint

Reviewed the [API doc](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableSelectionState.doc.mjs) and the pinned `packages/core/src/Table/plugins/selection/useTableSelectionState.tsx`, its tests, and `useTableSelection.tsx`. The helper belongs under Table's selection plugin. No standalone named examples, visual variants, or uncontrolled mode are documented.

## Implemented

- **01:** `use_table_selection_state` takes every row in the current view and requires the caller's selected-key set and setter. As in the pinned implementation, pass filtered data when bulk actions should affect only the filtered view. The `TableSelectionIdKey` constructors accept a function or a property name. Rust has no field reflection, so the property form uses `TableSelectionProperties` to expose IDs by name (including any needed string conversion). Missing properties and duplicate IDs on supplied rows are recoverable errors.
- **02:** Omitted predicates admit all rows. Bulk changes affect only rows that are both selectable and enabled. Selected disabled, non-selectable, and out-of-view keys are preserved. No actionable rows means neither checked nor mixed. Commands send functional updates to the caller, so consecutive changes compose against the latest controlled set rather than replacing it with a render-time snapshot.
- **03:** The result exposes `selection_config` (predicates, queries, and update commands) and `selection_state` (complete keys, count, presence, and complete clear). `TableSelectionSummary::from(state)` adapts the state to the existing toolbar prop without breaking caller-owned summaries.

The supplemental “useTableSelectionState — Controlled Selection” showcase demonstrates both outputs with a filtered view, enabled and disabled checkboxes, a row without a checkbox, and the shared toolbar. It uses caller-composed Table sections. For flat data-mode tables, pass `selection_config.into()` to the separate `use_table_selection` plugin when using `TableDataRow` as the row type.

## Verification

- `tests/use_table_selection_state.rs` exercises both ID forms, invalid identities, omitted predicates, controlled ownership, partial/full/empty bulk state, latest-set updates, frozen selections, and complete clear. `plugin_callbacks_only_bulk_toggle_actionable_keys_in_the_supplied_view` invokes bulk actions through the plugin callback adapter and checks the exact controlled sets before and after the setter applies each update.
- `tests/use_table_selection.rs` verifies the helper's config renders the selection column through the actual plugin in flat data mode.
- `tests/use_table_selection_state.browser.mjs` checks the native mixed/checked transitions, the header's accessible name, disabled checkbox semantics, the absent checkbox, filtered deselect-all, and toolbar count and clear across views.
- Rust and browser suites are deferred to the coordinator. No manual device or screen-reader checks were performed. The helper renders nothing; there is no standalone appearance to compare.
