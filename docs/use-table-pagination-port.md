# useTablePagination closure-05 recovery

Source inspected: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`packages/core/src/Table/plugins/pagination/useTablePagination.tsx` and
`packages/core/src/Table/useTablePagination.doc.mjs`.
Read `AGENTS.md`, `docs/table-port.md`, and `docs/queue-recovery.md`.
Saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` only changes Stack Toast
verification. Saved tip `c105df66` contains the pagination implementation but adds
an incompatible required field to `TablePlugins`; that field is not recovered.

## Compatible recovery

The hook and layout remain with their upstream Table pagination owner.
`use_table_pagination(UseTablePaginationConfig)` returns a typed `TablePagination`
plugin, not rows or a fetching operation. Compose it through the new Table-owned
`TablePaginationLayout { plugin, Table { ... } }` wrapper. No existing public
struct, including `TablePlugins` and generated `TableProps`, gains a field.
Existing exhaustive `TablePlugins { infinite_scroll: None }` literals remain valid
and are exercised by the rendering fixture and showcase.

- **useTablePagination:05:** Config construction defaults `page_size` to 10.
  Positive caller-supplied numeric choices are item counts, passed to the existing
  Pagination selector independently of its medium visual size. The showcase uses
  7, 10 and 11, records size callbacks before page-reset callbacks, and deliberately
  retains all 13 caller-owned rows. The browser suite asserts `size:11,page:1`,
  both selectors' updated value, and unchanged `md` control density.
- **useTablePagination:06:** Default label is `Table pagination`. Both-position
  controls suffix default and custom labels with `(top)` / `(bottom)`. Rust checks
  exact names and order around the native table. Browser checks names in both DOM
  and the browser accessibility tree; this is not a spoken-output assertion.
- **useTablePagination:07 (partial; BLOCKED):** Typed headless composition is
  recovered and tested, with no data slicing or fetching. However the literal
  upstream `plugins.pagination` slot is not provided. Adding it to the current
  public `TablePlugins` would violate the explicit no-new-fields constraint.
  Prerequisite: coordinator approval of a compatible extensible Table plugin API
  (and any necessary public API migration), or approval that the Table-owned
  layout adapter satisfies this requirement. The wrapper does not claim literal
  plugin-slot parity.

## Verification boundary

Declared executable Rust suites: existing `table`, recovered/extended
`use_table_pagination`. Browser suite: `use_table_pagination`, mounted from the
Table showcase. The coordinator must run these suites on the combined commit.
No Cargo, Chrome, service, device check, or screen-reader session was run here.
Local syntax/format checks: `node --check tests/use_table_pagination.browser.mjs`,
standalone `rustfmt --edition 2024 --check` on changed Rust files, JSON parsing,
and `git diff --check`.

## Integration assertion repair

The coordinator's integration run at `0464eed6` passed five pagination tests but
failed `both_default_names_are_distinct_and_numeric_options_are_item_counts`:
its text-only `>7</option>` count included each selector's disabled placeholder,
which also displays the current size. The repaired test isolates each of the two
selectors, excludes the empty-value placeholder, and checks exactly two choices
in caller order with values and labels 7 and 11. Production code is unchanged.
Standalone rustfmt, browser syntax, evidence JSON parsing and diff whitespace
checks were rerun; Cargo and Chrome remain unrun per assignment instructions.
The coordinator must rerun the declared executable suites. The requirement 07
approval blocker above is unchanged.

No pinned appearance requirement is assigned here and no visual parity is claimed.
Logical spacing uses the pinned `--spacing-2` token in the Table-owned layout;
no stylesheet or generated bundle is changed. The earlier saved patch's broad
visual/selection/cursor example claims are not verification evidence for this
recovery. Pinned appearance would require reproducible upstream captures and an
actual raster comparison. Parent closure remains with the coordinator.
