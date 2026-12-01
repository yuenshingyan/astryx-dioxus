# TableCell standalone checkpoint

`src/table/table_cell.rs` renders a native `td` with the `astryx-table-cell` styling target and no default styles or ARIA role. It forwards native attributes and events, including spans, and exposes the header references and finite scope values as props. Use a native header cell when header semantics are needed.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/{TableCell.tsx,TableCell.doc.mjs,TableContext.ts,Table.tsx,useTableCellStyles.ts}`, `docs/specs/components/Table/TableCell.spec.md`, and the CLI component-template tree.

## Verification only

- **TableCell:01.** The native `td` already accepts arbitrary children and adds no variant or role. Where upstream reads `TableContext`, the port uses direct Table/section/row selectors in `assets/styles/components/table.css` to supply token-based padding, body font size, and dividers. A cell in a plain native table gets no Table treatment. The same stylesheet already applies the Table-owned vertical alignment and text-overflow settings.
- **TableCell:02.** Compact, Balanced, and Spacious, and Rows, Columns, Grid, and None, are settings on `Table`, not on `TableCell`. Row rules are omitted at the section's last row; column rules are omitted at the row's last cell and use the logical inline end.
- **TableCell:03.** The pinned English API has no named inline examples; the implementation's `@example` is an unnamed markup snippet. The pinned template tree has no TableCell directory or Table-family metadata associated with TableCell. No new showcase was added: the existing Project hours and quarterly grid showcases cover standalone and in-Table composition.

## Blocked source parity

- The pinned theming contract reflects inherited `data-density` on the cell itself. The Rust port applies the correct CSS treatment but only reflects density on the `table` element. Per-cell reflection requires changes to `src/table/component.rs` and `src/table/table_cell.rs`, both outside the assigned paths. This is not a request for a local density prop.

Container insets, glide dividers, and cell context-menu actions are outside these checklist items and were not addressed.

## Checks

At the standalone checkpoint, the five standard Rust checks and Chrome checks for native cell semantics and header references passed. Those results predate this follow-up.

`tests/table_cell.rs` adds SSR coverage for rich content and native data-cell markup under all 12 parent appearance combinations, alongside the existing native relationship and attribute assertions. `tests/table_cell.browser.mjs` adds standalone computed-style parity with a plain `td` and exercises all combinations on the existing quarterly grid in LTR and RTL. It checks themed padding, body font and border tokens, and suppression of rules at the last row and column. It changes the parent DOM settings to test the cascade; it does not exercise a reactive prop update. The existing native header-reference and accessibility-tree assertions remain.

The coordinator still needs to run `cargo test --locked --test table_cell` and `node tests/table_cell.browser.mjs` against the showcase. Published visual comparison and manual screen-reader verification of header announcements remain open. The migration checklist remains open.
