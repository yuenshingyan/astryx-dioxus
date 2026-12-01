# useTableColumnResize

Pinned upstream: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, [API](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableColumnResize.doc.mjs), [implementation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/columnResize/useTableColumnResize.tsx), and [Draggable Columns template](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Table/ColumnResizeHookUsage.tsx).

## Implementation

- **01 — Controlled widths:** `use_table_column_resize` returns a `TableColumnResize` plugin. Pass it to `Table::column_resize`, alongside any existing `TablePlugins`, without changing that public struct. Match definitions in display order to `data-column-key` on the single row of `TableHeaderCell`s in `TableHeader`. `column_widths` takes precedence for present keys, even for a column with no handle. Merge the `on_column_resize_end` patch into caller state to accept the preview. No callback fires if nothing changed.
- **02 — Proportional layout:** Widthless columns default to weight 1 and a 60 px floor; explicit proportions default to a 120 px floor. A proportional handle trades width with the next resizable column, constrained by both columns' bounds. The last resizable proportional column has no handle; its declared width is flexible unless controlled. A pixel handle can resize directly, including at the last boundary. If a trailing proportional column is present, it can absorb a pixel resize within its limits. Other flexible columns are not blindly converted to pixels.
- **03 — Bounds:** A pixel declaration is its resize minimum by default. Global `min_width` replaces those interaction minima, not the initial declarations; omitted `max_width` does not cap resizing. Set an explicit maximum to enable End. Non-finite and negative pixel inputs are ignored; if minimum and maximum conflict, the minimum wins.
- **04 — Splitter operation:** Handles sit at the header's logical inline-end edge and are focusable vertical separators with names, current size, and numeric bounds. Physical arrows move the separator in LTR/RTL (10 px, or 50 px with Shift). Home/End preview the applicable limits; Enter commits, and Escape or blur cancels a keyboard preview. Pointer capture keeps a drag active beyond the handle; release commits and cancellation restores controlled layout. No visual variant prop is added.

The documentation/checklist requires a changed-key patch and Enter to commit. The pinned TSX instead fires on individual keyboard adjustments and can omit the changed last column from its patch. This port follows the consumer contract for those cases.

`ColumnResizeHookUsage` in `examples/showcase/use_table_column_resize.rs` reproduces the named **Draggable Columns** example (five people, default Name width, `proportional(2)` Email, 120 px Role and caller merge). An adjacent RTL demo exercises a controlled override, global bounds and a flexing last column.

## Verification only — open

- `tests/use_table_column_resize.rs`: SSR coverage for controlled and default declarations, opt-out, missing trailing proportional handle, and separator semantics without affecting a plain Table.
- `tests/use_table_column_resize.browser.mjs`: geometry for proportional drag and terminal pixel drag; preview versus commit, changed keys, per-column minimum and global bounds, RTL keyboard and cancellation, last-column redistribution, and Chromium accessibility tree names. The coordinator runs both suites and regenerates `assets/astryx.css`.
- Manual: compare the example's appearance against upstream in light/dark and forced colors; check keyboard discoverability and screen-reader announcements and exercise mouse/pen in RTL. The line is header-height in this scoped port; upstream's full-height indicator and scroll-hover gating are outside these four checklist requirements. Sticky pin offset reconciliation, multiple header rows/colspans, and composed Storybook scenarios were not verified.

## Blocked items

None in the assigned implementation. The generated stylesheet and runtime checks are coordinator-owned; checklist closure is not claimed here.
