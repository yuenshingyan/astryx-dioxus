# TextInput checkpoint

`src/text_input/` composes Field with a controlled native input. It supports text, password, email, search, telephone, and URL types, a decorative start icon, inherited size, and linked descriptions and status messages. Disabled inputs stay focusable and are omitted from form data; read-only inputs still submit.

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TextInput/TextInput.tsx` (`1238f45e2d9550e7fee049812637dba586f33665`), its English API, `hooks/useInputStatusIcon.tsx`, `utils/ime.ts`, and all seven template TSX and metadata files. InputGroup integration is separate and remains open.

## Behavior and API adapters

- `on_change` still receives a `String`. The additive `on_change_event` receives a cancellable value event after that callback, for typing and the [clear action](input-clear-button-port.md). Cancellation skips `change_action` but does not undo state the caller already committed. An approved action displays the latest request with a spinner and `aria-busy` while work settles. Editing stays available; older completions do not replace newer requests, and once all work settles the caller's `value` is authoritative. Explicit loading uses the same busy presentation and polite announcement.
- `has_status_tooltip` selects a trailing status button instead of an inline message. It leaves existing `status_variant` callers unchanged. Exposing the exact `status_variant: Tooltip` spelling remains open: it requires approval to extend the exhaustively matchable shared `FieldStatusPlacement` enum or replace the existing TextInput prop type. With no message, tooltip status has a decorative glyph rather than a button. With a message, both the button and input reference the generated tooltip ID; a caller's `message_id` still applies to inline status only.
- Disabled controls stay focusable and read-only, omit their form name, and ignore change/key callbacks. Disabled reasons are separate from validation and linked to the input. Read-only controls keep their submitted name and normal enabled colors. Native keyboard hints, spelling and correction are omitted when unset. Enter checks both composition and the web key-code 229 fallback; the ordinary keydown callback still sees composing events when enabled. `autocomplete` is forwarded without introducing a separate value source.
- Opt-in autofocus now also focuses on mount when another control already has focus. Clear still restores focus inside the activation on WebKit. The CSS source matches the pinned iOS coarse-pointer font floor to avoid focus zoom.
- All seven named examples were already present (TextInput:12–18). Search keeps the pinned TSX's visible labels and text type, rather than the hidden label mentioned in metadata. Types preserves the six editable fields from the TSX and demonstrates the metadata-only disabled/loading states in a separate group under the same heading. Icon artwork uses inline outline equivalents. Supplemental examples cover narrow wrapping filters, optimistic edits and cancellation, validation help, form submission, and editable loading.

## Verification only

- `tests/text_input.rs` covers defaults, native type/size/hint values, absent/explicit correction and spellcheck, semantic optionality, status associations, and form markup (TextInput:01–04, :06–10).
- `tests/text_input.browser.mjs` covers dynamic autofocus, synthesized IME/Enter and ordinary keydown, controlled rollback on cancellation, overlapping optimistic requests, explicit loading/clear/focus, validation and disabled tooltip interactions, form submission, and width/shrink/wrap (TextInput:02–03, :05–06, :09–11).
- The coordinator still needs to regenerate `assets/astryx.css` and run native/Wasm builds, SSR and browser suites. Real IME, AutoFill, mobile keyboard presentation and iOS zoom, touch tooltips, real assistive-technology announcements, and live comparison of all seven templates remain unverified. Keyboard hints do not change validation rules. Error without explanatory text and detached status without a message retain the pinned behavior.

## Blocked

- TextInput:02: tooltip behavior is available through `has_status_tooltip`, but exact `status_variant: Tooltip` parity would require approval for a public type change. Extending the shared enum requires changes outside this assignment in `src/field/component.rs` and its exhaustive conversion in `src/typeahead/types.rs`. A TextInput-specific replacement would require an API decision and a re-export in `src/lib.rs`. None of those files were changed.

## TextInput-closure-01 verification additions

Reviewed the saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(a Stack Toast verifier routing fix, not a TextInput patch) and
`docs/queue-recovery.md`. Re-read upstream `packages/core/src/TextInput/TextInput.tsx`
and `TextInput.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production behavior was retained without edits.

