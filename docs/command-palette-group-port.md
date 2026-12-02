# CommandPaletteGroup checkpoint

Compared Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `CommandPaletteGroup` source and API doc, the parent palette's grouping logic, `CommandPaletteList`, `CommandPaletteItem`, and both Group template docs and implementations. The saved snapshot `f8e2af308` already contains the composed Group work from `35856500`; its tip changes the Stack Toast verifier only. `docs/queue-recovery.md` does not list a newer Group recovery. No production or showcase changes were needed for the composed path.

## Implemented

- **03 — CommandPaletteGroup — Basic:** Navigation and Actions now use the real `CommandPaletteList`, `CommandPaletteGroup`, and `CommandPaletteItem` components rather than native button stand-ins.
- **04 — CommandPaletteGroup (composed form):** The showcase composes Recent Files, Commands, and Preferences using the six pinned command labels and values. The pinned template metadata describes both forms, but its implementation only renders the data-driven form. Both standalone demos report the activated value inline instead of showing a Toast. The standalone items support pointer activation; composite keyboard navigation belongs to the parent palette.

## Existing behavior / verification only

- **01:** There is no visual variant. The heading string supplies the visible heading and default accessible group name. The heading itself is hidden from the accessibility tree to avoid repeating that name. Root `class` and `style` provide the layout customization counterpart to `xstyle`; the root and heading retain distinct styling targets. The caller can override the root role and name.
- **02 (composed form):** The group wraps command items without owning their activation or persistent selection. SSR coverage checks the listbox, named group, hidden heading, item states, and root customization. The browser suite checks both composed examples' titles, direct listbox/group/option nesting, heading and value order, and accessible group and option names without a repeated heading. Each option click reports its pinned value and leaves all options unselected.
- **03 and 04 (composed lists at rest):** `tests/command_palette_group_closure.browser.mjs` captures each mounted Rust list and an independent HTML/CSS replay of the pinned source (`tests/fixtures/command-palette-group-closure/reference.html`). Under Neutral light/dark, a 320 × 360 CSS px capture stage, DPR 1, and the same bundled Figtree, it requires matching list dimensions, a nonblank reference and exact decoded RGBA equality. The Basic replay uses the pinned template's markup relationships and copy; the composed showcase replay applies the same structure to the pinned Showcase's six source entries. This excludes interaction paint, notification feedback, catalog framing, and the source-backed palette. It is not a capture of a published deployment or executed React build.

Rust and browser execution are deferred to the coordinator. The checklist remains open.

## Blocked integration

- **02 and 04 (data-driven form):** The parent-palette implementation on `0109c0f` (`agent-04/command-palette`, also in `b8eb2db`) groups source entries by `TypeaheadOption.group`, its equivalent of `auxiliaryData.group`, and derives persistent selection separately from the optional picker value. It is not in this worktree's base; the current local palette renders flat `CommandPaletteOption` entries. The coordinator must integrate the saved `CommandPaletteWithOptions` and Typeahead search/factory sharing, including changes outside this assignment in `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`. The data-driven half of the named showcase, runtime grouping/selection assertions, and data-driven raster comparison are pending that integration.
