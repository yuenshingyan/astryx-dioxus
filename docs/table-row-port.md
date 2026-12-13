# TableRow checkpoint

Sources: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/Table/{TableRow.tsx,TableRow.doc.mjs,TableContext.ts,TableCell.tsx,TableHeaderCell.tsx,glidingDivider.ts}`, the `docs/specs/components/Table/TableRow.spec.md` contract, and the CLI template metadata.

## Implemented

- **TableRow:01–02.** Body stripes skip rows marked `data-expansion-panel`. On hover-capable pointers, the hover token replaces the stripe, except on disabled rows (including `aria-disabled="true"`); the background transition uses the shared duration and easing unless reduced motion is requested. These rules use the existing Table-owned CSS selectors, not new row props.

## Verification only

- **TableRow:01.** `src/table/table_row.rs` already renders one native `tr` holding caller-supplied cells, with no independent visual variants or added ARIA role. It forwards native attributes to the row. Without an owning styled Table, it adds no row paint.
- **TableRow:02.** The enclosing Table already supplies the stripe, hover, and divider settings as DOM attributes. The existing selectors scope stripe and hover to `tbody`; cells draw the `rows`, `columns`, `grid`, or `none` dividers, with a separate header-cell separator. Compose rows inside a header, body, or footer; the HTML parser would add an implied `tbody` around bare rows during SSR parsing.
- **TableRow:03.** The API has no named inline examples or associated CLI template. The pinned “Table — Striped Rows” template belongs to Table. The existing Project hours and quarterly grid showcases are browser fixtures, not new TableRow examples.

## TableRow-closure-01 evidence

Upstream `TableRow` reads `TableContext`; the Rust port uses Table-owned DOM attributes and scoped CSS for inherited appearance instead of a row-local variant or a literal Rust `TableContext`. The test-only follow-up keeps that implementation. It does not exercise a caller-supplied `isHeaderRow` override outside `thead`, selection, virtualization indices, pinned overlays, or moving dividers.

- `table_row` (Rust): `table_appearance_does_not_change_native_row_markup` now checks all sixteen Table setting combinations. Only the owning table emits the divider and enabled stripe/hover flags; the exact inner markup is unchanged and places a native row and its cells in each of `thead`, `tbody`, and `tfoot`.
- `table_row` (browser): retains the direct section parents and rowheader/row accessibility-tree assertion. Checks the body and header divider edges, stripe parity around an inserted detail row, pointer hover, the table-level hover switch, disabled rows, header exclusion, and the reduced-motion transition.
- `table_row_closure` (browser): recreates pinned children-mode row paint and cell divider rules as independent native HTML/CSS, using the pinned Neutral light/dark token values recorded in `tests/fixtures/table-row-closure/reference.mjs`. Captures that replay and the trimmed showcase rows through Chromium CDP and requires exact RGBA equality for standalone rows and all sixteen inherited combinations. It checks idle and both body-row hover states. After the Table-closure-37 integration runner hit its 75-second timeout, these cases are batched into seventeen fixed 280x180 tiles in a 1120x900 contact sheet, requiring twelve screenshots across both schemes and reference/port instead of 152 individual screenshots. CDP forces and verifies `:hover` on each tile's selected row for this paint-only comparison; real pointer hit-testing remains in `table_row`. Reference CSS is tile-scoped, unused sheet space has an opaque backing, and pixel mismatch coordinates identify the failing case. Coordinator runtime/timing verification is pending; no timeout increase or retries were added. The styled captures include a header and footer. Both sides use local Figtree, fixed clip geometry, and steady-state paint; this is a source replay, not a published-site capture.
- The pinned `TableRow.doc.mjs` declares a Table subcomponent and has no named inline examples. The source's usage snippet is unnamed. No pinned CLI template `.doc.mjs` references `TableRow` (whole-word scan of 795 files); `TableStripedTable.doc.mjs` declares `exampleFor: 'Table'`.

The coordinator runs the declared Rust/browser suites. This worker did not run Cargo or Chrome. Manual assistive technology and device checks, hydration, and comparison against the published site are not claimed. The checklist remains open.
