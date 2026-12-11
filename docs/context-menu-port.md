# ContextMenu checklist follow-up

Compared `ContextMenu.tsx`, `ContextMenu.doc.mjs`, `ContextMenu.test.tsx`, `useAdaptivePresentation.ts`, `useLongPress.ts`, and the three `ContextMenu/` CLI templates at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The checklist remains open.

## Implemented in the assigned paths

- **01, 06, 07:** Kept right-click/keyboard cursor invocation and added a forced sheet and adaptive policy. Adaptive requires a coarse primary pointer and either width below 768 CSS px or height below 500 CSS px. A stylesheet theme scope can set `--astryx-breakpoint-md` to a positive pixel length. The sheet has a named modal surface, backdrop, focus return and a touch hold path that cancels on movement/lift. Disabled triggers leave browser context events uncanceled. `on_open_change` reports open and close, not submenu transitions.
- **02, 03:** Added optional size (still inherits `SizeProvider`, with medium as the fallback), width (default 160px minimum in the popover; pass `SizeValue::from(240)` for pixels or `SizeValue::from("15rem")` for a CSS dimension), translated default label, inline trigger (`ContextMenuProps::INLINE_TRIGGER`), and caller CSS on the trigger wrapper.
- **04, 05 (compound mode):** Preserved the existing compound content contract and shared action, disabled, icon, destructive, grouping, divider, and submenu rows. The shared submenu controller supports desktop flyouts and sheet drill-in without remounting caller rows.
- **08–10:** Added the named Basic and Bottom Sheet examples and updated the main showcase target to adaptive. The examples use compound equivalents of the pinned templates' data rows and supply visible, keyboard-operable alternatives. Their callbacks report selections, with no clipboard or document access.

## Verification only / still open

- `tests/context_menu.rs`: default and explicit presentation, label, trigger tag/style, size, width and disabled markup. `tests/context_menu.browser.mjs`: desktop cursor placement, held-key activation, focus and action callbacks, forced sheet/AX name, coarse-pointer adaptive width/height/theme cases, touch hold, flyout and drill-in/back, modal keyboard containment, and uncanceled disabled context events. The existing item browser suite now locates the popup separately from the menu list. Rust and browser tests were not run in this worktree.
- Manually verify native disabled context menus, physical touch long-press and scrolling (especially iOS Safari), screen-reader announcements and focus return, and light/dark, forced-colors and compact sheet appearance against upstream. The sheet uses the existing menu row components rather than the upstream data sheet's spacious `List` rows. Drag selection, shared layer-stack parity, paging and label-only typeahead are not addressed by this assignment.

## Closure 05: requirements 05–08

