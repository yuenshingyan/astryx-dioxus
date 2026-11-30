# TableRow checkpoint

Sources: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/Table/{TableRow.tsx,TableRow.doc.mjs,TableContext.ts,TableCell.tsx,TableHeaderCell.tsx,glidingDivider.ts}`, the `docs/specs/components/Table/TableRow.spec.md` contract, and the CLI template metadata.

## Implemented

- **TableRow:01–02.** Body stripes skip rows marked `data-expansion-panel`. On hover-capable pointers, the hover token replaces the stripe, except on disabled rows (including `aria-disabled="true"`); the background transition uses the shared duration and easing unless reduced motion is requested. These rules use the existing Table-owned CSS selectors, not new row props.

## Verification only

- **TableRow:01.** `src/table/table_row.rs` already renders one native `tr` holding caller-supplied cells, with no independent visual variants or added ARIA role. It forwards native attributes to the row. Without an owning styled Table, it adds no row paint.
- **TableRow:02.** The enclosing Table already supplies the stripe, hover, and divider settings as DOM attributes. The existing selectors scope stripe and hover to `tbody`; cells draw the `rows`, `columns`, `grid`, or `none` dividers, with a separate header-cell separator. Compose rows inside a header, body, or footer; the HTML parser would add an implied `tbody` around bare rows during SSR parsing.
- **TableRow:03.** The API has no named inline examples or associated CLI template. The pinned “Table — Striped Rows” template belongs to Table. The existing Project hours and quarterly grid showcases are browser fixtures, not new TableRow examples.

## Blocked

A literal upstream `TableContext` provider/consumer port needs `src/table/component.rs` and `src/table/table_row.rs`, both outside the assigned paths. The current CSS inheritance covers the visible settings for rows in native sections. The upstream explicit `isHeaderRow` override for marking a row outside `thead` as a header would also need `src/table/table_row.rs`. Selection, virtualization logical indices, pinned cell overlays, and moving dividers are plugin integration, not verified by this follow-up.

## Checks still open

The updated SSR suite checks native header/body/footer composition, parent-owned settings, and unchanged row markup. The Chromium script retains the native row and accessibility-tree checks, and exercises all four divider modes, stripe parity around an inserted detail row, pointer hover on striped and unstriped rows, the table-level hover switch, disabled rows, the header exclusion, and reduced-motion transition behavior. The coordinator still needs to run `cargo test --locked --test table_row` and `node tests/table_row.browser.mjs` against the showcase after regenerating the CSS bundle. Neither suite was run for this follow-up.

Manual screen-reader, physical touch/coarse-pointer, hydration, and visual comparison against published upstream remain open. The checklist remains open.
