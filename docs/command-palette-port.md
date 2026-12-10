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

## Assigned recipe audit: CommandPalette-closure-09

Reviewed `AGENTS.md`, all Command Palette port notes, `docs/queue-recovery.md`,
and saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier
only). Read the four assigned template `.doc.mjs` and `.tsx` pairs directly from
Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`, and inspected the
current parent, showcase, tests and saved `0109c0f` source-backed API.
No production or showcase changes were needed for the existing footer.

- **09 — BLOCKED:** upstream derives Navigation (Home, Settings) and Actions
  (New File, Save) from `auxiliaryData.group`. The current parent's option has
  only value/label and renders a flat list. Standalone composed Group assertions
  do not establish data-driven parent grouping.
- **10 — behavior covered, execution pending:**
  `named_custom_footer_recipe_replaces_hints_with_supporting_tip_and_keycaps`
  in `command_palette_closure` renders the actual showcase module, asserts two
  commands in order, one tip below results, supporting Text, accessible Mod+K
  hint with two keycaps, and absence of default guidance/interactive controls.
  `command_palette.browser` now checks Home/Settings values, one footer,
  supporting tip copy, platform-specific shortcut name, two keycaps, no controls
  or tab stops, and results-before-footer document order. The local Mod+K hint
  is a platform-aware adaptation of upstream's literal `⌘K`, not a registered
  shortcut or a claim of exact pinned rendering.
- **11 — BLOCKED:** upstream controls Light/Dark/System with initial `light`,
  `value`, `onValueChange` and a selected-only check in `renderItem`. Current
  `on_select` reports actions, and highlight is not persistent selection. It
  cannot establish this picker recipe.
- **12 — BLOCKED:** upstream metadata requests icons/shortcuts/keyword search;
  its implementation renders four grouped labels with optional Kbd shortcuts
  (`mod+,`, `mod+n`, `mod+p`) but no icon or explicit keyword field. The current
  parent has neither a row renderer nor metadata search, so standalone rich
  children tests cannot close this requirement. Icon/keyword expectations also
  need a pinned reference or coordinator clarification beyond that template.

For 09/11/12 the prerequisite remains coordinator integration of the saved
additive source-backed API, its public exports and shared Typeahead lifecycle/
static factory in the out-of-scope files listed below, followed by recipe-level
runtime tests. Do not replace it with a second component-owned search engine.

Validation: standalone rustfmt, `node --check` and JSON parsing plus
`git diff --check`. Cargo and Chrome were not run by instruction; the declared
executable suites await coordinator execution. No device checks or spoken output
are claimed. **Pinned appearance is BLOCKED:** reproducible full-palette captures
of these four upstream recipes with browser/font/theme/viewport/DPR metadata are
missing. They and execution of an actual raster comparison are prerequisites;
DOM assertions and unrelated child replay captures are not visual parity.
Parent closure remains with the coordinator.

## Assigned static recipe audit: CommandPalette-closure-13

Reviewed `AGENTS.md`, all seven Command Palette port notes, recovery notes, and
saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier
changes only). Read `CommandPaletteShowcase.doc.mjs` and its `.tsx` directly
from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`. The pinned recipe
is an open inline palette with Home, Settings, Profile, Dashboard and Help;
it does not register a global keyboard shortcut. The existing local showcase
already has these five commands, plus a separate modal launcher. No production
or showcase code changed.

- **13 — behavior assertions added, execution pending:**
  `static_showcase_renders_five_pinned_commands_with_keyboard_guidance` in
  `command_palette_closure` renders the actual showcase and isolates the static
  preview before the extra launcher. It asserts the five ordered values/labels,
  query/list roles, independent query name, one highlight, five unselected rows,
  Navigate/Select/Close guidance, and no dialog, modal semantics or autofocus.
  `command_palette.browser` now independently focuses that inline query,
  compares all five value/label pairs in order, and activates every command with
  Enter while asserting the reported identifier and retained preview. ArrowDown
  wraps Help to Home; ArrowUp wraps Home to Help then moves to Dashboard.
  Each active-state assertion requires query focus, a contained active descendant,
  exactly one matching highlight, no persistent selection and no dialog.
  Mixed-case `DaSh` filters to Dashboard; Enter reports `dashboard`; clearing
  restores the exact five ordered commands and initial Home highlight.
- **Pinned appearance — BLOCKED:** no reproducible full-palette upstream
  reference captures were found. Closure requires captures of this pinned recipe
  with recorded viewport, theme, Figtree/font configuration, browser version and
  DPR, plus an executed test comparing the actual Rust output against those
  captures. Existing child-only source replays do not establish full static
  palette parity. No screenshot reference or visual claim was fabricated.

