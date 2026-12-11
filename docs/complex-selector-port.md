# Complex Selector

`src/complex_selector/` composes Field with the shared Popover controller. The caller owns the typed value and supplies popup content. Content receives the current value and separate change and close callbacks. ArrowDown opens the popup; an owned `data-autofocus` target receives focus, or the popup itself does if no target is supplied. Escape and explicit dismissal return focus to the trigger when focus was inside the popup.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `ComplexSelector/ComplexSelector.tsx` (`20dd988dd6a07b49c7734ba5f1e9f4d5736875da`), its spec (`a786d91770378b592dde6541cc71e24af179722e`), and the Fruit blend showcase (`3fac01acbf9d3b7beccf3d62c2566314328d85ce`). The adapted showcase retains the fruit and ripeness choices and the initial Apple · Juicy value. It uses native table buttons rather than the catalog's arrow-navigable grid.

The CSS bundle check, all five Rust checks, and five Chrome suites passed. The focused suite verified the dialog name, ArrowDown opening, initial focus, caller-owned value updates, and focus return after selection or Escape. The status follow-up adds caller-owned attached and detached messages via Field. The local Fruit blend showcase adds a warning for peak fruit. Chrome verified that selecting it adds the warning to the trigger’s accessible description without marking the field invalid, and that choosing tender fruit clears the warning while retaining help text. The CSS bundle check, all five Rust checks, and the ComplexSelector, Selector, FieldStatus, and showcase-navigation Chrome suites passed. Tooltip status, custom triggers, async changes, touch behavior, grid navigation in the showcase, spoken feedback, and visual parity remain open. The loading follow-up adds caller-controlled `is_loading`: the trigger exposes `aria-busy` and shows a decorative spinner without blocking popup access or selection. Chrome verified focus retention when loading starts, selection and focus return while busy, and removal of the spinner and busy state. The CSS bundle check, all five Rust checks, and the ComplexSelector, Selector, MultiSelector, and showcase-navigation Chrome suites passed. Spinner motion and spoken feedback were not tested. These are historical checks of the earlier checkpoint, not results for the implementation below.

## Pinned-source follow-up

Compared against `ComplexSelector.tsx`, `ComplexSelector.doc.mjs`, and the three CLI template docs and implementations at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The trigger adopts the input/secondary/ghost treatments and shared 28/32/36px tokens. Placement and alignment use the existing Popover runtime and Layer viewport insets. The same selector-owned visibility transition handles the trigger, ArrowDown, the imperative handle, Escape, light-dismiss, and the content close callback. An explicit loading flag and pending change actions contribute to the busy state independently of disablement.

The Rust API retains `content`, `FieldStatusPlacement`, and the existing `ComplexSelectorContent` fields. Use `render_content` for the additional busy state and IDs and `has_status_tooltip` for the separate validation info tip; there is no `Tooltip` member of the existing `status_variant` enum. Custom triggers spread `ComplexSelectorTriggerProps::attributes()` and forward `onclick`, `onkeydown`, and `onmounted` on the focusable opener. The forwarded DOM ID provides anchoring and focus return; the mount binding connects the disabled reason. The caller should omit their own tooltip while the selector is disabled.

The fruit grid now owns its roving tab stop and two-axis navigation instead of using independent table tab stops. The tree delegates navigation to the existing TreeList. The deadline draft is mounted only while open, uses the native date and time fields, and commits only on Apply. Unlike the pinned deadline implementation, which commits individual edits, this intentionally follows the checklist's staged Apply/Cancel contract.

## Closure assignment ComplexSelector-closure-01

Reviewed the saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(a Stack Toast verifier-target correction, not a ComplexSelector patch),
`docs/queue-recovery.md`, the current component/styles/tests, and upstream
`ComplexSelector.tsx` and `ComplexSelector.doc.mjs` at the pinned revision above.
The four assigned behaviors already exist; no production code was changed.

