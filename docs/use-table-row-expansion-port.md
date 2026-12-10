# useTableRowExpansion closure-05 audit — BLOCKED

Assignment: `useTableRowExpansion-closure-05` (requirements 05–08 only).
Pinned upstream: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/Table/plugins/rowExpansion/useTableRowExpansion.tsx`,
`packages/core/src/Table/useTableRowExpansion.doc.mjs`, and
`docs/specs/components/Table/plugins/rowExpansion/useTableRowExpansion.spec.md`.
Read these sources, `AGENTS.md`, `docs/queue-recovery.md`, and the current Table
port notes before this audit. No production behavior was changed.

## Recovery findings

The requested saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
changes only Stack Toast verification. It contains no row-expansion fix.
Historical contributions do exist: `6d55b667` adds the detail plugin,
`27c8dffa` repairs its listener/viewport wiring, and `6895a336` repairs numeric
SSR colspan assertions. Their port notes explicitly leave requirement 07
blocked on shared AnimatedLayout. Queue result `839d0496` records only
`worker exited with code 143`; it is not successful verification.

In this worktree, `src/table/plugins/row_expansion/`, its public exports,
`examples/showcase/use_table_row_expansion.rs`, and both
`tests/use_table_row_expansion` suites are absent. Table has no expansion prop
or detail-plugin integration. `src/utils/use_animated_layout.rs` is also absent.
The saved suites are therefore **not** declared executable here. Recovering
and reconciling the base hook belongs with the base/parent integration rather
than reproducing it in this remaining-requirements audit.

## Assigned requirements

- **05 — BLOCKED:** Pinned `ExpansionChevron` resolves action wording in the
  rendered control's translation context; `getRowLabel` is trimmed identity,
  not a verb or key. Omitted/blank values yield `Expand row` / `Collapse row`.
  Saved `localizes_chevron_identity_but_keeps_menu_action_generic` asserts
  `Réduire Ada`, generic blank-label expansion, and a generic menu action;
  `controlled_keys_insert_native_detail_rows_and_span_utility_columns` asserts
  omitted-label generic names. These tests are historical, not installed or run.
  Prerequisite: recover the base plugin and its Table/export integration, then
  extend tests to cover named expansion/collapse and blank fallback in both
  states, including provider locale updates around Table only.
- **06 — BLOCKED:** The pinned chevron and generic right-click action call the
  same controlled `onToggle(key)`. Detail panels suit order details, forms,
  charts, and nested tables with their own columns. Child rows sharing the
  parent columns use `useTableTreeData` plus `useTableTreeState`, not panels.
  Prerequisite: recover base plugin/menu wiring and its browser fixture; assert
  chevron open/close and right-click Expand/Collapse panel presence against the
  same row key. Existing Table native-markup checks do not exercise this.
- **07 — BLOCKED:** The shared AnimatedLayout dependency is missing. The pinned
  hook measures before changes, glides subsequent rows/content and dividers,
  and plays panel entrance on that motion. Without a handle it jumps; reduced
  motion fades in place on touch and is immediate with a mouse. Column/grid
  dividers bypass coordinated motion. Prerequisite: land the separately owned
  shared motion handle/runtime (saved notes identify
  `src/utils/use_animated_layout.rs`) before wiring it into the recovered plugin.
  Require browser animation/geometry assertions across these modes and
  reproducible pinned reference captures plus actual output comparisons for
  appearance. No reference capture/comparison is available in this audit;
  DOM presence or computed styles alone would not prove visual parity.
- **08 — BLOCKED:** The saved `MasterDetailOrderRows` has a controlled HashSet,
  stable order IDs, customer-name identity, `OrderDetails`, and Table expansion
  wiring, but is absent from the current showcase. Prerequisite: recover that
  example with the base hook and register it in `examples/showcase/table.rs`.
  Assert Ada's named control toggles only order A-104's details, collapses via
  both supported actions, and preserves another order's independently expanded
  state. No current runnable fixture verifies this recipe.

## Executable regression suites and limits

Existing Rust suite **table** includes
`table_keeps_native_structure_and_names_its_scroll_region`: it asserts native
row/cell nesting, the named viewport/table, compact density and grid attributes.
Existing browser suite **table** compares the quarterly table's scrollability,
six rows, compact padding, grid borders and focus gating against an explicit
expected array, checks group/table AX names, and asserts no JS exceptions.
These are executable base-Table regression suites, **not** evidence that
requirements 05–08 pass. No new hook test was installed against a nonexistent
API; source-text assertions would not establish runtime behavior.

Local checks: evidence JSON parsing, `node --check tests/table.browser.mjs`, and
`git diff --check`. Cargo, Chrome, runtime suites and background services were
not run, per assignment. No pinned visual parity, manual device checks or
spoken output is claimed. The coordinator owns suite execution and parent
closure. Evidence: `docs/closure-evidence/useTableRowExpansion-closure-05.json`.
