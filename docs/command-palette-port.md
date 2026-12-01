# Command Palette: local launcher checkpoint

Compared `packages/core/src/CommandPalette/{CommandPalette,CommandPaletteInput,CommandPaletteItem}.tsx`, `CommandPalette.doc.mjs`, `packages/core/src/Typeahead/createStaticSource.ts`, and all six `packages/cli/assets/templates/blocks/components/CommandPalette/` template documents and implementations at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implemented in this worktree

- **04 (defaults), 05 (defaults):** the local launcher shows `Type to search` for an empty bootstrap and `No results` for an empty search. `empty_label` still customizes the latter as text. When empty, the query remains a combobox but does not expose a listbox or a dangling active descendant. The native dialog defaults to the name `Command palette`, 640 px width and 480 px maximum height.
- **01 (launcher):** the active command is highlighted, not marked as a persistent selection. Pointer-down on a result no longer takes focus from the query before activation.
- **10:** `CommandPalette — Custom Footer` shows the tip with a non-interactive Mod+K key hint.

## Existing behavior / verification only

- **01 (launcher), 03 (defaults/footer override), 06, 07:** the caller controls visibility and action dispatch. The existing input and footer are the defaults; the footer accepts an `Element`. The inline preview uses no modal, autofocus, or initial scrolling. The query handles arrows and Enter without intercepting composing key events or the native Home/End caret keys. The legacy launcher retains its first-result highlight.
- **13:** `Command Palette` already shows the five pinned static commands, with an additional modal launcher example. It reports the command identifier rather than performing an app action.
- `tests/command_palette.rs` covers rendered defaults and the inline empty bootstrap. `tests/command_palette.browser.mjs` adds checks for keyboard focus, active descendant updates, composing keys, native caret movement, empty search, and the named footer. Browser, Rust and bundle verification are deferred to the coordinator. The checklist remains open.

## Blocked integration

The source-backed `CommandPaletteWithOptions` and the five supplemental patterns are saved at `0109c0f` (`agent-04/command-palette`, also in `b8eb2db`), but the source-backed changes are not in this worktree's base. Restoring them as a usable additive API requires `src/lib.rs` for public exports and `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs` to make the Typeahead-owned request lifecycle and static factory reusable. These files are outside this assignment. The saved showcase's extra global shortcut uses `examples/showcase/command_palette_shortcut.js`, also outside the assignment; the pinned static example does not require a global shortcut.

Pending that integration: **01** controlled picker/check, **02** sources/async/grouping, **03** input slot and row renderer, **04** `Element` empty-state overrides, **05** custom dimensions, and **08, 09, 11, 12** (Async Search, Grouped, Picker Mode, Rich Items). The saved branch needs verification after integration; this checkpoint does not claim those features or visual parity.
