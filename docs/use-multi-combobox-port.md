# useMultiCombobox queue follow-up

Reviewed Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/MultiSelector/hooks.ts`, `useMultiCombobox.doc.mjs`, the
shared typeahead, RTL and highlight-scroll hooks, and the
`MultiSelector/useMultiComboboxHookUsage` CLI template. The saved rich
MultiSelector commit (`2381ce6a`) has popup-local navigation, not the public
hook. The saved Issue Labels example (`502fb234`, already on the queue base)
had a private, search-only implementation. This follow-up retains its UI,
filtering, selection and focus restoration and replaces only the duplicated
navigation and popup bindings. The native `MultiSelector` is unchanged.

## Implemented

- **:01–04** — Headless `use_multi_combobox`, owned by `src/multi_selector/`
  with a crate-root export. Callers own visibility, rendered row order, and
  selection. Opening may be refused without changing the highlight; hook
  dismissal clears the index and the typed prefix before calling `on_close`.
  Optional modes default to off; grid actions have an independent cell and
  can be activated without selecting the row.
- **:05–10** — Enabled-edge opening, disabled-row skipping, key navigation,
  nonsearch prefix cycling and clearing, and search-safe editing. Grid arrows
  use the focused control's computed direction in browser WASM. Search callers
  can keep Home/End for the caret and forward PageUp/PageDown for navigation.
- **:11–13** — Pointer highlight does not scroll or change focus; keyboard
  row changes can scroll the active option into view. The caller renders IDs,
  roles, and `aria-activedescendant`; the latter is absent when closed or
  unhighlighted. The named **useMultiCombobox — Issue Labels** example uses
  `use_announce` for changed queries and retains its open, multiselect popup.
  **Column Details** demonstrates action cells and a disabled selection cell
  whose action is still available.

## Verification only

- `tests/use_multi_combobox.rs` exercises default and disabled modes, opening
  refusal, reset on closing, enabled-edge navigation, keyboard clearing,
  typeahead activation, grid action isolation and index-driven cell reset.
  The headless render assertion checks that the hook adds no ARIA markup to
  an unwired caller. Colocated unit tests cover prefix refinement, cycling,
  expiry and disabled-edge lookup.
- `tests/use_multi_combobox.browser.mjs` exercises real search edits, caret
  keys, paging and result announcements; LTR/RTL grid arrows, action and
  option IDs, focus retention, keyboard scrolling versus pointer highlight,
  Tab dismissal and closed clearing. `tests/multi_selector.browser.mjs`
  checks Issue Labels option clicks and native Enter/Space token removal,
  including focus restoration and preserving the query when the last token
  is removed. Chromium needs the Enter character in the CDP key dispatch to
  activate the native remove button.
- The coordinator should run the Rust tests, the showcase WASM build and both
  browser suites. No Rust build or browser was started here. Manual checks
  remain open for spoken result counts and action/selection feedback with
  assistive technology, real pointer behavior across engines, and visual
  comparison of Issue Labels with the pinned example.

## Closure assignment useMultiCombobox-closure-01 (:01–04)

Reviewed the current hook, its navigation implementation, and the pinned
`packages/core/src/MultiSelector/hooks.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Also reviewed
`docs/queue-recovery.md` and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: that commit changes Stack Toast
verification routing, not this hook. Existing behavior already covers the
assigned requirements; no production code or showcase changes were needed.

Extended the existing `use_multi_combobox` Rust suite:

- `caller_visibility_and_rendered_order_drive_bindings_and_selection` checks
  that a successful open request cannot override caller visibility, caller-only
  visibility changes do not emit callbacks, reversed choices toggle Banana then
  Apricot, and IDs use the caller's listbox ID.
- `close_resets_highlight_before_calling_the_caller` closes an action highlight
  via click. The caller synchronously invokes the distinct keyboard callback
  before updating visibility: neither an action nor a selection fires, proving
  the live highlight was reset before `on_close`, not just after rerender.
- `default_listbox_and_grid_rows_without_actions_keep_the_option_cell` verifies
  default no-value clearing is inert, listbox mode rejects action highlights even
  on an action-bearing row, grid rows without actions reject them, and `-1`
  clears the index and active descendant. The shared fixture explicitly asserts
  all four constructor mode defaults are false before applying overrides.
- Expanded `search_leaves_editing_alone_and_disabled_control_ignores_requests`
  to check clicks and all handled key families while disabled, both closed and
  caller-opened: no default prevention, callbacks, or highlight changes.

Existing tests retain refusal, search editing, value clearing, action-only
activation, and setter-to-option assertions. The existing
`use_multi_combobox.browser` suite remains declared for real search/listbox and
option/action-cell behavior; it was syntax-checked, not executed here.
Rustfmt and `git diff --check` were run. Cargo and Chrome were not run, as
requested; executable suites require coordinator verification. These headless
requirements do not assert pinned appearance, manual device behavior, or spoken
output. No visual parity claim or DOM-as-visual evidence is made. Parent closure
and the checklist remain with the coordinator.

## Closure assignment useMultiCombobox-closure-05 (:05–08)

Reviewed `AGENTS.md`, both MultiSelector port notes, recovery notes, and saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (unrelated Stack Toast
verification routing). Read pinned `MultiSelector/hooks.ts` and
`useMultiCombobox.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`
and inspected the current hook and navigation module. Assigned behavior already
exists; production code and showcase were not changed.

Added focused tests to the existing executable `use_multi_combobox` Rust suite:

- `opening_modes_choose_enabled_edges_or_leave_search_unhighlighted`: all opening
  routes in both search modes, with disabled first and last rows.
