# Chat Composer: plain-text checkpoint

`src/chat/chat_composer.rs` composes the existing ChatComposerInput and ChatSendButton. The caller can own the draft or let the composer keep it locally. Enter and Send submit trimmed nonblank text and request clearing the draft. Stop remains available while editing is disabled. The composer also provides drawer, header, and footer action slots.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatComposer.tsx` (`ac67fbeb71b70ae4d1039705ad2d821dcce89dfb`), its spec (`d96536c26f36578b77a040ecf4d62d7fcc196bfd`), and the showcase (`0eb011e4792727bee6de8915c386b79df53a3df7`). The adapted showcase retains the width and placeholder and uses a simulated running state to exercise Stop. It does not send any messages over a network.

All five Rust checks and the Chat Composer, Chat Composer Input, Chat Send Button, and showcase-navigation Chrome suites passed. The focused suite verified blank-input gating, button and keyboard submission, draft clearing, and Stop while the editor was disabled. At that checkpoint custom input and send-button slots, status announcements, density options, rich entry, and visual parity remained open; later audits below narrow those gaps. The checklist remains open.

## ChatComposer-closure-01 audit

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and the pinned upstream implementation and spec above.
The saved result is the baseline, not proof of closure. The recovery notes list no
verified ChatComposer recovery. No production behavior was changed in this audit.

Added `chat_composer_closure` SSR assertions for enabled editor/disabled empty Send
defaults, disabled nonempty draft, and enabled Stop without an optional callback
while the editor is disabled. Added controlled and fixed-owner showcase fixtures
and `chat_composer_closure.browser` assertions for edit callbacks, parent value
replacement, trimmed Send and Enter submissions, clear requests, and a parent that
declines clearing. The existing `chat_composer.browser` suite covers uncontrolled
editing, blank gating, trimming, clearing, and stopping disabled streaming work.
These are executable suites, not execution results from this assignment.

Remaining assigned gaps:

- **01:** No density prop exists. Pinned `compact` changes body padding/gap;
  `balanced` and `spacious` intentionally have identical source geometry (FR6).
  Do not invent a distinct spacious layout while upstream OQ3 is open.
- **02:** No elevation prop or keyboard-only editor focus-ring integration exists.
  A DOM/class assertion would not establish pinned visual parity. **BLOCKED:**
  reproducible pinned reference captures (theme, viewport, font, density,
  elevation, hover, keyboard-editor focus, pointer-editor focus, action focus)
  and permission to store their fixtures outside this assignment's allowed files
  are needed for an actual pixel-comparison test. No visual comparison was run
  or supplied here.
- **03:** Existing draft ownership and submission behavior is covered by the
  existing uncontrolled browser suite and the new controlled suite, pending
  coordinator execution.
- **04:** Default flags and send/stop controls are covered, but the default editor
  is still a textarea. Token capability depends on completing the upstream-owned
  ChatComposerInput rich editor, serialized-token insertion/serialization and
  context integration; standalone token rendering is not equivalent. See
  `chat-composer-input-port.md`. This part remains incomplete.

Local verification: Node syntax check for the new browser suite, evidence JSON
parsing, direct rustfmt on the two changed Rust files, and `git diff --check`. Cargo, Chrome, services, device checks, spoken output and
visual captures were not run. Coordinator execution is required for both new
suites and the existing `chat_composer` browser suite. Parent closure stays open.

## ChatComposer-closure-05 audit

Reviewed `AGENTS.md`, the composer/input/drawer port notes, the saved composer at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md` (no verified
composer recovery). Read pinned `packages/core/src/Chat/ChatComposer.tsx` and its
spec, plus `packages/cli/assets/templates/blocks/components/ChatComposer/ChatComposerAttachments.{tsx,doc.mjs}`
at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **05 — BLOCKED:** The implementation has no status object or position prop.
  A complete enum-first status API needs public status/position types re-exported
  through `src/lib.rs`; approval to edit that file is required, as it is outside
  this assignment's allowlist. No status implementation or passing status test
  is claimed. It also needs the pinned semantic icons and shared announcement
  channel (assertive error, polite warning, silent initial/messageless status),
  not just a colored DOM node. Pinned appearance remains unverified: reproducible
  pinned reference captures (theme/font/viewport and both types/positions) and
  permission to store reference images are required for an actual pixel comparison.
- **06 — implemented, execution pending:** Added optional `input` and `send_button`
  replacement slots; the other five slots and default `Type a message...` already
  existed and were left unchanged. `defaults_render_enabled_editor_and_empty_disabled_send`
  now asserts the exact placeholder. `all_seven_slots_render_in_composition_order_and_replace_defaults`
  asserts drawer/body/header/input/footer/send ordering and absence of default
  textarea/Send. `input_and_send_replacements_are_independent` checks individual
  fallbacks and no empty header. The browser suite checks seven marked slot nodes
  in DOM order and absence of default controls. These are structural assertions,
  not appearance comparisons or evidence of context integration.