`tests/text_input_closure.rs` adds the complete attached/detached severity/message
matrix, omitted-placement default, independent correction/spellcheck tristates,
and explicit boolean state attributes and label/form associations. Existing
`text_input` Rust and browser suites remain declared alongside the new
`text_input_closure` Rust suite in
`docs/closure-evidence/TextInput-closure-01.json`. The tooltip API blocker above
remains: testing `has_status_tooltip` is not evidence that the exact
`status_variant: Tooltip` API exists. Optional/required conflict handling retains
one optional marker and no required semantics; it does not make conflicting
boolean props unrepresentable.

Only standalone rustfmt, JSON parsing, and `git diff --check` were run for this
assignment. Cargo and Chrome were intentionally not run; the coordinator must run
the declared suites on the combined commit. No new raster comparison, manual
device check, or spoken-output verification is claimed.

## TextInput-closure-05 verification additions

Re-fetched `TextInput.tsx` and `TextInput.doc.mjs` from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`; byte comparison matched the saved
closure-01 sources. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier routing,
not a TextInput patch) and the recovery notes. Assigned :05–08 behavior already
exists; no production component, CSS, or showcase changes were needed.

- `disabled_precedes_read_only_and_only_disabled_reasons_are_linked` adds the
  complete disabled/read-only/reason matrix, including disabled precedence,
  name omission, clear suppression, retained value, native focusability markup,
  and tooltip description linkage only for disabled controls with reasons.
- `unset_keyboard_traits_preserve_browser_defaults_for_every_native_type`
  asserts omitted hints/capitalization on all six native types, including URL.
  The existing complete hint-value test now also rejects added validation
  constraints (`pattern`, `min`, `max`, `step`, native `required`).
- The existing browser suite now attempts read-only typing and rechecks submitted
  form data, enters the disabled+read-only field using Shift+Tab, and explicitly
  rejects busy/spinner state after cancelled typing and Clear. Existing assertions
  already verify action ordering, overlapping optimistic requests, controlled
  rollback, explicit loading, disabled reason hover/focus and full read-only
  opacity/color.

Declared executable suites: Rust `text_input`, `text_input_closure`; browser
`text_input`. Only standalone rustfmt, JavaScript syntax checking, JSON parsing,
style bundle consistency and diff whitespace checks were run here. Cargo,
Chrome and services were not started; coordinator execution is still required.
These tests do not prove platform keyboard presentation or visual parity.

BLOCKED for device-specific :07–08 evidence: access to iOS Safari with a real
touch keyboard and Android Chrome/Gboard is required to verify native return-key
presentation and the iOS unset sentences/URL capitalization exception. Pinned
appearance would require reproducible upstream captures at the pin (fixed theme,
viewport, font and state) plus an executable raster comparison; no such reference
captures or comparison were supplied or produced. Read-only computed opacity is
an explicit property assertion, not a replacement for that comparison. No manual
device checks or spoken-output verification are claimed. Parent closure remains
with the coordinator.

## TextInput-closure-09 verification additions

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a Stack Toast
verifier routing fix, not a saved TextInput patch), `docs/queue-recovery.md`,
and the current component, CSS ownership, showcase and tests. Re-fetched and
read upstream `TextInput.tsx`, `TextInput.doc.mjs`, `TextInputShowcase.tsx` and
`TextInputShowcase.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Assigned :09–12 behavior already exists; production, CSS and showcase were not
changed.

- `autocomplete_tokens_do_not_replace_the_controlled_value` checks omitted,
  off, username, new-password, one-time-code, email, tel, street-address and
  section/shipping tokens with empty/nonempty caller values, asserting exact
  native attribute forwarding and unchanged rendered value.
