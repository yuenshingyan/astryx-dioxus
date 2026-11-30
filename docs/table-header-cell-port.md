# TableHeaderCell standalone checkpoint

`src/table/table_header_cell.rs` renders a native `th` with the `astryx-table-header-cell` styling target. It forwards native attributes and events, shares `TableCellScope` with TableCell, and adds no default styles or ARIA role.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Table/TableHeaderCell.tsx` (`50d7054158f35ffb5633af1ca7103c929cc581f8`) and its spec (`cb2a9f35bec722dec14d42e454334adfe6e63cac`). There is no standalone catalog template. The existing native-table showcase demonstrates row and column headers. Table’s stylesheet already supplies density padding, header treatment, dividers, and visual truncation to its own cells. Per-cell density reflection and container-edge insets remain open. Keyboard-only cut-heading help needs integration with the shared Text/Tooltip presentation and a reliable Table membership signal; the current public props also do not expose typed context-menu actions.

All five standard Rust checks passed. SSR verified the native markup, all four scope values, and caller attribute forwarding. Chrome verified native scope and row and column header roles in the accessibility tree. TableCell, TableHeader, and showcase navigation regressions passed. Published visual parity and manual assistive technology were not verified. The migration checklist remains open.

The attribute-composition follow-up keeps the theme target when callers spread a `class` onto the cell and combines inline declarations into one `style` attribute, in prop-then-spread order. SSR covers the native header, explicit associations and sort state, and a caller-owned button with no additional cell tab stop. A synthetic Dioxus event verifies that a bubbling key reaches the caller’s header listener; it does not verify browser keyboard activation, raster output, or screen-reader speech.

## Assignment audit: verification only

- **TableHeaderCell:01:** The existing native `th` renders caller children with no independent visual variants. The Table-scoped CSS, not a cell prop, supplies padding, semibold secondary text, and borders. The block-end header rule is unconditional inside a Table, even with `dividers: None`. The column rule applies only with Columns or Grid and is omitted on the last cell. A standalone header cell receives no Table treatment.
- **TableHeaderCell:02:** Compact, Balanced, and Spacious and the four divider modes are already parent choices. `tests/table_header_cell.rs` covers the rendered Table settings and native header content for all 12 combinations. `tests/table_header_cell.browser.mjs` exercises the parent-driven cascade on the existing quarterly table and compares a standalone header with a plain `th`. It checks logical padding, token-based weight and color, and both divider edges; the existing native scope and accessibility tree checks remain.
- **TableHeaderCell:03:** The pinned English component doc has no named inline examples, the source's `@example` is an unnamed markup snippet, and the pinned template tree has no TableHeaderCell directory or Table-family `exampleFor: 'TableHeaderCell'` entry. Existing Table examples belong to Table or its plugins; no new named example was added.

The expanded SSR and browser assertions were not run in this assignment. Published visual comparison and manual screen-reader checks remain open.

## Blocked source parity and out-of-scope work

Per-cell `data-density` reflection is part of the pinned theming contract, but the current Rust Table only reflects density on the table element. Matching that contract requires editing `src/table/table_header_cell.rs` and providing the parent density from `src/table/component.rs`; neither file is assigned. Container bleed/edge compensation also needs parent integration in `src/table/component.rs`. Cut-heading tooltips and typed context-menu actions are outside the three assigned checklist items and were not changed.