- **07 — BLOCKED:** The existing context is private and only contains send state
  and a zero-argument submit callback; it lacks public value/change/disabled/
  placeholder and registered focus control. Publishing `use_chat_composer_context`
  and its contract through `src/lib.rs` requires permission to edit that excluded
  file. The current submit callback must also accept and validate the custom
  editor's supplied value rather than use a captured draft. Body-click focus
  registration/fallback is absent. No custom-input interoperability is claimed;
  the static slot fixture demonstrates replacement only.
- **08 — implemented, execution pending:** Added the exact named **ChatComposer —
  Attachments** recipe with the pinned six filenames and 450px/max-100% wrapper,
  using existing Drawer and removable Token behavior without production changes
  to those components. Unlike upstream's no-op example callbacks, removals update
  caller-owned files and count. `chat_composer_closure.browser` asserts all six
  named remove buttons, Enter removal, sibling retention, count 5, collapse/inert
  and reopen persistence, removal down to zero, and preservation of an edited
  draft. The drawer's separate image-attachment recipe is not substituted for
  this recipe. No pinned appearance comparison was performed.

Local checks: direct rustfmt, Node syntax check, JSON parse, and `git diff --check`.
Cargo, browser execution, services, screenshots, device and spoken-output checks
were not run. Coordinator should run `chat_composer_closure` (Rust and browser),
`chat_composer.browser`, and `chat_composer_drawer.browser`; full shared checks
remain coordinator-owned. Parent closure stays open.

## ChatComposer-closure-09 audit

Read `AGENTS.md`, the composer/input/drawer/dictation port notes, recovery notes
(no verified composer recovery), and the saved Git tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That commit changes the Stack Toast
verifier, not composer recipes. Fetched and reviewed the composer source, doc,
spec, and all four assigned `.tsx`/`.doc.mjs` pairs directly from Meta Astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **09 — BLOCKED:** There is still no elevation API or keyboard-only body focus
  treatment. Adding an enum-first elevation API with an accessible public type
  needs permission to edit excluded `src/lib.rs` for its re-export. No fake Flat
  recipe or CSS-only substitute was added. Pinned text-input rest/hover/focus
  treatment must be implemented before comparing it.
- **10 — behavior added, execution pending:** Added the named **ChatComposer —
  Footer Actions** recipe, model menu (Auto, Model A/B/C), settings menu
  (Preferences, Keyboard shortcuts, About), and medium ghost microphone button
  in send actions. The pinned mic has no click handler: this is deliberately not
  a speech-recognition demo. Menu selections report locally instead of the
  upstream no-op callbacks. `footer_actions_recipe_has_both_menu_triggers_and_mic_before_send`
  asserts two menu triggers and mic/Send order. The browser suite opens both
  menus by ArrowDown, compares every item label, selects the last item by End +
  Enter, checks closure and restored trigger focus, and submits a trimmed draft.
- **11 — composition added, execution pending:** Added the named **ChatComposer —
  Full Featured** recipe with the five pinned filenames, removable drawer,
  Mention/Attach file actions, Context window progress at 50, custom input,
  footer menus, mic and default Send/Stop. The custom input is explicitly wired
  to a caller-owned draft; it is **not** proof of the missing public context
  contract. `full_featured_recipe_composes_five_files_progress_and_custom_editor`
  checks filenames, progress value, labels and exactly one custom editor. The
  browser suite checks all menu labels/keyboard selection, header callback
  output, drawer inert collapse/reopen, 5→4 attachment count, draft preservation,
  retained progress value/persistent mic, and trimmed Send/Enter submission with clear
  and Stop restoration. No automatic timeout is added; the local simulation
  stops on explicit Stop rather than upstream's 3-second timer. Header demos
  report via output rather than Toast. Default sendButton remains the fallback,
  as in the pinned recipe; "all slots" does not mean a replacement sendButton.
- **12 — existing behavior retained:** The original first composer already had
  the pinned 450px/max-100% wrapper and `Type a message…` placeholder. Only an ID
  was added for stable targeting; its production implementation is unchanged.
  `named_showcase_retains_pinned_placeholder_and_width` asserts those values,
  one editor and no menus; the browser suite asserts the same named fixture.
  Existing `chat_composer` browser coverage exercises blank gating, trimmed
  button/Enter submission, clearing and Stop while the editor is disabled.

These are behavioral/composition adapters, not faithful appearance ports. Menu
triggers currently omit the upstream sparkles/settings artwork, and the native
textarea does not match the upstream rich editor's sizing. **Pinned visual parity
for 09–12 is BLOCKED:** supply reproducible captures from the pinned upstream
runtime with recorded theme, fonts, viewport and rest/hover/pointer-editor-focus/
keyboard-editor-focus/action-focus states (including open menus and drawer
states), then add actual pixel comparisons against Dioxus output. No reference
images or visual-comparison results were available or fabricated. DOM assertions
above are not offered as visual evidence. Fixtures may be stored under the
allowed `tests/fixtures/chat-composer-closure/` once references exist.

