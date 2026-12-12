# TableHeader checkpoint

`src/table/table_header.rs` renders one native `thead` with the `astryx-table-header` styling target, forwards native attributes and events, and adds no default styles or ARIA roles. In children mode, the caller owns the header rows and cells. Use CSS classes and inline declarations in place of StyleX `xstyle`. The root composes its target with caller classes and emits one `style` attribute for the `style` prop and forwarded declarations, in that order, so the HTML parser does not discard forwarded styling as a duplicate attribute.

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TableHeader.tsx` (`c147d056f2af298e4a6fcefc897024ef480c1459`), `TableHeader.doc.mjs` (`378d7014810c9fb45eac76a84e8664c7c6d6e3b5`), and `TableHeader.spec.md` (`88949434dc2bf1127eaf4e38b8b9d5aa8e82ed0e`). The pin has no named inline example or template metadata for TableHeader itself. The local Project status showcase uses children-mode `Table` with a caller-styled `TableHeader`, `TableRow` and scoped `TableHeaderCell`s, then a separate `TableBody`.

Focused native checks passed: `cargo test --offline --locked --test table_header --test table --test table_header_cell --example showcase` (11 tests and showcase compilation), `cargo fmt --check`, and `python3 scripts/bundle_styles.py --check`. SSR verifies the native sections, class and style composition, and caller attribute forwarding.

## TableHeader:03 — column-generated headers

At the pin, `packages/core/src/Table/BaseTable.tsx` resolves explicit columns first, otherwise infers columns from data via `columnUtils.ts`, then applies column plugins. It generates a `TableHeader` with one row of header cells when the resolved columns are nonempty, independently of whether body rows exist. The pinned TableHeader spec assigns data mode to Table, not to the `thead` wrapper.

The saved tree at `f8e2af30` contained no column-generated header, and the prior audit could not modify `src/table/data.rs`. This assignment permits that change. Pass `columns: Vec<TableColumn>` to `Table` alongside `data` or `shared_data`; Table builds one native header row with scoped column headers from the definitions in positional order. Neither data struct's fields changed, and an explicit data header still takes precedence. Column inference is not attempted: Rust rows hold positional `Element`s, not keyed records.

The showcase includes a generated Project status table alongside the caller-composed one. The `table_header` and `table_body` Rust suites assert section order, labels and scopes, header generation for empty data, compatibility with explicit headers and children mode, and omission when no columns are supplied. The `table_header` browser suite checks native section nesting and the generated column headers' names in the accessibility tree. Execution is deferred to the coordinator. These checks cover behavior and semantics, not pinned visual parity or manual assistive technology.
