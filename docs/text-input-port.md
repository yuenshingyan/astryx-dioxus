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

## Historical verification

The earlier attached-status follow-up reused the FieldStatus artwork for decorative severity glyphs, leaving detached messages to render their own glyphs. At that checkpoint, `cargo-slot test --locked --test text_input` passed (2 tests), covering glyph placement and hiding from assistive technology, error semantics, and message association. Formatting and bundle checks passed then; no browser, visual, or spoken-output verification was run for that checkpoint.

Before this follow-up, all five Rust checks and four Chrome suites passed. SSR verified the hidden label association, native search type, and disabled form semantics. Chrome verified editing, focus retention, description and validation associations, and disabled versus read-only form submission. The loading follow-up passed the CSS bundle check, all five Rust checks, and the TextInput, InputClearButton, Field, and showcase-navigation Chrome suites. Chrome verified spinner placement, editing and clearing while busy, focus retention, and removal of the busy state. The Spinner motion suite was not rerun. Published visual parity and spoken output were not verified; the checklist remains open.