Local checks: direct rustfmt on the changed example and Rust suite, Node syntax
check for `chat_composer_closure.browser`, evidence JSON parse and `git diff --check`.
Cargo, Chrome, background services, captures, manual device and spoken-output
checks were not run. Coordinator must execute `chat_composer_closure` (Rust and
browser) and existing `chat_composer` browser coverage, plus the shared checks.
No checklist or parent closure is changed.

## ChatComposer-closure-13 audit

Reviewed `AGENTS.md`, the saved Git result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes, not a
composer closure), `docs/queue-recovery.md` (no verified composer recovery), and
the current composer, input, showcase and focused suites. Read upstream
`packages/core/src/Chat/ChatComposer.tsx` and the Simple, Streaming and Validation
`.tsx`/`.doc.mjs` recipe pairs from `facebook/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **13 — behavior already implemented:** Added a named **ChatComposer — Simple**
  fixture with the upstream 450px/max-100% wrapper and default placeholder.
  Its caller reports submissions in an output rather than logging user content.
  `simple_recipe_uses_default_placeholder_and_empty_send_guard` checks the exact
  placeholder, one editor, width and disabled empty Send in SSR.
  `chat_composer_closure.browser` checks whitespace rejection, trimmed button and
  Enter submissions, clearing and re-disabled Send. No production code changed.
- **14 — behavior already implemented:** Added **ChatComposer — Streaming** with
  the exact upstream initial draft, placeholder and idle/running instructions.
  Unlike the older disabled-editor showcase, this recipe keeps editing enabled,
  as upstream does. `streaming_recipe_starts_with_pinned_draft_and_enabled_send`
  checks its initial draft/placeholder, enabled editor/Send and absent Stop.
  Browser assertions check submission/clear, Send-to-Stop replacement, enabled
  Stop, pointer cancellation, restart via Enter, keyboard cancellation and exact
  stop callback counts 1 and 2. This is a local simulation, not network generation.
  Explicit Stop replaces the upstream five-second completion timer; there is no
  background operation, timer-lifetime policy or claim of automatic completion.
  Existing `chat_composer.browser` additionally covers Stop with a disabled editor.
- **15 — BLOCKED:** Current production props have no status or status-position
  API, so neither the pinned error-above nor warning-below recipe exists. Do not
  substitute arbitrary sibling text or claim a passing validation test. As in
  closure-05, the exact prerequisite is permission to edit excluded `src/lib.rs`
  to re-export public enum-first status/position types, followed by implementing
  the pinned semantic icons, shared announcement behavior and status rendering.
  This assignment does not add a partial status implementation.

**Pinned appearance for 13–15 is BLOCKED:** reproducible captures from the pinned
upstream runtime with recorded theme, font, viewport and relevant editor/action
states (plus both validation positions), and permission to store reference images
outside the current allowlist, are required before an actual pixel-comparison
test can be added. No captures or output comparison were supplied or fabricated;
SSR/DOM checks here prove behavior/composition only, not visual parity.

Local checks: direct rustfmt on the changed example and Rust suite, Node syntax
check, evidence JSON parse, and `git diff --check`. Cargo, Chrome, services,
manual device checks, spoken-output checks and screenshot comparisons were not
run. Coordinator must execute `chat_composer_closure` (Rust and browser) and
existing `chat_composer` browser coverage. Parent closure remains open.

### Integration repair

The coordinator's integration check at `fbcce087de36e148c814285508ed0ae33a11ae74`
reported 7 passing SSR tests and one failure in
`footer_actions_recipe_has_both_menu_triggers_and_mic_before_send`. The test
incorrectly required `aria-label` on text menu triggers. The captured SSR output
and existing DropdownMenu implementation show visible Auto/Settings labels;
these text buttons derive their accessible names from content. Corrected only
the test to extract the two menu-trigger buttons in order and assert their
visible label spans, retaining explicit Microphone/Send icon-button labels and
mic-before-Send order. Production behavior is unchanged.

Repair checks: direct rustfmt, assertions against the coordinator's saved SSR
failure output, JSON parsing, Node syntax check, and `git diff --check`. No Cargo,
Chrome or services were run; coordinator must rerun the declared suites. The
Flat API/re-export approval and reproducible pinned visual references described
above remain blockers.

### Streaming keyboard integration repair (79fb52d2)

The coordinator reported all 10 focused SSR tests and `chat_composer.browser`
passing, but `chat_composer_closure.browser` timed out waiting for the second
Streaming Stop callback. The final Enter used the generic raw-key helper,
which omits Enter's text. Replaced only that activation with CDP keyDown including
`text: '\r'` and keyUp, matching the existing executable ChatSendButton browser
suite's native button activation. Added an explicit focused-Stop assertion before
activation; retained the exact second callback count and Send/Stop replacement
assertions. No synthetic click substitutes for this keyboard check, no retries
were added, and production code is unchanged.

Repair checks: Node syntax check, evidence JSON parse and `git diff --check`.
Cargo, Chrome and services were not run; browser execution remains coordinator-owned.
The status API/re-export approval and pinned visual reference blockers for
requirements 13–15 remain unchanged.
