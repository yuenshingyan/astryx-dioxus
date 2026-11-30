# useTableFilterState checkpoint

Reviewed the [hidden-from-overview API doc](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableFilterState.doc.mjs) and the pinned Table filtering plugin sources: `useTableFilterState.tsx`, `useTableFilterState.test.tsx`, `useTableFiltering.tsx`, and `index.ts` under `packages/core/src/Table/plugins/filtering/`.

## Implemented

- **01:** `use_table_filter_state` exposes a reactive read-only column-key map and stable `on_filter_change` and `clear_all` callbacks. Updates insert or replace one value without disturbing other keys; `None` removes the key. `clear_all` empties the map, including seeded filters. The map represents upstream `undefined` values by omitting the key.
- **02:** `None` starts empty; `Some(map)` seeds the first render only. There is no controlled mode, visual variant, or named upstream example for this hook. The supplemental “useTableFilterState — Managed Filters” showcase demonstrates both starts using caller-composed filtering controls and Table rows.

## Verification only — pending

- `tests/use_table_filter_state.rs` covers both starts, mount-only seeding, text/numeric/list values, consecutive changes, overwrite, removal of present and absent keys, clear-all, and callback stability across rerenders.
- `tests/use_table_filter_state.browser.mjs` checks the showcase's input values and rendered rows on mount, after editing the seeded filter, and after clearing it, including independence of the two instances.
- Rust and browser suites were not run in this worktree. No standalone hook visual comparison applies. The showcase's keyboard interaction and presentation have not been manually checked.

## Blocked integration

The separate `useTableFiltering` plugin is not present. A direct handoff to that consumer cannot yet be verified; its upstream-owned Rust path would be `src/table/plugins/filtering/use_table_filtering.rs`. This assignment does not add that plugin or change Table's plugin admission. The checklist remains open.
