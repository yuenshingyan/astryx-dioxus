# useTableRowIndex port checkpoint

Compared with pinned Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `Table/plugins/rowIndex/useTableRowIndex.tsx` and its tests, `Table/useTableRowIndex.doc.mjs`, `Table/tableColumnAdmission.ts`, and the `TableRowIndexTable` template and metadata.

## Implemented

- **01:** `use_table_row_index` prepends a native, end-aligned index column in data mode. The header defaults to `#`; numbers start at `1` and use tabular numerals, the code font, supporting size, and secondary text color. There are no visual variants. The Table showcase includes **useTableRowIndex — Numbered Rows** with the five upstream tracks. The showcase sets the pinned recipe's resolved fixed-layout widths through native styles. It does not add proportional column resolution to Table.
- **02:** Omit config `data` for the Table's displayed positions. Supply a shared source slice for alternate ordering. With `get_row_key`, unique strings can match fresh rows, including ordinary `TableData`. Without an extractor, `TableSharedData` preserves the exact `Rc<TableDataRow>` allocations for reference matching. A row absent from the source gets an empty index cell, not a fallback number. The additive `row_index` and `shared_data` props leave existing `TableData` and `TablePlugins` struct literals intact. Data headers should use `TableRow`; an omitted header remains omitted.
- **04:** Stable source-slice and key-extractor allocations preserve plugin identity. Keep an unchanged extractor with `use_hook`; replace its allocation when the extraction rule changes. `label` accepts Dioxus `Element` (upstream ReactNode), and `start_from` is numerical content. Non-finite starts use the default.

## Verification only — open

- `cargo test --locked --test use_table_row_index` checks the leading native header and cells, numbering in both display orders without calling a source key extractor, source ordering, rejection of an equal-but-distinct row by reference, and a match on an extracted string despite a different Table ID. It also checks the custom `<abbr>` header and fractional offset, unmatched rows, and plugin identity across parent renders.
- `node tests/use_table_row_index.browser.mjs` checks the named example's column semantics, track-to-number mapping, logical-end alignment in LTR, and computed monospace/tabular styles.
- `node tests/use_table_row_index_closure.browser.mjs` mounts the pinned source replay from `tests/fixtures/use-table-row-index-closure/reference.mjs` and the showcase table in the same 600px-wide LTR frame. It compares the full index-column cell bounds and screenshot RGBA pixels in Neutral light and dark with local Figtree. The showcase uses fixed layout so the adjacent Artist cells do not wrap into multiple lines and stretch the index rows, as they did under auto layout. The comparison still covers the complete index column only, not the other columns or the published page.
- Dynamic checks await the coordinator's bundled CSS and showcase preview. No manual device or assistive-technology checks were performed. The checklist is unchanged.

## Blocked

- **03:** Requires parent Table fixed-height row virtualization with a logical position for each mounted row and an admission/fallback path. The port enumerates and renders all rows; no window exists to override or opt out of. Once that prerequisite lands, render `logical_index + 1` without consulting the source lookup in windowed mode and reject windowing for nondefault `start_from`. Verify with scrolling, reordered/appended data, and a nondefault start that falls back to rendering all rows.
