# Column virtualization closure recovery audit

Assignment: `useTableColumnsVirtualization-closure-01`. Status: **BLOCKED**, not migrated or verified.

## References inspected

- Pinned upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Table/plugins/virtualization/useTableColumnsVirtualization.ts`, its specification in `docs/specs/components/Table/plugins/virtualization/`, and `packages/core/src/Table/useTableColumnsVirtualization.doc.mjs`.
- `AGENTS.md`, `docs/table-port.md`, and `docs/queue-recovery.md`.
- Requested saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast verification scripts. It does not contain the column port.
- Queue history `944f41f9` reports two passing historical SSR tests followed by interrupted browser verification, not closure. The referenced worktree no longer exists.
- The recoverable implementation is in `307902af`, with SSR correction `09c413e0`. Its port notes, capability representation, SSR suite, browser suite, and current Table were inspected through Git. These commits are not incorporated in this worktree.

## Current state and recovery prerequisites

Current `src/table/component.rs` has no `virtualization` or `id_key` prop. The column hook, column runtime, showcase fixture and focused suites are absent. Existing `tests/table.rs` checks native nesting, density/divider attributes and accessible naming only; it does not establish any of the four assigned requirements.

The saved SSR test `the_seed_plans_native_cells_not_the_table_width` asserts a 1200px floor independent of a 250px seed, mounted full-table column indices, absent off-window values, and native hidden spacer counts. `wide_or_invalid_seed_and_unsupported_modes_render_full_data` asserts all 24 data cells and absent window metadata for wide/invalid seeds and unsupported modes. These are historical assertions, not executable tests in the present checkout.

The saved browser suite compares the measured 410px viewport against a 120px seed, 1800px scroll width and 100px column width; retains the exact focused button across scrolling; releases it on focus transfer/departure; compares anchor offsets after reorder/resize/hide/pin; and checks full mounting at 1900px. It was interrupted historically and ends with a stray standalone `EOF` identifier. It must be repaired and executed after recovery. It performs no reference-image comparison, so it supplies no pinned appearance evidence.

Before completing this assignment, recover and reconcile `307902af` and `09c413e0` with current Table selection, resizing, filtering and header generation; do not overwrite those newer APIs from the old snapshot. For requirement 02, supply the separately owned row virtualization capability and its integration: `src/utils/use_table_rows_virtualization.rs` (outside this assignment) is absent. The saved capability accepts exactly one column capability and cannot express `[rows, columns]`. Its notes also identify shared geometry integration in `src/hooks/use_scrollable_area.rs` and `src/hooks/use_scrollable_area.js`, outside the allowed paths. Coordinator recovery/authorization of those prerequisites is needed before a faithful combined implementation can be verified. No alternative ownership abstraction was introduced.

## Verification

No production changes or noncompiling tests were added. `table` remains an existing executable Rust and browser suite, but neither verifies column windowing. Cargo, Chrome, services, manual device checks and spoken-output checks were not run. No visual parity or requirement closure is claimed. The coordinator retains parent closure.

## Assignment 05 recovery audit

Assignment: `useTableColumnsVirtualization-closure-05`. Status: **BLOCKED** for requirements 05–08. This is an audit of the current checkout, not evidence that the historical port is installed.

Read the pinned hook, specification and consumer documentation directly from `meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The specification's FR11/FR13 and AR1/AR2 and the consumer documentation explicitly establish the four assigned contracts. Reviewed saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, `307902af`, and corrected SSR suite at `09c413e0` before considering recovery.

A concrete recovery conflict requires a coordinator/API decision: current public `TableColumn` has `key: String` and `header: Element`, with no width. The saved port requires `header: String` and a mandatory `width: f64`. Replacing the type would break current callers, discard rich headers, and require edits to callers outside this assignment's allowlist. Approval is required before that breaking API change; alternatively, the coordinator must supply a compatible Table-owned column-floor representation and reconcile the saved port with current header, selection, filtering and resize integration. The current Table also has no `virtualization`, `id_key` or `scroll_wrapper` props. Do not add tests against nonexistent public APIs or interpret unconditional full rendering as successful fallback admission.

| Requirement | Current evidence and missing verification |
| --- | --- |
| `useTableColumnsVirtualization:05` | Current `TableData::into_sections` fully renders cells; no window plan exists. Historical `the_seed_plans_native_cells_not_the_table_width` checks a single native header, two flat text rows, off-window omission and equal full-table indices across header/body. It is absent from this checkout. Recover compatible production code before making that focused test executable. |
| `useTableColumnsVirtualization:06` | Historical `wide_or_invalid_seed_and_unsupported_modes_render_full_data` checks 24 body cells, no `aria-colcount`, no `aria-colindex`, and no gap cells for wrap, custom component, duplicate row/column IDs, missing identity key, nonflat rows, spanning header, wider minimum and custom wrapper. It cannot compile against the current Table API and is not installed or declared as an executable suite. |
| `useTableColumnsVirtualization:07` | Existing Rust `table_keeps_native_structure_and_names_its_scroll_region` asserts native tbody/tr/td nesting and labels. Existing browser `table` asserts AX roles `group` and `table`, both named `Grid dividers`. Neither verifies mounted windowed cells or full-table column positions. Historical SSR assertions check `scope="col"`, `aria-colcount="12"`, repeated full-table `aria-colindex`, and inaccessible native gaps; those remain unverified here. No discovery claim is made for unmounted columns. |
| `useTableColumnsVirtualization:08` | No capability exists to toggle or update. Historical browser assertions compare exact viewport and focused-control object identity after the seed changes, preserve scroll offset 1050, and require new viewports and scroll offset zero when toggling capability; the suite also ends in a stray `EOF` identifier. Recovery must repair it and extend removal-side focus-reset coverage. The pinned hook's config has only `initialViewportWidth`, not a visual variant/size enum. This source observation is not verification of a Rust API. |

No focused tests were added because the prerequisite production API is absent and restoring the saved representation would require unapproved breaking changes. Existing executable suites are `table` (Rust) and `table` (browser); they are regression coverage only, not closure evidence. No Cargo or Chrome was run. No reference-image comparison exists and no pinned visual parity is claimed. Parent closure remains with the coordinator.
