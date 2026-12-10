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

## Assigned behavior audit: CommandPalette-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the tip changes Stack Toast verification only), `docs/queue-recovery.md`, the
component port notes, and upstream `CommandPalette.tsx` and
`CommandPalette.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The current parent matches the saved tree. No production code changed.

- **01, partial:** `command_palette.browser` already asserts filtering, Enter
  dispatch, caller-controlled closure, and highlight without persistent selection.
  It now reopens the modal, asserts an empty query and all five commands, then
  dismisses with Escape and asserts restored trigger focus and unchanged output.
  This is the local launcher's `on_select`, not picker `on_value_change` evidence.
- **02, blocked:** caller-owned `is_busy` and a decorative spinner are covered by
  `inline_palette_owns_popup_semantics_and_groups_spinner_before_custom_content`
  in `command_palette_input`. That is not an async SearchSource test. The current
  option type has only value/label and the parent filters a flat local vector.
- **03, partial:** `parent_preserves_rich_bootstrap_and_replaces_input_and_footer_slots`
  in `command_palette_closure` asserts replacement rather than duplication,
  rich bootstrap markup, and input → empty → footer order. Existing
  `command_palette` asserts default input/footer. The parent has no `render_item`;
  standalone rich-item tests do not establish parent renderer support.
- **04, local behavior:** `command_palette` asserts `Type to search` by default;
  `command_palette.browser` types an unmatched query and asserts `No results`.
  `command_palette_empty.browser` asserts rich search content, publication of its
  rendered text, and bootstrap → search → bootstrap transitions.
  `command_palette_closure` adds a rich bootstrap assertion and
  `explicit_empty_bootstrap_element_suppresses_default_copy`, which verifies an
  explicitly empty element suppresses default copy while default slots remain.
  Async bootstrap/search behavior is not claimed.

Validation for this assignment: standalone rustfmt, JavaScript syntax and JSON
parsing, and `git diff --check`. Cargo and Chrome were not run, as requested;
all executable suites declared in the evidence file await coordinator execution.
No manual device checks or spoken output are claimed. No full-palette raster
comparison was added: there is no reproducible pinned full-palette reference
capture in this assignment. Child-surface replay comparisons are not evidence of
parent visual parity. Full visual closure requires pinned reference captures with
viewport, theme, font, browser and DPR metadata and an executed output comparison.

**BLOCKED:** completing 01 picker, 02 sources/grouping, and 03 custom rows requires
coordinator integration of the saved additive source-backed API and Typeahead
lifecycle/factory sharing in the out-of-scope files listed below. No unrelated
ownership changes or public API break was attempted. Parent closure remains with
the coordinator.

## Blocked integration

The source-backed `CommandPaletteWithOptions` and the five supplemental patterns are saved at `0109c0f` (`agent-04/command-palette`, also in `b8eb2db`), but the source-backed changes are not in this worktree's base. Restoring them as a usable additive API requires `src/lib.rs` for public exports and `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs` to make the Typeahead-owned request lifecycle and static factory reusable. These files are outside this assignment. The saved showcase's extra global shortcut uses `examples/showcase/command_palette_shortcut.js`, also outside the assignment; the pinned static example does not require a global shortcut.

Pending that integration: **01** controlled picker/check, **02** sources/async/grouping, **03** input slot and row renderer, **04** `Element` empty-state overrides, **05** custom dimensions, and **08, 09, 11, 12** (Async Search, Grouped, Picker Mode, Rich Items). The saved branch needs verification after integration; this checkpoint does not claim those features or visual parity.
