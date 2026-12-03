# useTableFiltering checkpoint

Reviewed Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: the [hidden-from-overview API documentation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableFiltering.doc.mjs), `Table/plugins/filtering/useTableFiltering.tsx` and `useTableFilterState.tsx`, `Table/BaseTable.tsx`, and the Table — Inline Filters and Table — Popover Filters template docs. The hook is documented and supported upstream; `isHiddenFromOverview` only affects discovery.

`use_table_filtering` belongs to `src/table/plugins/filtering/`. Pass its result to `Table { filtering: ... }` in data mode. Like the existing resize plugin, filtering uses keyed headers. The Rust configuration holds column-to-field references so callers need not change `TableColumn` or `TablePlugins` literals. Each reference uses an explicit operator, the field's default operator, or the first operator if neither is specified. Unresolved references do not render an editor.

The required `filters` signal and `on_filter_change` callback remain caller-owned. The callback takes `(column_key, Option<TableFilterValue>)`; `None` is upstream `null`. `use_table_filter_state` supplies both inputs directly. The table does not select or mutate rows; its caller interprets the map.

- `Popover` is the default. Its funnel button opens a draft seeded from the current map; Apply commits it, Reset clears the key, and dismissal abandons the draft.
- `Inline` and `InlineCompact` edit beneath the heading without an Apply action. Both use small controls as in the pinned implementation. Empty keyed columns reserve 32px and 28px respectively.
- The documented types resolve from PowerSearch operator kinds: string, enum, enum list, absolute date, and integer/float. The enum-list control is composed with the existing `ComplexSelector` and `CheckboxList`; number edits follow the current `NumberInput` commit behavior. Other upstream operators and the `toSearchFilters` bridge are outside this assignment.

## Evidence and limits

The `use_table_filtering_closure` Rust and browser suites are declared in the assignment evidence. The browser suite exercises the managed filter showcase, including draft dismissal, per-column updates, removal, and measured spacer heights; it is not a raster comparison. Cargo and Chrome were left to the coordinator. Regenerate `assets/astryx.css` from `assets/styles/` on the combined branch before running the browser suite or the bundle check.

Pinned appearance is not verified. It needs reproducible upstream captures of the matching three variants (including the open popover), with the same data, theme, viewport, and capture settings as the port, and a browser comparison against those captures. No manual device or assistive-technology checks were performed.
