# useTableTreeState port notes

Source: Astryx [`useTableTreeState.tsx`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/tree/useTableTreeState.tsx), its [English docs](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableTreeState.doc.mjs), and [`TableTreeTable`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Table/TableTreeTable.tsx), at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implementation

- `use_table_tree_state` lives beside `use_table_tree_data`, as upstream. It owns expansion and returns depth-first visible rows and a ready tree plugin config. Build `TableDataRow`s from `visible_data` using the same IDs. Collapse removes rows from the rendered list; lift persistent edits above that list and key them by row ID.
- `TableTreeIdKey` accepts a named property or a typed ID function (numeric IDs are stringified). Rust has no property reflection: `TableTreeIdProperties` and `TableTreeChildren` expose the named properties, and an absent children property is an empty slice. The default children name is `children`. Missing, blank, and duplicate IDs are errors rather than ambiguous Table keys.
- `TableTreeOwnership` represents either local state seeded by an iterable or a caller-owned set with a required change handler. Controlled mode has no default field, so the default cannot affect it. In either mode the callback can trigger caller-owned loading; `is_item_expandable` can enable an unloaded parent or suppress an existing branch's disclosure.
- Apply the sortable hook per sibling group with `config.sort_siblings = Some(Box::new(|siblings| sortable.apply_sort(siblings)))`. Do not sort the flattened output. Use cheaply cloneable row handles if cloning a row would otherwise copy its entire subtree.
- The aggregate ignores unrelated IDs and includes expandable rows under collapsed parents. Use `state.expand_all_control()` to opt into the tree plugin's header control. The named showcase **useTableTreeData: Tree Table** includes this control and an optional cell-local draft to illustrate unmounting.

## Verification only / open

The existing tree plugin owns flat-mode pass-through, column selection/fallback, indentation tokens (`sm`/`md`/`lg` use spacing-3/4/6), and disclosure markup. The state hook adds no visual variant or CSS. SSR regressions exercise identities, flat output, ownership and callbacks, lazy data arrival, sibling sorting, aggregate states, and config forwarding. The browser regression checks default computed indent, row/header toggles, descendant expansion memory, and draft remount. Rust and browser tests await coordinator execution. Visual comparison of the named example with pinned upstream and a manual keyboard/assistive-technology smoke check remain open.

## Closure assignment useTableTreeState-closure-01

Reviewed the saved tree-state notes and tests at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and the pinned hook and English prop documentation above.
The saved commit itself changes queue-verifier scripts, not this hook. Current production
behavior already implements requirements 01–04; no production changes were needed.

Extended `tests/use_table_tree_state.rs` to exercise the untouched default `children` key,
string-returning ID function, duplicate iterable defaults deduplicating into a set, and
caller-owned child loading inside the notification in both ownership modes. The flat-data
fixture now contains genuinely flat rows rather than hiding nested data behind an absent
children key. Existing numeric/property ID and per-sibling `apply_sort` assertions remain.

Local verification: standalone rustfmt and `git diff --check` only. Cargo and browser
execution are intentionally deferred to the coordinator. No appearance claim is made by
this behavioral assignment; computed-style/DOM assertions are not visual comparisons.

### Integration assertion repair

The coordinator reported seven passing Rust tests and one failed disclosure-count
assertion at integration checkpoint `fba8fd3ad43d36c2acd638b0fc03adfacfc4ab85`.
`default_children_key_supports_string_function_ids_and_iterable_defaults` renders
no header cells, so its only expanded disclosures belong to parent rows 3 and 1.
Corrected the expected count from three to two; the depth-first row, deduplicated
ID-set, and aggregate-state assertions remain unchanged. Rechecked the pinned
upstream hook and prop docs; no production change is needed. Local verification
for this repair: standalone rustfmt and `git diff --check`; Cargo and Chrome
remain unrun by instruction.

## Closure assignment useTableTreeState-closure-05

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, the saved port notes and tests
at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the pinned upstream hook
and English documentation linked above. Production already implements 05–07;
no production or stylesheet changes were needed.

- **05:** Existing `sortable_state_only_reorders_siblings_and_indent_reaches_the_selected_column`
  asserts spacing-3/4/6 at depth two and the selected cell text. Added
  `default_tree_presentation_uses_medium_indent_and_first_column` to assert the
  untouched default decorates only the first cell of every row, uses spacing-4
  at depths one and two, and does not use spacing-3/6.
- **06:** Existing `default_is_read_once_and_all_commands_aggregate_hidden_branches`
  asserts exact depth-first visible IDs, expansion sets, callback sets, and
  None/Indeterminate/All states, including hidden expandable descendants and
  irrelevant IDs. The returned tree config is passed directly through the tree
  plugin and rendered by these tests. Flat data separately asserts None and no
  tree markup.
- **07:** Added `collapsed_subtrees_are_absent_from_rendered_rows_not_css_hidden`
  to assert two versus five rendered rows and absence/presence of both cells of
  every descendant over two expand/collapse cycles. Existing
  `tests/use_table_tree_state.browser.mjs` asserts the old draft DOM node is
  disconnected, reopening creates a different input, and its value and
  cell-local draft flag reset. Persistent state must be lifted above visible
  rows and keyed by row ID, as documented in the implementation section.

No additional visual variant is introduced or claimed. These are behavioral
assertions, not screenshot comparisons or evidence of pinned appearance parity.
Local checks: standalone rustfmt, browser-script syntax, JSON parsing, and diff
whitespace checks. Cargo and Chrome execution are deferred to the coordinator;
no manual device or spoken-output check is claimed.

## Blocked items

None in the assigned scope. The existing standalone tree-data showcase is unchanged.
