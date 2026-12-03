# Row virtualization closure recovery audit

## Follow-up assignment `useTableRowsVirtualization-closure-05`

Status: **BLOCKED**. Requirements `useTableRowsVirtualization:05` and
`useTableRowsVirtualization:06` remain open; this is not parent closure.

Re-read `AGENTS.md`, `docs/queue-recovery.md`, the saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the pinned hook, consumer docs and
normative module spec at `476a3153417dbf75c565f7df05b0784e94ddd59e` (paths below).
The saved result changes Stack Toast verifier scripts only. Current
`src/table/component.rs` and `src/table/data.rs` still render all data rows and
have no row virtualization capability, range/gap planner, effective-pitch state,
row measurement or virtual full-table metadata. Neither
`src/utils/use_table_rows_virtualization.rs` nor its JS runtime exists. Full
rendering today is not evidence of the unequal-height *fallback* from admitted
windowing. No production change or placeholder test was added.

- **05 — missing behavior and verification:** pinned FR17 adopts a common measured
  row height within 0.75 CSS px when cells/row numbers do not overflow, retains the
  declared minimum, and warns once per adopted pitch in development. Range, gaps,
  total extent and first-visible anchor must all use that effective pitch.
  Unequal heights must release fixed constraints and render every logical row.
  There is no admitted virtualized state against which to test these transitions.
  Needed browser assertions: bounded equal-height rows before/after 200% text or
  zoom while scrolled; measured pitch equals range/gap/extent pitch; preserved
  first-visible key/fraction; one development warning per pitch; unequal-height
  transition mounts all rows without fixed constraints or clipping. No such test
  currently exists, and ordinary table geometry assertions do not substitute.
- **06 — partial legacy evidence only:** existing Rust suite `table`, test
  `table_keeps_native_structure_and_names_its_scroll_region`, asserts native
  tbody/tr/td nesting and table/viewport names. Existing browser suite `table`
  asserts six native rows in the grid example, compact padding/borders,
  horizontal scrolling, focus gating and named AX `group`/`table` nodes. Neither
  asserts virtual header/data `aria-rowindex`, full `aria-rowcount`, hidden native
  spacer rows, or their behavior after scrolling. Needed tests must compare
  mounted indices to the complete logical dataset (including headers), exclude
  gaps from accessible data, and retain native semantics rather than introduce
  grid navigation or live announcements. The API must add no visual variant enum;
  current Table enums are pre-existing appearance controls, not hook variants.
  The pinned consumer boundary is explicit: mounted rows retain native semantics
  and full-table positions; unmounted rows are **not promised screen-reader
  discovery**. No manual AT or spoken-output claim is made.

**Exact prerequisite:** coordinator-supplied compatible shared viewport/content
geometry subscription, or authorization to extend
`src/hooks/use_scrollable_area.rs` and `src/hooks/use_scrollable_area.js`, which are
outside this assignment's allowlist. The existing internal mount-handler API
exposes no geometry subscription to Table. The pinned FR11/PR4 shared-owner rule
precludes implementing a second Table-local observer/scroll owner as a workaround.
A Table-owned admitted row-window implementation with fixed-content validation,
canonical logical metadata, measurement and anchor support is also required
before 05/06 integration tests can execute against a real virtualized path.

No pinned appearance comparison is claimed: reproducible pinned reference
captures and an executable output comparison remain prerequisites for any such
claim. No Cargo, Chrome, background service, manual device or spoken-output checks
were run. Declared existing executable regression suites are Rust `table` and
browser `table`, deferred to the coordinator; their assertions above are not
new passing results or row-virtualization closure evidence.


Assignment: `useTableRowsVirtualization-closure-01`. Status: **BLOCKED**, not migrated or verified.

## Sources and recovery reviewed

Read `AGENTS.md`, `README.md`, `docs/table-port.md`, `docs/queue-recovery.md` and the adjacent column virtualization recovery audit. Read the hook, consumer documentation and normative specification directly from `meta/astryx` at pinned commit `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/Table/plugins/virtualization/useTableRowsVirtualization.ts`
- `packages/core/src/Table/useTableRowsVirtualization.doc.mjs`
- `docs/specs/components/Table/plugins/virtualization/useTableRowsVirtualization.spec.md`

