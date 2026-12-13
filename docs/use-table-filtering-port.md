# useTableFiltering checkpoint

Reviewed Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: the [hidden-from-overview API documentation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableFiltering.doc.mjs), `Table/plugins/filtering/useTableFiltering.tsx` and `useTableFilterState.tsx`, `Table/BaseTable.tsx`, and the Table — Inline Filters and Table — Popover Filters template docs. The hook is documented and supported upstream; `isHiddenFromOverview` only affects discovery.

`use_table_filtering` belongs to `src/table/plugins/filtering/`. Pass its result to `Table { filtering: ... }` in data mode. Like the existing resize plugin, filtering uses keyed headers. The Rust configuration holds column-to-field references so callers need not change `TableColumn` or `TablePlugins` literals. Each reference uses an explicit operator, the field's default operator, or the first operator if neither is specified. Unresolved references do not render an editor.

The optional `Table.filtering` / generated `TableProps.filtering` addition was explicitly approved by the user. Existing RSX callers may omit it. Exhaustive `TableProps` struct literals must supply the new field. No `TableColumn` or `TablePlugins` fields changed. The separate upstream filter store and variant contexts remain separate under the filtering owner; nested tables mask outer filtering, and children mode does not admit it.

The required `filters` signal and `on_filter_change` callback remain caller-owned. The callback takes `(column_key, Option<TableFilterValue>)`; `None` is upstream `null`. `use_table_filter_state` supplies both inputs directly. The table does not select or mutate rows; its caller interprets the map.

- `Popover` is the default. Its funnel button opens a draft seeded from the current map; Apply commits it, Reset clears the key, and dismissal abandons the draft.
- `Inline` and `InlineCompact` edit beneath the heading without an Apply action. Both use small controls as in the pinned implementation. Empty keyed columns reserve 32px and 28px respectively.
- The documented types resolve from PowerSearch operator kinds: string, enum, enum list, absolute date, and integer/float. The enum-list control is composed with the existing `ComplexSelector` and `CheckboxList`; number edits follow the current `NumberInput` commit behavior. Other upstream operators and the `toSearchFilters` bridge are outside this assignment.

## Evidence and limits

The saved preparation report remains blocked at its original checkpoint. Current recovery checks are recorded separately in [table-filtering-recovery.json](table-filtering-recovery.json). The original Rust and browser assertions remain intact. Three additional rendering tests cover shared-data headers, nested data/children-mode isolation, reactive variants, and plugin removal. All 27 available Table Rust targets and strict focused Clippy passed. The filtering browser suite and 14 related Table suites passed on the combined branch, including resize, tree, selection, sticky columns, infinite scroll, grouping, sorting, and the unchanged header-cell source-derived raster replay. The filtering suite covers draft dismissal, per-column updates, removal, and measured spacer heights; it is not a raster comparison. CSS was regenerated without changing cascade order.

This remains a subset of the pinned implementation, not a faithful completed migration. Time and token/entity-list editors, the `toSearchFilters` bridge, upstream proportional-width column transforms, and live numeric-draft behavior remain outside this recovery. Accessible filter names currently use the referenced PowerSearch field label (or column key for a blank label), not arbitrary header-element text. NumberInput retains its existing commit behavior.

Pinned appearance is not verified. It needs reproducible upstream captures of the matching three variants (including the open popover), with the same data, theme, viewport, and capture settings as the port, and a browser comparison against those captures. No manual device or assistive-technology checks were performed.
