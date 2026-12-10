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

## Closure assignment 01 (requirements 01–04)

Reviewed the pinned hook, API metadata and behavioral tests again at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, plus `docs/queue-recovery.md` and saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That saved commit changes the Stack
Toast verification target only; it contains no grouped-row patch to recover.
No production changes were needed for these four behavioral requirements.

Added `custom_header_receives_each_key_full_count_and_controlled_collapse_state`
to assert all custom renderer arguments for both controlled snapshots, content
after the chevron, visible/hidden members and flattened positional fallback IDs.
Extended `use_table_grouped_rows.browser` to assert that the collapsed header
retains its spanning cell, label/count and chevron with disclosure ARIA only on
the button, and that custom content follows the button. Existing tests cover
stable real-row keys after reorder, explicit/first-seen section ordering, and
keyboard/pointer requests wired to caller-owned collapse state.

Cargo and browser suites were deliberately not run in this assignment; the
coordinator runs them on the combined commit. These are behavioral assertions,
not a pinned screenshot comparison, manual device check or spoken-output claim.
Visual parity and parent closure remain outside this assignment.

## Closure assignment 05 (requirements 05–07)

Re-fetched the pinned `Table/useTableGroupedRows.doc.mjs` and
`Table/plugins/groupedRows/useTableGroupedRows.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; they match the previously saved
references. Reviewed recovery notes and `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the unrelated Stack Toast target fix). No production changes were needed.

- **05 adapter coverage:** `returned_data_plugin_and_id_key_render_only_the_supplied_prefix`
  destructures all three result fields, compares exact caller IDs for empty,
  partial and complete slices, passes data/plugin into Table, and asserts the
  rendered members, headers and loaded counts. This verifies the existing Rust
  adapter, **not literal upstream plugins/idKey prop compatibility**. Requirement
  05 remains blocked for that literal contract: approval for a public Table API
  adaptation and coordinated updates to existing `TablePlugins` callers are
  prerequisites; the current documented adapter is not silently treated as full
  closure.
- **06–07:** Extended `use_table_grouped_rows.browser` to compare exact ordered
  row lists for every raw prefix, including Infra's count changing from 1 to 2.
  Expected lists assert group-primary/name-descending-secondary ordering and the
  filtered manager's absence. Before every append in both modes, the suite saves
  all existing DOM row objects and asserts each remains at the same index. In
  whole-section mode the initial one-row cut yields both Design Systems members,
  and the final cut loads both Infra members together with total count 2.
  The Rust prefix test also verifies that the hook consumes only supplied data
  and preserves caller order rather than secretly sorting/slicing full results.

Checks here: `node --check tests/use_table_grouped_rows.browser.mjs`, standalone
rustfmt check on `tests/use_table_grouped_rows.rs`, JSON parsing and `git diff
--check`. Cargo and browser execution are intentionally left to the coordinator.
No appearance requirement is assigned here; these behavioral tests do not claim
visual parity, manual device coverage, or spoken output. Parent closure remains
with the coordinator.

## Blocked / compatibility

- Literal upstream `Table.plugins` / `Table.idKey` wiring is not used. Adding a required field to the public Rust `TablePlugins` struct would break existing complete literals, including those in `examples/showcase/use_table_infinite_scroll.rs` and `tests/use_table_infinite_scroll.rs` (outside this assignment). The additive adapter above preserves existing callers. `TablePlugins.infinite_scroll` continues to admit only flat data; the grouped showcase demonstrates pagination at the caller boundary instead.
