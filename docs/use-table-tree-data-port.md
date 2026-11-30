# useTableTreeData

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/plugins/tree/useTableTreeData.tsx` (`d8e41d5cf5cef8dd2033d4ea782ae589c255a2de`), its English API doc, its behavior tests, and the `TableTreeTable` template. The Rust port is owned by `src/table/plugins/tree/`.

## Implemented

- **01–04:** `UseTableTreeDataConfig::new` requires metadata, a toggle callback and `has_expandable_rows`. `use_table_tree_data` receives the config; `Table` receives its result as the optional `tree` prop alongside `data`. Flat mode does not query metadata or decorate rows. The indent steps map to spacing-3/4/6 (Md by default); named controls use the nearest internationalization provider, with generic names for absent or blank identities.
- **04–05:** Table data currently has ordered cells and a caller-rendered header, not column descriptors. Set `column_keys` in cell order (`"0"`, `"1"`, etc. are the fallback keys); `tree_column_key` otherwise resolves to the first non-utility column. Mark the corresponding `TableHeaderCell` with `data-column-key` for the expand-all control. `None` is off; `Some(TableTreeExpandAllControl)` requires the aggregate state and both actions. None-expanded and mixed both offer expansion; all-expanded offers collapse.
- **06–07:** Native disclosure buttons own expansion state and, when expanded, references to direct visible children. Supply rows in depth-first display order with zero-based levels and unique tree IDs. Omit hidden descendants from `TableData.rows`. Pointer row activation is opt-in; nested interactive controls, editable regions and text selection do not toggle the row. Leaves do not act. No treegrid keyboard model or row hierarchy ARIA is added.
- **08, 10 (partial):** **File tree with expandable folders** uses nested file data, a stable ID accessor, an initially expanded `src` and the file names as identities. The example's local state supplies `visible_data` and a direct `tree_config`, and demonstrates the aggregate control. A manually supplied leading checkbox column can be declared with a `__` key so it stays before the decorated column.

## Verification only

- **09:** The tree wrapper does not provide a truncate tooltip. The current Rust Table only styles overflow and does not provide general table-cell truncate tooltips either.
- `tests/use_table_tree_data.rs`: inactive markup equality, direct child IDs and escaped-ID collisions, omitted/blank/localized names, spacing tokens, column placement, and the three aggregate header states.
- `tests/use_table_tree_data.browser.mjs`: actual disclosure and native table roles, indentation and RTL placement, native Enter/Space activation with focus retention, branching and aggregate commands, and pointer click exclusions. The coordinator's focused Rust tests passed; the browser run timed out at Enter activation before the CDP key dispatch repair. A browser rerun is pending. Manual screen-reader verification and visual comparison with the pinned tree (including compact focus ring and chevron motion) remain open.

## Blocked integration

- **08, 10:** The public `useTableTreeState` counterpart (`src/table/plugins/tree/use_table_tree_state.rs`) is not ported and is a separate checklist assignment. The showcase demonstrates the same data/config separation without shipping a second state API.
- **08:** Actual plugin-to-plugin order requires the `useTableSelection` rendering plugin (`src/table/plugins/selection/use_table_selection.rs`); the current repository provides only its state hook. The direct tree config and leading caller-owned checkbox are covered without implementing that plugin.
- The coordinator owns regeneration of `assets/astryx.css`.