Requested saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast verification scripts. It contains no row virtualization implementation. Queue history `e090485c582eb7cbb25f31fadb7ae3d348cb2bba` records `worker exited with code 143`, not a saved implementation. Git history for `src/utils/use_table_rows_virtualization.rs` contains no recoverable port. The column recovery `307902af` is a separate column-only implementation, not a row capability to recover.

## Current implementation and assigned requirements

Inspected `src/table/component.rs`, `src/table/data.rs`, `src/hooks/use_scrollable_area.rs`, `src/hooks/use_scrollable_area.js`, `tests/table.rs` and `tests/table.browser.mjs`. The requested row hook, runtime, showcase and focused suites are absent. Table has no `virtualization`, `id_key` or `scroll_wrapper` prop. Data rows contain already-constructed `Vec<Element>` cells; their `id` field supplies ordinary row keys, with index fallback for invalid IDs. No fixed-content admission or pre-cell window plan exists.

| Requirement | Inspection result and missing assertions/comparisons |
| --- | --- |
| `useTableRowsVirtualization:01` | No geometry config exists to validate. Required tests must reject zero, negative, NaN and infinite sizes; compare actual row pitch against the declared minimum across density/border modes; and assert text/control dimensions do not shrink. Existing browser `table` compares compact padding to 4px/8px and grid borders to 1px, not a virtual row pitch. |
| `useTableRowsVirtualization:02` | Table currently requests inline-only shared scrolling. There is no seed window, measured range or header/chrome subtraction. Required SSR tests must assert the derived seed count; browser tests must compare parent height, viewport height and mounted range before/after resize with header/chrome included. Existing tests do not verify these outcomes. |
| `useTableRowsVirtualization:03` | No opaque capability or explicit identity selector is available. Full data renders unconditionally, which is not proof of no-height admission fallback. Required tests must compare bounded rendering in fixed/relative/flex-min-height-zero parents against all-row rendering without bounded height, while retaining complete data, columns and plugins on Table. |
| `useTableRowsVirtualization:04` | No supported/fallback admission distinction exists. Required tests must first assert bounded flat single-line rendering, then assert complete rendering and absence of gaps/fixed constraints for wrap, arbitrary renderer, nonflat model, missing/duplicate identity and custom wrapper cases. Unconditional current full rendering cannot establish this contract. |

## Exact prerequisite

Coordinator authorization to extend the shared geometry owner in `src/hooks/use_scrollable_area.rs` and `src/hooks/use_scrollable_area.js` (outside this assignment's allowlist), or a coordinator-supplied compatible implementation there, is required. The current hook returns only a mount handler, exposes no measured viewport/content subscription, and internally owns its scroll listener, ResizeObserver and pending frame. Its containment config is one boolean for both axes. Pinned FR11/PR4/DEC-5 require shared both-axis geometry, inline containment/block allowance and one coordinated viewport scroll subscription; a Table-local duplicate detector would violate those ownership requirements. No independent observer/scroll owner or new ownership abstraction was introduced to bypass that prerequisite.

After that prerequisite, the missing Table-owned capability, explicit identity admission, fixed-content representation and pre-cell planner still need implementation and focused SSR/browser coverage; this audit does not mark any requirement complete. Existing rich `Element` cells must remain compatible; no breaking data API replacement is authorized by this audit.

## Verification limits

Existing executable suites declared for coordinator regression checking: Rust `table` and browser `table`. Rust `table_keeps_native_structure_and_names_its_scroll_region` asserts native tbody/tr/td nesting, compact/grid attributes and labels. Browser `table` compares compact padding/borders, horizontal scrolling, conditional viewport focusability and AX group/table names. Neither suite verifies row virtualization. No noncompiling or placeholder tests were added against absent APIs.

Cargo, Chrome, services, manual device checks and spoken-output checks were not run. No reproducible pinned reference captures or image-comparison test exists for virtual rows, so no pinned appearance claim is made. Parent closure remains with the coordinator.
