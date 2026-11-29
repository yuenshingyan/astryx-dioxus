# CommandPaletteList port notes

Compared `packages/core/src/CommandPalette/{CommandPaletteList.tsx,CommandPaletteList.doc.mjs,CommandPalette.tsx,CommandPaletteContext.ts}` and both `packages/cli/assets/templates/blocks/components/CommandPaletteList/` templates at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implemented

- **02:** Restored the shared results surface from saved commit `bb1b524`, preserving the current local palette's empty messages. Results expose a named listbox linked to the combobox. When a query finds nothing, the same scroll container and ID remain, but the listbox role, accessible name, and input references are absent.
- **03:** `CommandPaletteList — Item States` uses real items to show normal, highlighted, selected, and disabled options in a flat list.
- **04:** `CommandPaletteList` composes Navigation and Actions groups inside a standalone scrollable list, with Search Files highlighted. Both examples use Toast for command previews.

## Existing behavior / verification only

- **01, 02:** The standalone component already accepts caller-owned item, group, and empty-state children, defaults its accessible name to `Commands`, and has no style enum. Grouping is composition. The shared scroll styles and standalone listbox semantics are unchanged.
- SSR tests cover standalone naming and empty children, plus the palette's named listbox and its empty bootstrap surface without listbox semantics. Browser tests cover combobox linkage and the same surface across results → empty → results, both named examples, option states in the DOM and accessibility tree, group content, scroll reachability, and preview toasts. Rust and browser tests were not run in this worktree; the coordinator runs them. Published visual comparison and manual assistive-technology checks remain open.

## Blocked verification

Pending-search behavior cannot be exercised with the current synchronous palette. The saved source-backed palette at `0109c0f` requires coordinator integration outside this assignment: `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`. The checklist remains open.
