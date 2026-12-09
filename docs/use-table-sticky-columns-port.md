# useTableStickyColumns port

Source at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook and tests](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/stickyColumns), [API](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableStickyColumns.doc.mjs), and [Pinned Columns example](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Table/StickyColumnsHookUsage.tsx).

## Implementation

- **01–03:** Pass `use_table_sticky_columns(config)` to `Table::sticky_columns`, like the existing row-index and tree options. The port reads keys from `data-column-key` on a full, unmerged header row instead of React's column definitions. Ordinary rows follow that column order; spanning group/detail rows aren't pinned. Start runs through the furthest matching key, end starts at the earliest matching key, and start wins an overlap. Unknown keys are ignored. `UseTableStickyColumnsConfig::default()` pins nothing.
- **04:** Measure actual column widths in the browser and accumulate logical insets inward from the outermost cell on each side. The seam fades use the existing Table scroll viewport's logical edge state; there is no second scroll listener and no appearance enum or content slot. Unpinning removes the owned cell attributes and offsets. With no active keys, the plugin doesn't observe layout. SSR produces the native table; pinning begins after mount.
- **Named example:** “useTableStickyColumns — Pinned Columns” defaults to Name and Status pinned across a scrollable employee table. The local example also lets callers switch to multi-column start-only, end-only, and empty configurations.

## Verification only (open)

`tests/use_table_sticky_columns.browser.mjs` covers header/body pinning, contiguous runs with unlisted interior columns, cumulative measured insets and remeasurement on resize, LTR/RTL edge geometry, moving center content, shadow direction and visibility at both scroll limits, ordering above scrolling content, clearing/reapplying the config, and the no-overflow case. Run against the showcase with regenerated styles. It was not run in this worktree.

Manual visual comparison remains open for light/dark themes, Safari/Firefox sticky paint, narrow viewports, and the pinned seam with native collapsed dividers, hover/stripe overlays, or long cell text. The seam allows visible overflow for the fade; upstream's custom collapsed-divider synchronization is not ported. The checklist remains open.

## Closure assignment `useTableStickyColumns-closure-01`

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, the saved Git result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the pinned upstream hook,
its tests, and API document. That saved commit changes the Stack Toast verifier,
not this hook; its sticky browser suite matches this assignment's starting suite.
No production code changed: the four pin modes, contiguous ranges, cumulative
insets, and scroll-state seam gating already exist.

- `use_table_sticky_columns_closure` adds
  `empty_config_is_valid_and_preserves_native_cells_without_pinning` and
  `start_end_and_both_configs_preserve_server_rendered_content_until_mount`.
  These cover the public config and native SSR contract, not browser offsets.
- `use_table_sticky_columns.browser.mjs` now compares pin arrays for **every**
  table row, not just the first body row. Sparse reverse-ordered start/end key
  modes assert all pinned cells' physical positions against their cumulative
  logical insets in LTR and RTL, one seam per run, 6px seam width, and
  `pointer-events: none`. Existing checks retain center-content motion,
  resize remeasurement, both-edge scroll-limit shadow states, and clearing pins.
- Only Node syntax, standalone rustfmt, JSON parsing, and diff whitespace checks
  are run here. Cargo and browser execution are deferred to the coordinator.

**BLOCKED — pinned appearance evidence:** no reproducible reference raster captures
or runnable pinned-upstream reference fixture were supplied or found for this hook.
Closing the visual part of requirement 04 requires reference captures from revision
`476a3153417dbf75c565f7df05b0784e94ddd59e` with locked fonts/theme, viewport/DPR,
direction, and scroll position, plus an executable raster comparison against the
same port states. Computed gradient/opacity/geometry assertions above do not prove
pixel parity. No visual, device, or spoken-output verification is claimed.

## Blocked outside the assignment

The shared palette at `assets/styles/theme/tokens.css` does not export upstream `--color-shadow`. The table CSS consumes it if present and falls back to the pinned upstream base tint; adding theme-specific values to that file is outside this assignment. The coordinator regenerates `assets/astryx.css`.
