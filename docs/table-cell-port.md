# TableCell standalone checkpoint

`src/table/table_cell.rs` renders a native `td` with the `astryx-table-cell` styling target and no default styles or ARIA role. It forwards native attributes and events, including spans, and exposes the header references and finite scope values as props. Use a native header cell when header semantics are needed.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/{TableCell.tsx,TableCell.doc.mjs,TableContext.ts,Table.tsx,useTableCellStyles.ts}`, `docs/specs/components/Table/TableCell.spec.md`, and the CLI component-template tree.

## Verification only

- **TableCell:01.** The native `td` already accepts arbitrary children and adds no variant or role. Where upstream reads `TableContext`, the port uses direct Table/section/row selectors in `assets/styles/components/table.css` to supply token-based padding, body font size, and dividers. A cell in a plain native table gets no Table treatment. The same stylesheet already applies the Table-owned vertical alignment and text-overflow settings.
- **TableCell:02.** Compact, Balanced, and Spacious, and Rows, Columns, Grid, and None, are settings on `Table`, not on `TableCell`. Row rules are omitted at the section's last row; column rules are omitted at the row's last cell and use the logical inline end.
- **TableCell:03.** The pinned English `TableCell.doc.mjs` has no examples entry; the implementation's `@example` is an unnamed markup snippet. The pinned Git tree has no TableCell template path, and a whole-word search for `TableCell` across all 795 `*.doc.mjs` files under `packages/cli/assets/templates/` found no matches. For example, Grid Dividers and Rich Cell Content both declare `exampleFor: 'Table'`. No new named showcase was added.

## Broader source differences outside this assignment

The pinned theming contract reflects inherited `data-density` on the cell itself. The Rust port applies the CSS treatment through the `table` attribute but does not reflect it on the cell. This is not a local density prop. Per-cell reflection, container insets, glide dividers, and cell context-menu actions are outside these checklist items and were not changed.

## Checks

At the standalone checkpoint, the five standard Rust checks and Chrome checks for native cell semantics and header references passed. Those results predate this follow-up.

`tests/table_cell.rs` adds SSR coverage for rich content and native data-cell markup under all 12 parent appearance combinations, alongside the existing native relationship and attribute assertions. `tests/table_cell.browser.mjs` adds standalone computed-style parity with a plain `td` and exercises all combinations on the existing quarterly grid in LTR and RTL. It checks themed padding, body font and border tokens, and suppression of rules at the last row and column. It changes the parent DOM settings to test the cascade; it does not exercise a reactive prop update. The existing native header-reference and accessibility-tree assertions remain.

`tests/table_cell_closure.browser.mjs` generates PNG captures from an independent HTML/CSS replay of the pinned `TableCell.tsx`, `table.stylex.ts`, `Table.tsx`, and children-mode `BaseTable.tsx` styles. It resolves the pinned spacing, body size, border width, and Neutral palette independently of the port CSS and uses the showcase's local Figtree face on both sides. The matched captures isolate the Project hours cell and a reflowed 2×2 subset of the quarterly body (no Table header, scroll wrapper, or caller minimum width). The test checks that the tables fit, that the references are distinct within each scheme, and that they are not blank, then compares every RGBA pixel for standalone and all 12 parent density/divider combinations in light and dark. This is a scoped source replay, not a comparison of the full published Table example.

The coordinator still needs to run `cargo test --locked --test table_cell` and `node tests/table_cell.browser.mjs` / `node tests/table_cell_closure.browser.mjs` against the showcase. No manual device or screen-reader check was performed. The migration checklist remains open.