- `optional_anatomy_keeps_label_description_and_submission_associations` checks
  visible/hidden labels with description/status IDs, placeholder, label help
  content/name, decorative start icon, status glyph, spinner, named Clear,
  submission name and whole-field width markup together.
- `text_input` browser now checks each IME guard independently: native
  `isComposing`, composition lifecycle state without that flag, and keyCode 229
  each leave Enter count zero while incrementing ordinary keydown. ArrowDown
  increments only keydown; subsequent normal Enter increments both. Password
  editing plus a parent rerender preserves both `new-password` and the accepted
  controlled value. AX names include Name and hidden Filter projects; the label
  help button reveals its exact tooltip on focus. The pinned basic example's
  headings, initial empty value, Name label and exact placeholder are asserted.
  Existing assertions cover Clear reset/focus, submitted read-only name/value,
  300px field/control/label width, row shrink/no overflow and HStack wrapping.

Declared executable suites: Rust `text_input`, `text_input_closure`; browser
`text_input`. Cargo, Chrome, services and manual device checks were not run;
coordinator execution on the combined commit is required. Standalone rustfmt,
JavaScript syntax, JSON parsing and diff whitespace checks are recorded with
this assignment, not as runtime suite passes. No spoken-output claim is made.

BLOCKED for pinned appearance (:11–12): no reproducible rendered upstream
reference captures are supplied. Required prerequisite: captures of the pinned
basic showcase and field/row states with fixed theme, viewport, font, device
scale and focus/state, plus an executable raster comparison against equivalent
Dioxus captures. The new DOM/AX/geometry assertions are not a visual comparison.
Real Japanese/Chinese/Korean IME conversion and native AutoFill/password-manager
integration also remain unverified; those need a real IME and a configured
browser AutoFill environment. Synthetic key events and native autocomplete
attributes prove only their explicitly tested contracts. Parent closure remains
with the coordinator.

## TextInput-closure-13 verification additions

Reviewed the saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verifier routing, not a TextInput patch), recovery notes, component,
showcase and existing tests. Fetched and read `TextInput.tsx` and all four assigned
Icon/Search/Sizes/States TSX and metadata files at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production behavior and
examples were retained; no component, showcase or stylesheet changes were needed.

New executable browser suite `text_input_closure` verifies the actual showcase:

- Icon: exact labels, native types, initial values and placeholders; three
  distinct decorative leading SVG hints; independent editing of all fields.
- Search: exact initial values and placeholders, visible labels and text types
  per TSX (not the contradictory hidden-label metadata), decorative search icons,
  contextual Clear names/visibility, and Enter activation clearing both fields
  and restoring input focus.
- Sizes: exact labels/placeholders, sm/md/lg mapping, increasing positive control
  heights, and independent editing.
- States: all six initial rows, exact severity/message associations, error-only
  invalid semantics, decorative glyphs including message-less error, validation
  field editing, blocked disabled edits, and busy/decorative loading spinner.

Existing Rust suites `text_input` and `text_input_closure` already cover generic
size attributes, clear gating/localization and the inline status matrix. They and
browser suites `text_input` and `text_input_closure` are declared in
`docs/closure-evidence/TextInput-closure-13.json`. Only JavaScript syntax, JSON
parsing and diff whitespace checks were run here. Cargo, Chrome and services
were intentionally not started; runtime execution belongs to the coordinator.

BLOCKED for pinned appearance on :13–16: reproducible rendered upstream captures
of these four examples at the pin are missing. Required prerequisites are a fixed
theme, bundled font, viewport, device scale and focus/value/state capture recipe,
the resulting upstream references, and an executable raster comparison against
equivalent Dioxus output. In particular, distinct outline paths do not prove
Heroicons artwork parity, and monotonic heights do not prove size/paint parity.
No visual comparison, manual device check or spoken-output verification is
claimed. Search live comparison and parent closure remain with the coordinator.

