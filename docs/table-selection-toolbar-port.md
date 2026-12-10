# TableSelectionToolbar checkpoint

Source reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Table/TableSelectionToolbar.{tsx,doc.mjs}`, `docs/specs/components/Table/TableSelectionToolbar.spec.md`, `Table/plugins/selection/useTableSelection{,State}.tsx`, and `Section/Section.doc.mjs`. The toolbar has no standalone template metadata directory. The related Table templates and their metadata are `TableBulkActionsTable` (“Table: Bulk Actions”) and `TableFloatingBulkActionsTable` (“Table: Floating Bulk Actions”) under `packages/cli/assets/templates/blocks/components/Table/`.

## Existing behavior; verification only

- **01:** `sm`/`md`/`lg` size cascades through Toolbar to actions and the clear button. The default is `sm`; surfaces are `section`, `transparent`, and `muted` (default).
- **02, summary behavior:** The existing `TableSelectionSummary` renders nothing at zero, shows the caller's count otherwise, and calls the caller to clear the complete selection.
- **04:** Toolbar owns the logical-start and end slots. The defaults remain `Bulk actions`, `{count} selected`, and `Unselect All`, with caller overrides for the label, count content, and clear label.
- **05, component behavior:** `style` is the Rust counterpart to the upstream caller's `xstyle` for placement. Nothing injects the toolbar into Table or makes it sticky by default.
- **07:** Confirmed the family metadata and template names above from the pinned tree; no metadata files were added.

## Showcase additions

- **05, 07:** In-flow and floating adaptations of the named Table templates. The floating scroll region applies its own sticky inset and reserves the toolbar's space while it is hidden. Both examples compose the toolbar as a sibling of the table's scroll wrapper.
- **06:** “Select every matching row across server pages” uses simulated server pages and an app-owned selection enum: explicit picks or all query matches minus exclusions. Only loaded selected keys reach the visible table cells, while the toolbar sees the app-calculated total. Clearing resets both modes. The same button beside Archive switches scopes in either direction. Archive hands explicit keys or the query plus exclusions to a mock request boundary; the example displays the would-be request and makes no network call.

## Blocked shared API

**02–03:** [`use_table_selection_state`](use-table-selection-state-port.md) now supplies shared `TableSelectionState`; the toolbar accepts its summary through `TableSelectionSummary::from(state)` without changing the existing prop. The showcases still render explicit checkbox cells. In flat data mode, the separate [Table selection plugin](use-table-selection-port.md) can consume `selection_config` for `TableDataRow` via `Into::into`; the toolbar continues to consume `selection_state`.

## Closure follow-up: TableSelectionToolbar-closure-01

Reviewed the saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(which changes the Stack Toast verification target, not this toolbar) and
`docs/queue-recovery.md` before adding tests. Re-read the pinned toolbar source,
API doc, component spec, and selection-state helper at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.
No production changes were needed for assigned requirements 01–04.

- `every_size_surface_pair_cascades_to_product_and_clear_actions` checks all
  nine size/surface pairs and both product and clear button sizes.
- `shared_state_pairs_plugin_rows_with_complete_toolbar_count_and_clear`
  passes the helper's config to the real Table selection plugin and its state
  through the toolbar summary adapter. It checks exact complete keys, count,
  presence, one selected loaded row, and clearing both loaded and out-of-view
  keys through the toolbar callback. A fresh controlled render checks zero
  count, false presence, no selected row and no toolbar.
- `caller_labels_and_rich_or_empty_count_content_are_preserved` checks custom
  accessible/clear labels and rich or empty count rendering without fallback
  count text. Existing tests cover default English labels and zero omission.
- `table_selection_toolbar` browser assertions now check `sm/muted`,
  `md/section`, and `lg/transparent`, action size inheritance, product actions
  in the start slot and count then clear at the end. Existing LTR/RTL geometry,
  cross-page counts/exclusions and keyboard complete-clear assertions remain.

Verification run locally: standalone rustfmt on the new Rust suite and
`node --check tests/table_selection_toolbar.browser.mjs`. Cargo and browser
execution are intentionally deferred to the coordinator; these assertions have
not been executed here. No manual device or spoken-output checks were made.

Integration repair: the coordinator reported E0282 in the closure suite's
controlled setter callback. Annotated its argument with the existing public
`TableSelectionUpdate` type; no production code or assertions changed.
Standalone rustfmt, JSON parsing of the evidence manifest, and `git diff --check`
passed locally. Cargo and browser execution remain deferred to the coordinator.

Integration browser repair: `assertToolbarContract` now reads `data-variant`
from the toolbar's enclosing `.astryx-section`, which owns the surface, while
continuing to read `data-size` from the toolbar row. The integration checkpoint
reported all six focused Rust tests passing; its browser run stopped because
the old assertion read a nonexistent row variant. No production changes were
needed. `node --check tests/table_selection_toolbar.browser.mjs`, evidence JSON
parsing, and `git diff --check` passed locally after this repair. Browser
execution and Cargo remain deferred to the coordinator as requested.

**BLOCKED — pinned appearance:** no reproducible reference captures of the
pinned TableSelectionToolbar and matching Rust screenshot comparison fixture
are available. Closing appearance requires pinned upstream captures with
viewport, theme, font, selected state and size/surface metadata, and an
executable image comparison against matching Rust captures. DOM attributes
and slot geometry are behavioral evidence, not visual parity evidence.

## Verification pending

`tests/table_selection_toolbar.rs` covers omission at zero, default/custom copy, all three surfaces, and size inheritance by both actions. `tests/table_selection_toolbar.browser.mjs` covers accessible names and keyboard clear, logical positioning in LTR/RTL, in-flow and sticky placement, the app count vs. loaded row checkboxes, page selection and exclusions, exact archive payloads, focus retention on the same scope button, and complete clearing across pages. Focused Rust and browser tests were not run in this assignment.

Published visual comparison (including narrow widths and sticky paint) and manual assistive-technology checks remain open. Focus after Clear removes the focused control is a known upstream gap with no agreed destination; this change tests retention across scope switches, not restoration after Clear. The checklist remains open.
