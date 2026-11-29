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

## Blocked by file scope

- **04–05 data mode:** Saved commit `37059e9` exposed the existing DropdownMenu data renderer for reuse. That renderer is now private in `src/dropdown_menu/component.rs`, and must be exposed there and through `src/dropdown_menu/mod.rs`. Both files are outside this assignment. No duplicate renderer was added; `menu_content` remains required. After the shared renderer is exposed, add the `items` alternative and exactly-one validation and switch the named examples to data mode.
- **Public naming:** `src/lib.rs` is outside this assignment. It would need changes to re-export ContextMenu-specific type names, including `ContextMenuTriggerAs`; the existing public `DropdownMenuPresentation` and `ContextMenuProps::INLINE_TRIGGER` can be used with the current props.