### Closure-13 integration repair

The coordinator's integration log reports the Rust suites and `text_input`
browser suite passing, but `text_input_closure` timing out at the first Search
Clear Enter activation. The new test omitted the carriage-return `text` from
CDP `Input.dispatchKeyEvent`; the existing `input_clear_button` suite includes
it for Chromium's native Enter activation. Added `text: '\r'` to keydown and an
explicit focused-Clear assertion before activation. The assertions for cleared
value, removed button and restored input focus remain unchanged. No production
code changed. Re-read the four pinned TSX/metadata pairs and saved Git/recovery
notes before this repair.

Local repair checks: `node --check tests/text_input_closure.browser.mjs`, JSON
parsing and `git diff --check`. Cargo, Chrome and services were not run; the
coordinator must rerun the declared suites. Pinned visual reference prerequisites
above remain missing.

## TextInput-closure-17 verification additions

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verifier routing, not a TextInput patch), recovery notes, current
component, showcase and tests. Fetched and read `TextInput.tsx`,
`TextInputStatusVariant.tsx`, `TextInputTypes.tsx` and both template metadata files
at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Both assigned examples already
exist; production, showcase and stylesheet files were left unchanged.

Extended executable browser suite `text_input_closure`:

- Status variant (:17): exact labels, types, initial values and placeholders;
  attached/detached message IDs and exact error text, placement attributes,
  error semantics, control-versus-message glyph ownership, common message/control
  parent, independent editing and exact supporting captions.
- Types (:18): six exact initial rows, text/password/email native types, linked
  description, Required/Optional markers and required-only ARIA (without native
  constraint validation), named label-help button with exact open tooltip content,
  and independent controlled edits. The separate metadata-only group asserts
  disabled retained value/blocked typing, and loading busy/decorative spinner
  with no native editing lock. Pinned TSX itself has no disabled/loading rows;
  they remain explicitly supplemental, not asserted as TSX contents.

Existing Rust `text_input_closure` tests
`inline_status_matrix_preserves_severity_message_and_placement` and
`omitted_status_placement_is_attached` cover the full severity/message matrix
and default placement, so no duplicate Rust tests were added. Declared executable
suites: Rust `text_input`, `text_input_closure`; browser `text_input`,
`text_input_closure`. Local checks: JavaScript syntax, evidence JSON parsing and
`git diff --check`. Cargo, Chrome and services were not started; the coordinator
must execute these suites on the combined commit. No manual device or
spoken-output check is claimed. Parent closure remains coordinator-owned.

BLOCKED for pinned appearance on :17–18: reproducible rendered upstream reference
captures are missing. Required prerequisites: captures of both pinned examples
with fixed theme, bundled font, viewport, device scale and focus/value/state,
and an executable raster comparison against equivalent Dioxus output. The added
DOM and interaction assertions are not an appearance comparison; no visual parity
is claimed.

## Historical verification

The earlier attached-status follow-up reused the FieldStatus artwork for decorative severity glyphs, leaving detached messages to render their own glyphs. At that checkpoint, `cargo-slot test --locked --test text_input` passed (2 tests), covering glyph placement and hiding from assistive technology, error semantics, and message association. Formatting and bundle checks passed then; no browser, visual, or spoken-output verification was run for that checkpoint.

Before this follow-up, all five Rust checks and four Chrome suites passed. SSR verified the hidden label association, native search type, and disabled form semantics. Chrome verified editing, focus retention, description and validation associations, and disabled versus read-only form submission. The loading follow-up passed the CSS bundle check, all five Rust checks, and the TextInput, InputClearButton, Field, and showcase-navigation Chrome suites. Chrome verified spinner placement, editing and clearing while busy, focus retention, and removal of the busy state. The Spinner motion suite was not rerun. Published visual parity and spoken output were not verified; the checklist remains open.