- `navigation_skips_disabled_rows_and_activation_never_closes`: disabled interior
  rows, forced disabled highlights, both arrow directions, clamped endpoints,
  all four boundary keys, persistent Enter/Space toggles, Escape and Tab reset.
- `repeated_letters_cycle_after_current_and_prefix_refines_without_space`:
  single-letter search after the current item, repeated-letter cycling,
  multi-letter refinement, Space toggle and reset on close.
- `search_edit_keys_and_letters_do_not_move_an_open_highlight`: default edit
  actions, no typeahead/clear/toggle side effects and PageUp/PageDown boundaries.

Extended `use_multi_combobox.browser` to assert Enter opening has no highlight
and Home/End change the actual input caret without changing active descendant.
Its existing query insertion, Space, Delete/Backspace and paging assertions remain.
Evidence is recorded in `closure-evidence/useMultiCombobox-closure-05.json`.

Ran standalone rustfmt on the Rust test file, `node --check` on the browser
suite, JSON parsing, and `git diff --check`. Cargo, browser execution and all
shared checks are deferred to the coordinator as requested. No Chrome, server,
manual device check or spoken-output check was started. These assignments are
behavioral, not pinned appearance claims; no DOM assertion is offered as visual
parity evidence. Parent closure and checklist remain with the coordinator.

### Integration repair (checkpoint `bbb688e2`)

The coordinator log reports all 12 focused Rust tests passed, but the browser
suite timed out waiting for Enter to reopen Issue Labels after Escape. The
showcase caller returned early for every Enter without a highlight, including
while closed; this prevented the hook's existing search-opening behavior.
Restricted that submission guard to the open state. No hook code changed.
The browser regression now also asserts Escape retains input focus and Enter
reopening preserves both focus and the empty query, alongside the existing
open-state and absent-active-descendant assertions.

Re-read the pinned hook and documentation, saved result and recovery notes.
Ran standalone rustfmt, `node --check`, JSON parsing and `git diff --check` for
this repair. Cargo, Chrome, services and shared suites were not run; browser
re-execution remains with the coordinator. The earlier no-showcase-change note
above describes the initial contribution, before this integration repair.

## Closure assignment useMultiCombobox-closure-09 (:09–12)

Read project instructions, both port notes, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification routing,
not this hook). Re-fetched pinned `MultiSelector/hooks.ts` and
`useMultiCombobox.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`
and compared them byte-for-byte with the previously saved upstream files.
Inspected the current hook and navigation owner: assigned behavior already
exists, so no production or showcase code changed.

Extended the existing executable suites:

- Rust `use_multi_combobox`:
  `clearing_requires_callback_value_closed_and_nonsearch_for_both_keys` checks
  both clear keys across callback/value/open/search combinations, including
  default prevention and callback counts.
  `hover_selects_option_or_action_ids_without_adding_dom_attributes` checks
  default and explicit option/action hover, generated active IDs, independent
  disabled-row actions, no activation callbacks, and unchanged complete SSR
  output from an unwired caller after highlighting.
- Browser `use_multi_combobox`: added enabled-option hover scrollTop/focus
  comparisons alongside existing action-hover comparisons, gridcell ID target
  assertions, and RTL Enter activation with unchanged selection, open state and
  focus. Existing LTR/RTL arrows, absent-action rows and closed clear coverage
  remain in place.

Ran standalone rustfmt, browser `node --check`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, services and shared suites were not run;
coordinator execution is required. Evidence is in
`closure-evidence/useMultiCombobox-closure-09.json`. These are headless behavioral
requirements: no visual parity, manual device or spoken-output claim is made.
No pinned appearance requirement is assigned here; DOM assertions are not
presented as visual comparisons. Parent closure and checklist remain with the
coordinator.

## Closure assignment useMultiCombobox-closure-13 (:13)

Read project instructions, both port notes, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (unrelated Stack Toast test routing).
Fetched and read pinned `MultiSelector/hooks.ts` and `useMultiCombobox.doc.mjs`
at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The current hook already gates
active descendants on visibility and highlight; the Issue Labels caller already
uses `use_announce` on changed queries and keeps selection toggles open. No
production or showcase changes were needed.

Extended existing executable suites:

- Rust `use_multi_combobox`, test
  `active_descendant_requires_open_and_highlight_and_toggles_keep_both`: checks
  the closed/open × unhighlighted/highlighted matrix, including retained highlight
  while closed; three successive Enter callbacks keep visibility, active ID and
  highlight unchanged without calling close; Escape clears the ID and highlight.
- Browser `use_multi_combobox`: compares actual option counts with `3 labels`,
  `1 label` and `No labels match` in the shared polite atomic status channel for
  changed queries. Checks repeated removal/addition retain open state, focus and
  active ID; open-empty and closed controls omit `aria-activedescendant`.
  Existing assertions cover unhighlighted search opening and grid dismissal.
  Existing `multi_selector` browser coverage additionally uses real CDP pointer
  clicks to remove an option while retaining open state and input focus.

Ran standalone rustfmt, `node --check`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, services and shared checks were not run, per
assignment; executable test results remain for the coordinator. These behavioral
assertions do not prove spoken output or pinned visual parity, neither of which
is claimed. No manual device checks were performed. Parent closure and checklist
remain with the coordinator. Evidence: `closure-evidence/useMultiCombobox-closure-13.json`.

## Scope limits and blocked items

No assigned checklist item requires an out-of-scope file. This is not a claim
of full upstream parity: the Rust prefix matcher is case-insensitive, not the
upstream accent/stroked-letter matcher; the examples use pointer movement to
avoid treating a stationary pointer over a scrolling row as a hover. The
separate rich MultiSelector integration remains out of scope. The checklist
stays open.
