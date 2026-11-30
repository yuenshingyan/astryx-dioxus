# useTableRowIndex port checkpoint

Compared with pinned Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `Table/plugins/rowIndex/useTableRowIndex.tsx` and its tests, `Table/useTableRowIndex.doc.mjs`, `Table/tableColumnAdmission.ts`, and the `TableRowIndexTable` template and metadata.

## Implemented

- **01:** `use_table_row_index` prepends a native, end-aligned index column in data mode. The header defaults to `#`; numbers start at `1` and use tabular numerals, the code font, supporting size, and secondary text color. There are no visual variants. The Table showcase includes **useTableRowIndex — Numbered Rows** with the five upstream tracks. Column sizing uses the current native Table layout, not upstream proportional column resolution.
- **02:** Omit config `data` for the Table's displayed positions. Supply a shared source slice for alternate ordering. With `get_row_key`, unique strings can match fresh rows, including ordinary `TableData`. Without an extractor, `TableSharedData` preserves the exact `Rc<TableDataRow>` allocations for reference matching. A row absent from the source gets an empty index cell, not a fallback number. The additive `row_index` and `shared_data` props leave existing `TableData` and `TablePlugins` struct literals intact. Data headers should use `TableRow`; an omitted header remains omitted.
- **04:** Stable source-slice and key-extractor allocations preserve plugin identity. Keep an unchanged extractor with `use_hook`; replace its allocation when the extraction rule changes. `label` accepts Dioxus `Element` (upstream ReactNode), and `start_from` is numerical content. Non-finite starts use the default.

## Verification only — open

- `cargo test --locked --test use_table_row_index` covers leading native header and cells, default/display order, alternate order, reference versus string matching, unmatched rows, custom markup and offset, and plugin identity. Not run by the worker.
- `node tests/use_table_row_index.browser.mjs` covers the named example's native column semantics, track-to-number mapping, right alignment in LTR layout, and computed monospace/tabular style. Run after the coordinator bundles CSS and serves the showcase. Not run by the worker.
- Side-by-side visual comparison with the upstream template (including width, spacing, and font fallback) and manual RTL/assistive technology checks remain open. The checklist is unchanged.

## Blocked

- **03:** This Table does not yet have a row-windowing renderer or windowing admission path. Full rendering works with default and nondefault starts; there is no windowed path to override or opt out of yet. When the Table windowing implementation lands, wire the index column to the parent's logical index without calling the source lookup and admit windowing only for `start_from == 1`. Verify both branches with real window scrolling and reordered/appended data.
