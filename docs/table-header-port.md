# TableHeader checkpoint

`src/table/table_header.rs` renders one native `thead` with the `astryx-table-header` styling target, forwards native attributes and events, and adds no default styles or ARIA roles. The caller owns the header rows and cells. Use CSS classes and inline declarations in place of StyleX `xstyle`. The root composes its target with caller classes and emits one `style` attribute for the `style` prop and forwarded declarations, in that order, so the HTML parser does not discard forwarded styling as a duplicate attribute.

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TableHeader.tsx` (`c147d056f2af298e4a6fcefc897024ef480c1459`), `TableHeader.doc.mjs` (`378d7014810c9fb45eac76a84e8664c7c6d6e3b5`), and `TableHeader.spec.md` (`88949434dc2bf1127eaf4e38b8b9d5aa8e82ed0e`). The pin has no named inline example or template metadata for TableHeader itself. The local Project status showcase uses children-mode `Table` with a caller-styled `TableHeader`, `TableRow` and scoped `TableHeaderCell`s, then a separate `TableBody`.

Focused native checks passed: `cargo test --offline --locked --test table_header --test table --test table_header_cell --example showcase` (11 tests and showcase compilation), `cargo fmt --check`, and `python3 scripts/bundle_styles.py --check`. SSR verifies the native sections, class and style composition, and caller attribute forwarding.

## TableHeader:03 — verification only

At the pin, `packages/core/src/Table/BaseTable.tsx` resolves explicit columns first, otherwise infers columns from data via `columnUtils.ts`, then applies column plugins. It generates a `TableHeader` with one row of header cells only when the resolved columns are nonempty, independently of whether body rows exist. The pinned TableHeader spec assigns data mode to Table, not to the `thead` wrapper.

The Rust Table now has a flat data mode. `tests/table_footer.rs` covers an explicitly supplied header followed by the generated body, and `tests/table_body.rs` covers data with no supplied header. Neither verifies column-driven generation. The existing `tests/table_header.rs` and `tests/table_header.browser.mjs` check caller-supplied header markup and native DOM/accessibility semantics, not generation. There is no named TableHeader example to add.

## TableHeader:03 — blocked

`src/table/data.rs` owns data-mode section construction and is outside the assigned paths. `TableData` has positional cell contents and an optional caller-rendered `header`, but no column definitions or field keys. It forwards that header unchanged; positional cells alone cannot supply the upstream column labels. The Table-owned data API needs a column input and must generate the native section there; a showcase that manually supplies a header would not satisfy this item.

Once implemented, focused SSR coverage should check ordered column headers, a header with columns but no body rows, and omission when no columns resolve. No Rust or browser checks were run for this audit. Browser hydration, visual parity, and manual screen-reader checks remain open, as does the checklist item.
