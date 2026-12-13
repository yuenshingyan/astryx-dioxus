# useTableSelection port

Reviewed upstream at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Table/useTableSelection.doc.mjs`, `Table.tsx`, and `plugins/selection/useTableSelection{,-perf.test,.test,State}.tsx` under the same Table directory. Selection belongs to the Table selection plugin, not to the checkbox primitive or the selection toolbar.

## Implementation

- **01–03:** `use_table_selection(TableSelectionCallbacks { ... })` supplies the flat data-mode Table's `selection` prop. Queries describe the rendered state, and row/header callbacks request the next state without mutating caller selection. All-selected takes precedence over mixed; an omitted mixed query is false. Nonselectable rows keep an empty leading cell; disabled rows reuse CheckboxInput's focusable `aria-disabled` behavior. Bulk scope is caller-owned.
- **04–05:** The selected row always carries `aria-selected="true"` and `data-selected="selected"`. An inline `--color-accent-muted` wash (also replayed by pinned cells) takes precedence over normal row-background CSS; set `has_row_highlight: Some(false)` to leave background ownership with the caller. The hidden label uses the supplied identity or “Select row,” and the header uses “Select all rows.” Dioxus uses a stable reactive config handle, scoped header context, and per-row/header memos instead of React's external store and imperative row refs. Row attributes are also available in SSR.
- **06–07:** Both named examples are in the Table showcase. The named-checkbox example shows selected IDs and a frozen/omitted row. The opt-out keeps the open detail row visibly distinct from selected rows, using the same controlled callbacks and the fallback label.

Pass a `TableRow` inside the data header for the generated header cell. Children mode and non-flat data models are not admitted. Callbacks receive `TableDataRow`, the existing Rust Table data type; applications can resolve a domain row by its stable ID.

## Verification only (existing behavior)

No changes to `use_table_selection_state`'s selection rules or CheckboxInput's controlled/native synchronization. The helper's existing `selection_config` for `TableDataRow` converts to `TableSelectionCallbacks`, preserving bulk rules and offering optional label/wash customization before building the plugin.

`tests/use_table_selection.rs` covers native structure, mixed state, named/fallback labels, disabled/omitted rows, selected attributes with and without the wash, and state-helper integration. `tests/use_table_selection.browser.mjs` exercises the accessibility tree, checkbox column width, keyboard/pointer activation, mixed-to-all-to-none transitions, unaffected input identity and focus, live wash changes, and detail-panel background independence. The coordinator runs these tests and regenerates the stylesheet. No browser or Rust build was run in this assignment.

## Open manual checks

Compare the two examples with upstream in light/dark themes; check sticky-cell wash and forced-colors presentation, and verify checkbox/selection announcements with a screen reader. The browser regression checks input identity, not exact component render counts. The checklist remains open.

## Closure follow-up: useTableSelection-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the commit itself changes queue-verifier scripts), `docs/queue-recovery.md`,
and the pinned upstream `useTableSelection.tsx` and `useTableSelection.doc.mjs`.
Requirements 01–04 already exist; no production changes were needed.

- `use_table_selection_closure` adds SSR assertions for omitted/false/true
  indeterminate queries, all-selected precedence, default enabled/selectable
  rows, default/explicit wash, and semantic selection after opting out.
- `use_table_selection` now explicitly counts the default row checkboxes.
- `use_table_selection.browser` adds row deselect/reselect requests (checking
  that other row identities stay unchanged), and compares computed backgrounds
  before/after a conflicting user stylesheet and after wash opt-out/restoration.
  Existing assertions cover disabled/omitted rows and mixed/all/none transitions.

Only `rustfmt --edition 2024` on the changed Rust tests, `node --check` on the
browser suite, and `git diff --check` were run locally. Rust and browser suites
are declared for coordinator execution; Cargo and Chrome were not run.

## Closure follow-up: useTableSelection-closure-05

Reviewed the same saved result and recovery notes above. Downloaded the pinned
`plugins/selection/useTableSelection.tsx` and `useTableSelection.doc.mjs` again
and byte-compared them with the saved upstream sources; both match. Requirements
05–07 already exist, so production code and showcase remain unchanged.

- `selection_prepends_native_cells_and_renders_controlled_attributes` now asserts
  named native labels, one hidden native label per selectable row, and no
  fallback name when `get_row_label` is supplied.
- `state_helper_defaults_and_opt_out_preserve_selection_in_flat_data_only` now
  also asserts hidden native labels for all default-name controls.
- `use_table_selection.browser` now associates each native input with its own
  named/fallback label, checks hidden-label markers, and observes Bob's row for
  zero DOM mutations during Alice's keyboard toggle (also retaining input
  identity and focus). This verifies independent DOM updates, **not exact
  component render counts**; the latter remains unverified.
- The same browser suite now exercises the no-wash header's all/none callbacks,
  asserting both native checkbox and `aria-selected` transitions while comparing
  computed open/closed-detail backgrounds and preserving Bob's open panel.

Local checks: `rustfmt --edition 2024 tests/use_table_selection.rs`,
`node --check tests/use_table_selection.browser.mjs`, and `git diff --check`.
Cargo and Chrome were not run, as required; executable suites are declared in
`docs/closure-evidence/useTableSelection-closure-05.json` for the coordinator.
No visual parity or spoken-output claim is made, and parent closure is unchanged.

## Integration repair: useTableSelection-closure-05

The coordinator reported two failures at integration checkpoint `27852d23`:
the global `data-label-hidden` counts were doubled because CheckboxInput marks
both its row wrapper and its native label. The assertions now use
`hidden_label_count` to inspect only native `<label>` opening tags, keeping the
expected one label per selectable row and four labels including the header.
This fixes test scope rather than changing production markup or weakening the
hidden-label contract. Evidence wording now names the scoped assertion.

Re-read the recovery notes, saved result, current selection implementation, and
pinned upstream source/doc before this repair. Local checks: standalone rustfmt,
JavaScript syntax, evidence JSON parsing, and diff whitespace only. Cargo and
Chrome remain unrun for coordinator execution.

## Blocked items

Pinned appearance is not established by these behavioral/cascade assertions.
A reproducible light/dark upstream reference capture at
`476a3153417dbf75c565f7df05b0784e94ddd59e` and an actual image-output comparison
against the port are prerequisites to claiming visual parity. No manual device
or spoken-output verification is claimed. Parent closure remains coordinator-owned.
