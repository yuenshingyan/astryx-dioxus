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

**02–03:** Rust currently exposes `TableSelectionSummary`, not the shared `TableSelectionState` (`selected_keys`, `selected_count`, `has_selection`, `clear_selection`), and Table takes caller-provided children rather than a plugin configuration. The showcases use explicit checkbox cells; they cannot demonstrate the real `selection_config` → Table plugin and `selection_state` → toolbar pairing. That port needs changes outside this assignment: `src/table/table_selection_toolbar.rs`, `src/table/component.rs`, `src/table/mod.rs`, and `src/lib.rs`, plus upstream-owned modules at `src/table/plugins/mod.rs`, `src/table/plugins/selection/mod.rs`, `src/table/plugins/selection/use_table_selection_state.rs`, and `src/table/plugins/selection/use_table_selection.rs`. Preserve compatibility with existing `TableSelectionSummary` consumers or obtain approval before breaking the API.

## Verification pending

`tests/table_selection_toolbar.rs` covers omission at zero, default/custom copy, all three surfaces, and size inheritance by both actions. `tests/table_selection_toolbar.browser.mjs` covers accessible names and keyboard clear, logical positioning in LTR/RTL, in-flow and sticky placement, the app count vs. loaded row checkboxes, page selection and exclusions, exact archive payloads, focus retention on the same scope button, and complete clearing across pages. Focused Rust and browser tests were not run in this assignment.

Published visual comparison (including narrow widths and sticky paint) and manual assistive-technology checks remain open. Focus after Clear removes the focused control is a known upstream gap with no agreed destination; this change tests retention across scope switches, not restoration after Clear. The checklist remains open.
