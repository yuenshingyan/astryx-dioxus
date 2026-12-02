# CommandPaletteList port notes

Compared `packages/core/src/CommandPalette/{CommandPaletteList.tsx,CommandPaletteList.doc.mjs,CommandPalette.tsx,CommandPaletteContext.ts,CommandPaletteItem.tsx,CommandPaletteGroup.tsx}` and both `packages/cli/assets/templates/blocks/components/CommandPaletteList/` templates at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The saved snapshot `f8e2af308` already contains the list examples and semantics from `8040de00`; its tip changes only Stack Toast verification. `docs/queue-recovery.md` lists no newer list recovery. Production code and examples are unchanged in this assignment.

## Implemented

- **02:** Restored the shared results surface from saved commit `bb1b524`, preserving the current local palette's empty messages. Results expose a named listbox linked to the combobox. When a query finds nothing, the same scroll container and ID remain, but the listbox role, accessible name, and input references are absent.
- **03:** `CommandPaletteList — Item States` uses real items to show normal, highlighted, selected, and disabled options in a flat list.
- **04:** `CommandPaletteList` composes Navigation and Actions groups inside a standalone scrollable list, with Search Files highlighted. Both examples use Toast for command previews.

## Existing behavior / verification only

- **01, 02:** The standalone component already accepts caller-owned item, group, and empty-state children, defaults its accessible name to `Commands`, and has no style enum. Grouping is composition. The shared scroll styles and standalone listbox semantics are unchanged.
- SSR tests cover a real command item, standalone naming and empty children, plus the palette's named listbox and its empty bootstrap surface without listbox semantics. Browser tests cover combobox linkage and the same surface across results → empty → results, both named examples, option states in the DOM and accessibility tree, direct group/option nesting on the same list surface, scroll reachability, and preview toasts.
- **03, 04 appearance:** `tests/command_palette_list_closure.browser.mjs` captures each Rust showcase list and an independent HTML/CSS replay of the pinned templates and Neutral tokens in `tests/fixtures/command-palette-list-closure/reference.html`. It checks dimensions, scroll range/offset, and exact decoded RGBA equality to a nonblank reference in Neutral light/dark at DPR 1 with the same local Figtree. The 360px frame and 160px grouped height cap normalize the test layout. The flat list is compared at rest and the grouped list at both scroll endpoints. This is an offline source replay, not a published-site or executed React capture, and excludes hover/press paint, toasts, and catalog framing.
- Rust and Chrome suites were not run in this worktree; the coordinator runs them. No manual device or screen-reader checks were performed.

## Blocked verification

Pending-search behavior cannot be exercised with the current synchronous palette. The saved source-backed palette at `0109c0f` requires coordinator integration outside this assignment: `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`. The checklist remains open.