`tests/complex_selector_closure.rs` adds nine variant/size render cases, all twelve
placement/alignment pairs, all 27 variant/severity/status-presentation cases, and
three omitted-status-placement cases. Assertions target the control, dialog,
trigger, status message, indicator, and tooltip attributes separately. A stylesheet
contract test checks the shared 28/32/36px token wiring and resting bordered,
neutral, and transparent treatments; it is **not** a visual comparison. The existing
`complex_selector` SSR suite checks omitted input/md/below/start defaults and the
existing browser suite exercises attached warning descriptions and independent
error-tooltip interaction.

Local checks: standalone rustfmt, browser JavaScript syntax, and patch whitespace.
Cargo and browser execution are deliberately deferred to the coordinator. No
manual device or spoken-output checks were performed.

The coordinator's integration check at `961f3248ac6d19bf4f85e564d1fed38dcfea7934`
reported runtime panics in the four new render tests: the helper accepted an
already-constructed `Element`, so callback-bearing `rsx!` ran outside Dioxus.
The repair passes a cloneable render closure as root props and invokes it inside
the root component. All four matrix tests now defer `rsx!` construction until
`rebuild_in_place`; their assertions and production behavior are unchanged.
Standalone rustfmt and patch-whitespace checks were run for the repair; Cargo
and browser reruns remain coordinator-owned.

**BLOCKED visual closure:** no reproducible pinned ComplexSelector reference
captures and corresponding output-comparison fixture are available in this
assignment. Those captures (with pinned rendering environment, viewport, theme,
fonts, and states) plus an executable actual-output comparison are prerequisites
for claiming appearance parity. The new SSR/token assertions do not close that
gap, and placement attributes do not establish actual popup geometry.

## Closure assignment ComplexSelector-closure-05

