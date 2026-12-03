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
