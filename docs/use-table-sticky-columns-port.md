# useTableStickyColumns port

Source at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook and tests](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/stickyColumns), [API](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableStickyColumns.doc.mjs), and [Pinned Columns example](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Table/StickyColumnsHookUsage.tsx).

## Implementation

- **01–03:** Pass `use_table_sticky_columns(config)` to `Table::sticky_columns`, like the existing row-index and tree options. The port reads keys from `data-column-key` on a full, unmerged header row instead of React's column definitions. Ordinary rows follow that column order; spanning group/detail rows aren't pinned. Start runs through the furthest matching key, end starts at the earliest matching key, and start wins an overlap. Unknown keys are ignored. `UseTableStickyColumnsConfig::default()` pins nothing.
- **04:** Measure actual column widths in the browser and accumulate logical insets inward from the outermost cell on each side. The seam fades use the existing Table scroll viewport's logical edge state; there is no second scroll listener and no appearance enum or content slot. Unpinning removes the owned cell attributes and offsets. With no active keys, the plugin doesn't observe layout. SSR produces the native table; pinning begins after mount.
- **Named example:** “useTableStickyColumns — Pinned Columns” defaults to Name and Status pinned across a scrollable employee table. The local example also lets callers switch to multi-column start-only, end-only, and empty configurations.

## Verification only (open)

`tests/use_table_sticky_columns.browser.mjs` covers header/body pinning, contiguous runs with unlisted interior columns, cumulative measured insets and remeasurement on resize, LTR/RTL edge geometry, moving center content, shadow direction and visibility at both scroll limits, ordering above scrolling content, clearing/reapplying the config, and the no-overflow case. Run against the showcase with regenerated styles. It was not run in this worktree.

Manual visual comparison remains open for light/dark themes, Safari/Firefox sticky paint, narrow viewports, and the pinned seam with native collapsed dividers, hover/stripe overlays, or long cell text. The seam allows visible overflow for the fade; upstream's custom collapsed-divider synchronization is not ported. The checklist remains open.

## Blocked outside the assignment

The shared palette at `assets/styles/theme/tokens.css` does not export upstream `--color-shadow`. The table CSS consumes it if present and falls back to the pinned upstream base tint; adding theme-specific values to that file is outside this assignment. The coordinator regenerates `assets/astryx.css`.