Reviewed `AGENTS.md`, these port/recovery notes, saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (the unrelated Stack Toast verifier fix),
and freshly fetched `ComplexSelector.tsx` and `ComplexSelector.doc.mjs` from
`facebook/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Requirements 05–08 already have production implementations; no production code,
CSS, or showcase code was changed for this assignment.

Extended `tests/complex_selector_closure.rs` with executable assertions for:

- `commit_helper_notifies_without_overwriting_caller_controlled_value`: helper
  reports the proposed value while the caller's controlled value remains unchanged.
- `disabled_commit_helper_does_not_notify_or_start_an_action`: invoking the helper
  while disabled reaches neither callback.
- `explicit_loading_and_disablement_are_independent_render_inputs`: all four
  explicit flag combinations, render-state busy, ARIA state and spinner presence.
  The upstream docs do not specify defaults for these flags.
- `handle_queries_live_state_and_notifies_only_visibility_transitions`: all four
  handle methods, immediate state queries, duplicate request suppression, content
  close and transition notifications.
- `semantic_start_icon_uses_the_registry_and_label_targets_the_actual_trigger`:
  registered glyph output, label-to-trigger association and custom placeholder.

Existing `tests/complex_selector.rs` verifies default placeholder, rich trigger
label, custom artwork, width and separate styling slots. The existing browser
suite already covers callback/action ordering, optimistic busy state, trigger,
keyboard, dismissal and handle-toggle notifications, caller grid/tree semantics
and staged Apply/Cancel/light-dismiss. Extended it to require the popup stay open
on commit and to verify Escape discards the deadline draft and reopening restores
the controlled value.

Local checks: standalone `rustfmt --edition 2024`, `node --check` for the browser
suite, JSON parsing and `git diff --check`. Cargo, browser execution, shared CI
checks and stylesheet regeneration are coordinator-owned and were not run. No
Chrome, background service, manual device check or spoken-output check was used.
See `docs/closure-evidence/ComplexSelector-closure-05.json` for the suite manifest.

These are behavioral/markup assertions, not visual comparisons. Reproducible
pinned reference captures and an actual-output comparison fixture are still
missing; no visual parity or parent closure is claimed. The pre-existing
focus-before-close-notification gap below remains blocked on a shared Popover
actual-close acknowledgement outside this assignment's allowed files.

### Integration compile repair

The coordinator's check at `25b01c08f703eeea5b430fdfd8bed3fde4e4384d`
reported E0277 in `disabled_commit_helper_does_not_notify_or_start_an_action`:
the panic-only `on_change` closure inferred the never type, which does not
implement Dioxus `SpawnIfAsync`. Explicitly returning `()` preserves the panic
sentinel while satisfying the event-handler conversion. Production code and
test assertions are unchanged. Standalone rustfmt, browser syntax, evidence JSON
parsing and patch-whitespace checks passed; Cargo and browser execution remain
coordinator-owned and were not run for this repair.

## Closure assignment ComplexSelector-closure-09

Reviewed `AGENTS.md`, the port and recovery notes, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a Stack Toast verifier correction,
not selector work). Re-fetched `packages/core/src/ComplexSelector/ComplexSelector.tsx`
and `ComplexSelector.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`;
their Git blob IDs are `20dd988dd6a07b49c7734ba5f1e9f4d5736875da` and
`18e69c8b82689974fb946f5cdff02c2f5de641f6`. Requirements 09–12 already have
production behavior; no production Rust, JavaScript, or CSS was changed.

Added SSR tests
`custom_glyph_bindings_target_the_same_anchor_dialog_and_focus_return_element`
and `disabled_reason_describes_only_disabled_focusable_triggers_in_both_render_paths`.
They assert custom chrome replacement, matching trigger/dialog/anchor/focus-return
IDs, combobox/dialog names and ARIA state, and conditional reason descriptions
for both trigger paths, including blank-message exclusion and absence of native
disablement or a negative tab stop.

Extended the existing executable `complex_selector` browser suite to assert direct
built-in click veto, ordinary Home key forwarding, exact custom ArrowDown event
sequence with no caller key callback, uncanceled custom ArrowUp forwarding,
custom click cancellation occurring too late to veto, and explicit custom content
close restoring focus. Added a permanently disabled built-in showcase case to test
focus/hover descriptions and rejection of ArrowDown, Enter, Space and click. The
custom disabled example must omit a native title and show only one tooltip. Grid
keyboard focus assertions require a nonzero visible outline, an in-viewport rect,
and center-point hit testing; they are behavioral geometry checks, **not** visual
parity comparisons. Existing scenarios retain caller grid/tree roles and names,
selection/Escape focus return and external-target focus preservation.

Local checks passed: standalone `rustfmt --edition 2024` (and `--check`),
`node --check tests/complex_selector.browser.mjs`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome/browser execution and shared suites were not run,
as requested; the coordinator must execute `complex_selector` and
`complex_selector_closure` Rust suites and the `complex_selector` browser suite.
No background service, manual device test or spoken-output check was performed.

**BLOCKED:** pinned appearance still lacks reproducible upstream captures with
recorded viewport/theme/fonts/rendering environment and an executable actual-output
image comparison. Focus-before-close-notification parity still needs an actual-close
acknowledgement in shared `src/popover/popover.js` and `src/popover/use_popover.rs`,
outside this assignment's allowed files. The reusable Rust `useGridFocus` port is
also absent: the fruit example retains caller-owned roving focus, while TreeList
owns tree navigation. A literal grid-hook migration needs a separately authorized
hook assignment (or approval of the documented adaptation). No parent closure or
visual parity is claimed.

## Closure assignment ComplexSelector-closure-13

Reviewed `AGENTS.md`, the port/recovery notes, saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (the unrelated Stack Toast verifier
correction), the current selector/showcase, and all three named template docs and
implementations fetched from `facebook/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The doc blob IDs are
`831335e50e2dbb023dcbd7a17e8a7cf3979c4781` (Deadline Picker),
`90ceb8b7ddc0c27b2869a7ca2d6c75006b1b271e` (Showcase), and
`e453ee6eba9d8cb3e13d5678045e2d3556397b22` (Tree Search).
All three requested behaviors already exist; no production code, CSS, or showcase
code was changed.