Reviewed the saved queue snapshot at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
its ContextMenu result is `7224453d3d402fd9e4b0caf8d78a62fe219863a0`, already an
ancestor of this worktree. That saved change locates row density on the popup
surface in `context_menu_item.browser.mjs`; it has not been repeated. The recovery
notes contain no additional ContextMenu recovery. Re-read pinned `ContextMenu.tsx`,
`ContextMenu.doc.mjs`, `ContextMenuBasic.tsx` and `ContextMenuBasic.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

No production code changes were needed for the existing compound behavior.
Extended `tests/context_menu.browser.mjs` to assert:

- Disabled native-context dispatch leaves callback history at `[true, false]`.
- The named Basic example's desktop popup starts at the actual right-click point,
  renders Cut/Copy/Paste/Delete and one separator, and selecting Copy closes it.
- Tab from Basic's region reaches its visible alternate dropdown button;
  Enter/End/Enter selects Delete without invoking a context menu.
- Basic's 650×650 coarse-pointer hold opens a modal sheet and selecting Cut closes it.
- A compact-touch tap on the visible Document actions alternate opens its dropdown;
  selecting Rename document reaches the same caller result.

Existing assertions cover disabled row suppression, flyout versus sheet drill-in,
Back, nested selection, and open/close histories. `tests/context_menu_item.browser.mjs`
compares destructive screenshot ink with pinned light/dark capture samples (see
[reference hashes and reproduction](context-menu-item-port.md)); that limited paint
comparison is not Basic visual parity. SSR default-disabled and row-slot assertions
remain in `context_menu` and `context_menu_item`.

Only JavaScript syntax, evidence JSON parsing, and diff whitespace checks were run
locally. Cargo and Chrome execution are deliberately deferred to the coordinator;
none of these behavioral assertions is newly claimed to have passed.

**BLOCKED:** Requirement 05's data-driven nested `items` needs permission to edit
`src/dropdown_menu/component.rs` and `src/dropdown_menu/mod.rs` to expose the shared
renderer. Basic still uses compound rows, not the upstream data-mode sheet List.
Full Basic pinned appearance also needs reproducible pinned desktop-open and
compact-touch-sheet reference captures, an allowed reference-fixture location,
and an actual rendered-output comparison. No full Basic visual comparison,
physical-device check, browser-native menu UI inspection, or spoken-output check
was performed. Parent closure remains with the coordinator.

## Integration repair (closure 05)

The coordinator's `f59621c4` check log passed both focused Rust suites but
failed the new Document alternate scenario: after touch-opening the dropdown,
Home/Enter did not select Rename document. The shared dropdown controller's
pointer-open path does not promise first-row keyboard focus. Changed only the
test to tap the Rename document row using trusted CDP touch events, assert its
label and hit-test visibility, and retain the caller-result and closed-popup
assertions. Basic's separate Tab/Enter keyboard alternative remains unchanged.
No production code changed. JavaScript syntax, JSON parsing and diff whitespace
checks were run; repaired browser execution and Cargo remain with the coordinator.
The data-renderer scope and full Basic visual-reference blockers above remain.

## Closure 09: requirements 09–10

Read `AGENTS.md`, this port inventory, and `docs/queue-recovery.md`; reviewed the
saved ContextMenu result `7224453d3d402fd9e4b0caf8d78a62fe219863a0` recorded in
Git snapshot `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. No additional recovery
is listed. Re-read `ContextMenu.tsx` and both `ContextMenuBottomSheet` and
`ContextMenuShowcase` template TSX/docs directly at pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

The assigned examples already implement forced sheet, visible alternate guidance,
and the adaptive main target. Production code was not changed. Extended the
existing executable `context_menu` browser suite with these observable assertions:

- Bottom Sheet's ordered Rename/Duplicate/Share/Delete labels and exact visible
  alternate-trigger guidance; Tab from its target reaches the nonzero-size
  Document actions button, and Enter/Home/Enter selects Rename and closes it.
- Compact-touch long-press of the forced Document sheet keeps its bottom at the
  viewport edge; selecting Share updates the caller result and closes the sheet.
- Long-press of the **main Showcase** target at 650×650 opens a sheet, renders
  Cut/Copy/Paste, and selecting Cut updates its result and closes it. At 850×650
  with the same coarse pointer, it opens a non-sheet popover instead. Existing
  assertions cover main desktop cursor placement and forced desktop sheet/AX name.

Only Node syntax, evidence JSON parsing, and diff whitespace checks were run.
Cargo and Chrome are intentionally deferred to the coordinator. These added
behavior assertions have not been executed here. No physical-device or spoken
output checks are claimed.

**BLOCKED (pinned appearance for 09–10):** Neither named pattern has reproducible
pinned reference captures here. Need captures of the pinned Bottom Sheet and main
Showcase (desktop-open and compact-touch-open, with theme, viewport, font and
capture procedure recorded), then a rendered-output comparison against them in
`tests/fixtures/context-menu-closure/`. DOM/AX/geometry assertions above are not
visual parity. Upstream data-mode sheet uses `MenuBottomSheetActionList`, whereas
the current examples use compound menu rows; matching that appearance may also
require the shared renderer exposure outside this assignment noted below. No
synthetic/self-generated reference was substituted. Parent closure stays with
the coordinator.

## Blocked by file scope

- **04–05 data mode:** Saved commit `37059e9` exposed the existing DropdownMenu data renderer for reuse. That renderer is now private in `src/dropdown_menu/component.rs`, and must be exposed there and through `src/dropdown_menu/mod.rs`. Both files are outside this assignment. No duplicate renderer was added; `menu_content` remains required. After the shared renderer is exposed, add the `items` alternative and exactly-one validation and switch the named examples to data mode.
- **Public naming:** `src/lib.rs` is outside this assignment. It would need changes to re-export ContextMenu-specific type names, including `ContextMenuTriggerAs`; the existing public `DropdownMenuPresentation` and `ContextMenuProps::INLINE_TRIGGER` can be used with the current props.
