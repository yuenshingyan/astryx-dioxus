# CommandPaletteInput checkpoint

Compared `packages/core/src/CommandPalette/{CommandPaletteInput.tsx,CommandPaletteInput.doc.mjs,CommandPaletteContext.ts,CommandPalette.tsx}` and the Basic and Showcase `.doc.mjs` and `.tsx` files in `packages/cli/assets/templates/blocks/components/CommandPaletteInput/` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The input uses the existing Icon, Spinner, Kbd and locale provider; row spacing uses the shared tokens.

## Implemented

- **01:** `CommandPalette` has an `input` slot. Within the palette, omitted `value` and `on_value_change` read and write the query independently; each explicit prop overrides only its side of the binding. The palette owns the combobox relationships and keyboard navigation. A standalone input without a popup now exposes the `searchbox` role.
- **02:** The input itself suppresses autofocus under an inline palette, including in a custom slot. Standalone default focus also runs on DOM mount; the native modal still manages its own initial focus and restoration.
- **03:** An omitted or blank `label` uses `@astryx.commandPalette.input.label` with the English fallback `Search commands`. An explicit nonblank label wins. The placeholder remains `Search…` by default and is never used as the name.
- **04:** The local palette's optional, caller-owned `is_busy` shows a delayed, decorative small Spinner before `end_content` in the same trailing row. The result surface exposes `aria-busy` while pending. No size or color variants were added to the input.
- **05, 06:** Both named inline examples use the four pinned commands, custom placeholder and display-only Mod+K badge. Standalone and explicitly controlled examples exercise the other documented modes.

## Existing behavior / verification only

The standalone control already supported explicit values and callbacks, a native text input with no popup relationships, an accessible name independent of the placeholder, trailing content, and default autofocus markup. The default palette already filtered local results, dropped stale popup ARIA when empty, and disabled autofocus in inline mode. The existing palette browser suite should be rerun for modal focus/restoration, query navigation and settled result announcements after the input wiring changed.

`tests/command_palette_input.rs` covers rendered roles, English and catalog names, label/placeholder independence, focus markup, the controlled value, and spinner/slot order. `tests/command_palette_input.browser.mjs` covers accessibility-tree naming, real focus and editing, inline examples, context filtering versus controlled callbacks, popup relationship cleanup, and pending-indicator placement and delay styling. Rust formatting, JavaScript syntax and whitespace were checked locally. No Rust build, Rust tests, browser, or asset regeneration was run; these checks are deferred to the coordinator. The checklist remains open. Visual comparison against the pinned examples, real screen-reader speech, and short versus sustained loading (including reduced motion) are still open.

## Assigned behavior closure: CommandPaletteInput-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before extending tests. Re-read the pinned upstream
`CommandPaletteInput.tsx`, `CommandPaletteInput.doc.mjs`, and
`CommandPaletteContext.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The assigned 01–04 behavior is already implemented; production code is unchanged.

- `command_palette_input` (Rust) already asserts standalone searchbox versus
  contextual combobox relationships, translated and overridden labels, autofocus
  markup/suppression, and the decorative small spinner before a clear button.
- `command_palette_input_closure` (Rust) adds
  `explicit_empty_query_and_disabled_autofocus_are_preserved` and
  `blank_label_uses_translation_not_custom_placeholder`: explicit empty value,
  absent popup attributes/trailing wrapper, default placeholder, explicit focus
  opt-out, and translated blank-label fallback independent of placeholder.
- `command_palette_input.browser` adds independent binding cases: an explicit
  empty value with omitted callback still filters results to Help; a sibling
  input with omitted value observes the updated context query; an explicit
  callback with omitted value receives Settings without filtering the palette.
  Existing assertions exercise default mount focus, inline focus suppression,
  AX searchbox naming, both explicit props, and spinner-before-shortcut order.

Only JavaScript syntax, standalone rustfmt, and whitespace checks were run for
this closure. Cargo and Chrome execution are deferred to the coordinator as
requested. These are behavioral/structural assertions, not screenshot
comparisons: no pinned appearance parity, device check, or spoken output is
claimed. The source documents no input size/color variants; none were added.
Parent closure and unrelated source-backed loading integration remain separate.

## Assigned recipe closure: CommandPaletteInput-closure-05

Reviewed the saved examples at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and the recovery notes before changing tests. Re-read upstream
`CommandPaletteInput.tsx`, `CommandPaletteInput.doc.mjs`, and both Basic and
Showcase `.tsx`/`.doc.mjs` pairs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Both pinned recipes have the same
four commands, custom placeholder, and `Kbd keys="mod+k"` trailing content.
The current examples already implement these; production code is unchanged.

- `named_recipes_render_custom_placeholder_and_display_only_mod_k_hint` in
  `command_palette_input_closure` renders the actual showcase module. For each
  named input it asserts the custom placeholder, independent accessible name,
  combobox role, trailing shortcut image/name and two keycaps, with no trailing
  button, tab stop, autofocus or registered shortcut attribute.
- `command_palette_input.browser` now checks both complete shortcut keycap
  sequences and platform-specific accessible names, decorative individual keys,
  and noninteractive hint markup. Each named recipe is independently edited to
  `profile`, checked for the single Profile result and preserved hint, then
  cleared and checked for all four original commands.

Validation: standalone rustfmt, JavaScript syntax, JSON parsing and whitespace
checks only. Cargo and Chrome were not run, per assignment; the declared Rust
and existing executable browser suites are for coordinator execution. No manual
device or spoken-output checks are claimed.

**BLOCKED — pinned appearance:** this worktree has no reproducible reference
captures for these pinned recipes. Completing visual evidence requires upstream
captures at the pinned revision with recorded viewport, theme, font and browser
settings, plus execution of an actual screenshot comparison against the Rust
examples. No reference was fabricated and no DOM assertion is presented as a
visual comparison. Parent closure remains with the coordinator.

## Blocked integration

This is a local-options palette. Automatic pending state from the saved source-backed palette is not integrated, and the pinned busy-start/outcome announcement timing is not verified. The source-backed integration needs `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`, which are outside this assignment. The caller-owned busy indicator does not run or manage requests.
