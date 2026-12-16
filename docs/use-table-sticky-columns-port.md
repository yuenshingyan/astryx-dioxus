# useTableStickyColumns bounded verification

Compared with Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`Table/plugins/stickyColumns/useTableStickyColumns.tsx`, its tests,
`Table/useTableStickyColumns.doc.mjs`, shared color tokens, and the CLI
`Table/StickyColumnsHookUsage` implementation/doc. Core/Neutral palette and
recipe files were checked against pinned GitHub blob metadata.

## Existing implementation and recovered work

`use_table_sticky_columns(config)` returns the configuration accepted by
`Table::sticky_columns`. The existing adapter reads `data-column-key` from a
full, unmerged header row. Ordinary rows follow that order; spanning/short rows
are not column rows. Start wins an overlap. Unknown keys do not match columns.
`UseTableStickyColumnsConfig::default()` is an empty no-op.

The employee recipe was already mounted through `examples/showcase/table.rs`.
An initial assumption that registration was missing was incorrect: the existing
compiled browser suite passed. No registration repair was needed or claimed.
The original saved result and later applied closure
`86dd9b4f182a7d4393b43c21b1fc1f90568a3f7c` remain historical records, not current
runtime proof. Its two SSR tests and stronger all-row/LTR/RTL assertions were
recovered without removing existing assertions or changing tolerances.

## Corrections under existing owners

- `src/table/plugins/sticky_columns/sticky_columns.js` previously used transformed
  bounding-rectangle widths as CSS-pixel insets. A separately compiled, unchanged
  main-based controller produced **25px and 31.25px gaps** between pinned neighbors
  under `scale(1.25)`. It now reads untransformed border boxes from its existing
  ResizeObserver. New anchors wait for their first measurement. Logical size
  mapping respects the table and cell writing-mode axes. Stop/re-enable clears
  cached measurements along with observer and cell ownership.
- The same controller previously trimmed keys. It now matches strings literally,
  like upstream. A separate original-controller probe failed to pin a header
  keyed by one space. Unicode and whitespace key changes now independently trigger
  recalculation, without another configuration change masking the mutation.
- `assets/styles/theme/tokens.css` now exports pinned `--color-shadow` values:
  Core's light/dark tint and Neutral's black palette values with `1A`/`4D` alpha.
  Table consumes the shared token instead of a literal fallback. The generated
  bundle was regenerated. No cascade order, API, owner boundary or dependency
  changed.

The hook still shares Table's scroll-state controller. It does not add a second
scroll listener or write Rust state on scroll. Existing plugin/controller Rust
code and the original recipe remain unchanged.

## Executed detail contract

| ID | Observable evidence |
| --- | --- |
| `useTableStickyColumns:01` | Sparse/reverse-ordered/duplicate start keys pin the entire prefix across every header/body row. Actual LTR/RTL edge geometry and cumulative insets are checked. Rust column reorder changes the matching run. |
| `useTableStickyColumns:02` | Sparse end keys pin the entire suffix with accumulated inward insets, independently of key-list order, in LTR and RTL. Overlap resolves to start. |
| `useTableStickyColumns:03` | Empty default configuration preserves native SSR content and mounts with no sticky observers or owned attributes. Both/start/end/clear/re-enable work. Unknown keys remain unmatched. Literal whitespace keys work when present. Clear and unmount disconnect observers and remove owned cell state. |
| `useTableStickyColumns:04` | Actual header/body widths, live resize, contiguous transformed pins, fixed edges with moving center content, native wheel scrolling without caller rerender, 6px noninteractive seam gradients, scroll-edge opacity, z-order and no-overflow state are checked. All visible seams resolve pinned Core/Neutral tints in light/dark. No appearance enum or content slot was introduced. |

`tests/use_table_sticky_columns_closure.rs` covers SSR only, not mounted pinning.
The regular showcase browser suite and isolated `table_sticky_columns` example
execute the compiled public plugin/Table path. Both URLs are mandatory.
The lifetime suite checks actual Rust configuration/data changes, DOM boundary
mutations, AX naming, retained detached-cell cleanup, observer reuse and remount.
Queued old-observer callbacks are explicitly simulated, not native deliveries.

Coordinator-local verification passed: 17 focused/related SSR tests, 87 library
units, 22 doctests, two compiled desktop browser suites, strict focused
native/WASM lint/build, native/WASM no-default checks, styles/format and 21 runner
regressions. Browser: `Chrome/159.0.8154.107`; existing 75-second suite budgets.
Planning verification and exact source/log hashes are recorded in the receipt.
The isolated main-based candidate separately passed all fourteen selected checks,
with 80 library units and 19 main-compatible planning regressions. See its
[publication receipt](prerequisite-implementation/useTableStickyColumns-publication.json).

Read-only review identified the coordinate/key bugs and a mutation-test false
positive. Both bugs were corrected; mutation checks now first prove no match,
then change only header metadata. The review is not independent runtime proof.
The initial reorder expectation and an erroneous test-expression invocation are
retained as harness failures, not production failures. The actual coordinate/key
regressions were separately reproduced against an unchanged compiled controller.

## Limits and remaining gates

- This is a bounded native-HTML adapter, not full Table plugin parity. It measures
  rendered widths rather than upstream column-floor/proportional/windowed logical
  extras. Upstream plugin identity, synthetic/windowed-column admission, full
  composition and collapsed/gliding divider synchronization remain outside this
  closure. No new implementation of those owners was introduced. Like upstream's
  logical inset declarations, placement follows the cell's own axes. Shared
  table/cell axes are verified; table-relative placement with cell-local opposite
  direction or orthogonal writing-mode overrides is not claimed.
- DOM-inserted boundary rows do not prove a Rust merged-row API. Some configuration
  controls use programmatic `click()` and DOM focus. Native CDP text/wheel input
  is not physical hardware. AX naming is not speech.
- Independent original paint, light/dark raster comparison, Safari/Firefox,
  device/screen-reader and hydration evidence remain open. Existing geometry
  tolerances and comparators were not weakened. Stylesheet/media-only direction
  changes without observed attribute/size changes remain unverified.
- Unrelated ButtonGroup half-gap and ProgressBar idle-layout failures remain
  unresolved and were not rerun.

Four detail requirements are verified: **2,268 → 2,264 open**. The full migration
parent remains unchecked. The isolated candidate passed both exact-head full CI
events on their first attempts and verified main integration in
[PR #500](https://github.com/yuenshingyan/astryx-dioxus/pull/500):
**213 → 214/261 integrated**. [Publication proof](use-table-sticky-columns-integration.json)
records head/tree/CI/ancestry. Full Rust tests, all-target Clippy and WASM passed
remotely for this candidate. Unrelated unpublished Layer/private research work
was excluded and is not covered by that full-suite claim.