Extended the existing executable `complex_selector` browser suite:

- **13:** Apply commits Next week only after staging; custom edits commit the
  actual `2026-05-12 at 14:30` value, not just the initial date/time. The trigger
  stays unchanged and the popup stays open before Apply. Cancel discards edits to
  both custom fields; reopening compares their formatted values to the committed
  render. Existing scenarios retain preset Cancel, Escape and light-dismiss
  discard checks. The staged draft intentionally follows the assigned doc flow,
  rather than the upstream TSX's immediate per-edit commit.
- **14:** ArrowLeft/Down/Up, Home/End, top/left/right edge no-wrap, one roving tab
  stop, one unchanged selected cell, and no value commit during navigation.
  Existing assertions cover ArrowRight, keyboard selection, selected-cell initial
  focus, and selector focus return. The example's caller-owned roving logic is
  not a reusable `useGridFocus` port. Its native table rendering omits upstream
  emoji/supporting text and is not claimed to be a faithful visual port.
- **15:** Reopening restores the selected folder and clears the query; no-match
  search removes the tree without committing; trimmed uppercase search retains
  matching ancestors; TreeList ArrowRight/Left navigation keeps the popup open
  and one tab stop; pointer folder activation closes, commits `/Workspace/Roadmap`
  and restores trigger focus. Existing assertions cover filtered keyboard folder
  activation and its focus return.

Local checks passed: `node --check tests/complex_selector.browser.mjs`, evidence
JSON parsing, and `git diff --check`. Cargo, Chrome, shared suites and background
services were not run. The coordinator must execute the declared existing Rust
`complex_selector` / `complex_selector_closure` and browser `complex_selector`
suites. No manual device or spoken-output verification was performed.

**BLOCKED pinned appearance:** reproducible reference captures for these three
examples at the pinned revision (including viewport, theme, fonts, rendering
engine/version, and open/selected states) and an executable actual-output image
comparison fixture are missing. DOM, focus and value assertions do not prove
visual parity. No parent closure or appearance parity is claimed.

## Checklist follow-up

- **Implementation changes (04, 07, 10, 11):** Attached status replaces the disclosure mark with the shared severity glyph; detached status keeps the chevron; tooltip status puts a separately named severity button in the end slot. The trigger refers to the status tooltip (or an explicitly supplied status message ID). Neither focusing nor pressing the status button opens the dialog. The disabled reason still describes the actual focusable trigger and now also reveals on touch. A press on built-in control-box chrome uses the same cancelable click as the trigger.
- **Named examples (13–15):** Kept the saved staged Deadline Picker and Tree Search rather than rebuilding them. The fruit example retains its local two-axis roving focus, exposes the grid instructions, and paints the selected and keyboard-focused cells distinctly. The Tree Search delegates focus and activation to TreeList. There is no reusable Rust `useGridFocus`; the fruit grid is caller-owned example code, not a hook inside ComplexSelector.
- **Verification only:** Defaults and remaining variants, sizes, placement/alignment, caller value and async change state, handle transitions, style slots, custom trigger bindings, and focus ownership already existed. Added SSR assertions for markup and browser scenarios for keyboard grid navigation, deadline discard/apply, filtered tree selection, status and disabled tooltips, veto/callback ordering, imperative toggling, and optimistic value/busy state. Rust formatting, JavaScript syntax, and patch whitespace were checked. Cargo/SSR, WASM, the browser suite, geometry and visual parity (including at narrow widths), and assistive-technology verification remain unrun. The coordinator owns those runs and regeneration of `assets/astryx.css`.
- **Blocked shared-runtime parity (06/12):** The popup owns focus restoration, but `on_open_change(false)` currently reports the Rust visibility request before browser focus restoration. Matching upstream focus-before-notification across all dismissal paths needs an actual-close acknowledgement from `src/popover/popover.js`, forwarded through `src/popover/use_popover.rs`; both files are outside this assignment. The checklist stays open.
