# Row virtualization closure recovery audit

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