Validation: standalone rustfmt, JavaScript syntax, evidence JSON parsing and
`git diff --check` only. Cargo and Chrome were not run by instruction; the
existing executable `command_palette_closure` Rust and `command_palette` browser
suites await coordinator execution. No manual device or spoken-output checks
are claimed. Parent checklist closure remains with the coordinator.

## Blocked integration

The source-backed `CommandPaletteWithOptions` and the five supplemental patterns are saved at `0109c0f` (`agent-04/command-palette`, also in `b8eb2db`), but the source-backed changes are not in this worktree's base. Restoring them as a usable additive API requires `src/lib.rs` for public exports and `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs` to make the Typeahead-owned request lifecycle and static factory reusable. These files are outside this assignment. The saved showcase's extra global shortcut uses `examples/showcase/command_palette_shortcut.js`, also outside the assignment; the pinned static example does not require a global shortcut.

Pending that integration: **01** controlled picker/check, **02** sources/async/grouping, **03** row renderer, and **08, 09, 11, 12** (Async Search, Grouped, Picker Mode, Rich Items). Input/empty slots already exist locally; custom dimensions were added in closure-05 below. The saved branch needs verification after integration; this checkpoint does not claim source-backed behavior or visual parity.

## Assigned behavior audit: CommandPalette-closure-05

Reviewed the saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verifier changes only), recovery notes, and the existing palette/input
port notes before changing files. Re-read pinned `CommandPalette.tsx`,
`CommandPalette.doc.mjs`, `CommandPaletteInput.tsx`, and
`CommandPaletteAsyncSearch.{tsx,doc.mjs}` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **05:** defaults already exist and remain covered by
  `modal_defaults_to_a_named_dialog_with_a_focusable_query` and the
  `command_palette` browser suite (name, 640px width, 480px maximum height).
  Added optional `width` and `max_height` props using shared `SizeValue`, passed
  through to Dialog's existing boundary validation. This is additive; numbers
  become pixels and CSS dimensions remain open-ended. New
  `custom_label_and_open_ended_dimensions_reach_the_dialog` asserts a custom
  label, `min(92vw, 52rem)`, `calc(100dvh - 5rem)`, and numeric 720/360 overrides.
  The showcase's custom-dimensions modal and browser assertions cover the custom
  accessible name and CSS values on the mounted dialog.
- **06:** no behavior change. Existing default-modal and empty-inline SSR tests
  distinguish omitted `is_inline` from explicit inline mode. Added
  `populated_inline_preview_has_highlight_without_modal_or_autofocus` to assert
  active-descendant/highlight markup without a dialog, aria-modal or autofocus.
  Browser instrumentation is installed before navigation: it records calls to
  `scrollIntoView` on inline parent-palette rows and requires zero calls after
  the initial highlighted row mounts. It also requires focus outside that
  preview before modal launch and retains the no-autofocus/no-dialog assertions.
- **07:** no behavior change. Existing `assertActiveOption` checks query focus
  and the unique active descendant as arrows move Home → Settings → Home;
  typing HEL matches Help and Enter reports help and closes the modal. The suite
  tests actual native Home/End caret positions 0/3. Expanded composing-key checks
  to ArrowUp as well as ArrowDown/Enter: events remain uncanceled, Settings stays
  active, query focus/modal remain, and the selection output stays empty.
- **08 — BLOCKED:** the pinned Async Search template has an empty bootstrap,
  five files, a 400ms asynchronous search, “Search files” query label, and custom
  “Type a filename to search” / “No files found” messages. The current public
  parent has only local `options`, no search-source or query callback. Its
  caller-owned `is_busy` and empty slots cannot demonstrate this recipe's server
  lifecycle. Do not substitute a synchronous filter or a timer-only spinner.
  Prerequisite: coordinator integration of the saved source-backed API with
  public exports and shared Typeahead lifecycle/factory in `src/lib.rs` and the
  `src/typeahead/` files listed above (outside this assignment), followed by
  deterministic request/loading/custom-empty tests and recipe verification.

Validation: standalone rustfmt, JavaScript syntax, evidence JSON parsing and
`git diff --check` only. Cargo and Chrome were not run by instruction; declared
Rust/browser suites await coordinator execution. No manual device or spoken
output claims. No pinned full-palette reference captures are available, so no
visual parity claim or DOM-as-appearance substitution is made. Visual verification
requires reproducible captures of the pinned upstream under recorded browser,
font, theme, viewport and DPR conditions and an executed raster output comparison.
Parent checklist closure remains with the coordinator.
