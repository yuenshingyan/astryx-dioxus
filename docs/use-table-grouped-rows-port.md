# useTableGroupedRows port

Compared with [Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): the Table API doc, `Table/plugins/groupedRows` implementation and tests, the `TableGroupedRowsTable` CLI template and metadata, and the grouped-row Storybook examples. No existing grouped-row implementation or saved port was found. Group keys are section identities, not visual variants.

## Implemented

- **01–04:** Caller-controlled collapse by group key; native spanning headers with a named chevron button, count and default/custom content; stable caller-provided IDs or positional fallback; explicit group order followed by first-seen order. Column renderers only receive visible real rows. The header row itself has no disclosure role or ARIA state.
- **05:** Returns `{data, plugin, id_key}`. Pass `data` to `Table.data` and `plugin` to the additive `Table.grouped` prop, analogous to the existing tree integration. `id_key` reads the ID that Table data mode already uses, so there is no second key prop to pass. Group headers and real rows are keyed in separate namespaces.
- **06–07:** The hook only groups the supplied slice. The showcase filters, sorts by group and then by the reader's sort key, and takes an accumulating prefix. The final header counts loaded members if the prefix cuts through its section. With the full ordered result available, the optional whole-section cut advances through the final key's remaining members. Keep `group_order` consistent with the primary sort order when appending pages; otherwise a newly loaded section could be placed above earlier pages. Fetching and pagination state remain caller-owned.
- `examples/showcase/use_table_grouped_rows.rs` includes **useTableGroupedRows — Collapsible Groups** (the named upstream template), custom ordering and an initially collapsed custom header, and both prefix-cut modes.

## Verification only (open)

- `tests/use_table_grouped_rows.rs`: section deduplication and ordering, positional and stable IDs, empty/all-collapsed data, and no cell rendering for collapsed members.
- `tests/use_table_grouped_rows.browser.mjs`: native row and spanning-cell semantics, disclosure accessibility tree/name/state, keyboard and pointer toggling with retained keyboard focus, custom header stickiness, and append-only pagination with partial/total counts and existing DOM identity preserved.
- Rust and browser tests were not run in this worktree. Compare the example against the upstream light and dark references, and manually verify screen-reader announcements, RTL, focus-ring paint and horizontal pinning across browsers. The checklist remains open.

## Blocked / compatibility

- Literal upstream `Table.plugins` / `Table.idKey` wiring is not used. Adding a required field to the public Rust `TablePlugins` struct would break existing complete literals, including those in `examples/showcase/use_table_infinite_scroll.rs` and `tests/use_table_infinite_scroll.rs` (outside this assignment). The additive adapter above preserves existing callers. `TablePlugins.infinite_scroll` continues to admit only flat data; the grouped showcase demonstrates pagination at the caller boundary instead.
