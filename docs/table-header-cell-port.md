# TableHeaderCell standalone checkpoint

`src/table/table_header_cell.rs` renders a native `th` with the `astryx-table-header-cell` styling target. It forwards native attributes and events, shares `TableCellScope` with TableCell, and adds no default styles or ARIA role.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Table/TableHeaderCell.tsx` (`50d7054158f35ffb5633af1ca7103c929cc581f8`) and its spec (`cb2a9f35bec722dec14d42e454334adfe6e63cac`). There is no standalone catalog template. The existing native-table showcase demonstrates row and column headers. Table’s stylesheet already supplies density padding, header treatment, dividers, and visual truncation to its own cells. Per-cell density reflection and container-edge insets remain open. Keyboard-only cut-heading help needs integration with the shared Text/Tooltip presentation and a reliable Table membership signal; the current public props also do not expose typed context-menu actions.

All five standard Rust checks passed. SSR verified the native markup, all four scope values, and caller attribute forwarding. Chrome verified native scope and row and column header roles in the accessibility tree. TableCell, TableHeader, and showcase navigation regressions passed. Published visual parity and manual assistive technology were not verified. The migration checklist remains open.

The attribute-composition follow-up keeps the theme target when callers spread a `class` onto the cell and combines inline declarations into one `style` attribute, in prop-then-spread order. SSR covers the native header, explicit associations and sort state, and a caller-owned button with no additional cell tab stop. A synthetic Dioxus event verifies that a bubbling key reaches the caller’s header listener; it does not verify browser keyboard activation, raster output, or screen-reader speech.

## Assignment audit: verification only

- **TableHeaderCell:01:** The existing native `th` renders caller children with no independent visual variants. The Table-scoped CSS, not a cell prop, supplies padding, semibold secondary text, and borders. The block-end header rule is unconditional inside a Table, even with `dividers: None`. The column rule applies only with Columns or Grid and is omitted on the last cell. A standalone header cell receives no Table treatment.
- **TableHeaderCell:02:** Compact, Balanced, and Spacious and the four divider modes are already parent choices. `tests/table_header_cell.rs` covers the rendered Table settings and native header content for all 12 combinations. `tests/table_header_cell.browser.mjs` exercises the parent-driven cascade on the existing quarterly table and compares a standalone header with a plain `th`. It checks logical padding, token-based weight and color, and both divider edges; the existing native scope and accessibility tree checks remain.
- **TableHeaderCell:03:** The pinned English component doc has no named inline examples, the source's `@example` is an unnamed markup snippet, and the pinned template tree has no TableHeaderCell directory or Table-family `exampleFor: 'TableHeaderCell'` entry. Existing Table examples belong to Table or its plugins; no new named example was added.

`tests/table_header_cell_closure.browser.mjs` captures the standalone and Table-styled headers and compares every RGBA pixel against `tests/fixtures/table-header-cell-closure/reference.mjs`. That independent, offline replay resolves the pinned StyleX rules and Neutral palette without using the port's CSS or tokens. The same fixed viewport, local Figtree font, and caller text are used on both sides. The styled capture isolates the first two header cells, varies only the parent density/divider settings, and covers light and dark in LTR and RTL. Rows and None share a header raster, as do Columns and Grid: the bottom border is unconditional and only the latter pair draw the interior column border.

The source audit at the pinned revision also checked all 795 CLI template `.doc.mjs` files for the standalone name `TableHeaderCell` and found no matches. `TableGridDividersTable.doc.mjs` declares `exampleFor: 'Table'`.

The SSR and Chrome suites are declared for the coordinator; they were not run in this assignment. The raster test compares a pinned source replay, not a published-catalog screenshot. No manual device or screen-reader checks were performed.

## Out-of-scope source parity

The Rust Table reflects `data-density` on the table rather than the cell. Per-cell density reflection, container bleed/edge compensation, cut-heading tooltips, and typed context-menu actions are outside the assigned visual and example requirements and were not changed.
