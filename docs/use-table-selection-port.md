# useTableSelection port

Reviewed upstream at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Table/useTableSelection.doc.mjs`, `Table.tsx`, and `plugins/selection/useTableSelection{,-perf.test,.test,State}.tsx` under the same Table directory. Selection belongs to the Table selection plugin, not to the checkbox primitive or the selection toolbar.

## Implementation

- **01–03:** `use_table_selection(TableSelectionCallbacks { ... })` supplies the flat data-mode Table's `selection` prop. Queries describe the rendered state, and row/header callbacks request the next state without mutating caller selection. All-selected takes precedence over mixed; an omitted mixed query is false. Nonselectable rows keep an empty leading cell; disabled rows reuse CheckboxInput's focusable `aria-disabled` behavior. Bulk scope is caller-owned.
- **04–05:** The selected row always carries `aria-selected="true"` and `data-selected="selected"`. An inline `--color-accent-muted` wash (also replayed by pinned cells) takes precedence over normal row-background CSS; set `has_row_highlight: Some(false)` to leave background ownership with the caller. The hidden label uses the supplied identity or “Select row,” and the header uses “Select all rows.” Dioxus uses a stable reactive config handle, scoped header context, and per-row/header memos instead of React's external store and imperative row refs. Row attributes are also available in SSR.
- **06–07:** Both named examples are in the Table showcase. The named-checkbox example shows selected IDs and a frozen/omitted row. The opt-out keeps the open detail row visibly distinct from selected rows, using the same controlled callbacks and the fallback label.

Pass a `TableRow` inside the data header for the generated header cell. Children mode and non-flat data models are not admitted. Callbacks receive `TableDataRow`, the existing Rust Table data type; applications can resolve a domain row by its stable ID.

## Verification only (existing behavior)

No changes to `use_table_selection_state`'s selection rules or CheckboxInput's controlled/native synchronization. The helper's existing `selection_config` for `TableDataRow` converts to `TableSelectionCallbacks`, preserving bulk rules and offering optional label/wash customization before building the plugin.

`tests/use_table_selection.rs` covers native structure, mixed state, named/fallback labels, disabled/omitted rows, selected attributes with and without the wash, and state-helper integration. `tests/use_table_selection.browser.mjs` exercises the accessibility tree, checkbox column width, keyboard/pointer activation, mixed-to-all-to-none transitions, unaffected input identity and focus, live wash changes, and detail-panel background independence. The coordinator runs these tests and regenerates the stylesheet. No browser or Rust build was run in this assignment.

## Open manual checks

Compare the two examples with upstream in light/dark themes; check sticky-cell wash and forced-colors presentation, and verify checkbox/selection announcements with a screen reader. The browser regression checks input identity, not exact component render counts. The checklist remains open.

## Blocked items

None identified within this assignment's paths.
