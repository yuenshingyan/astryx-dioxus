# TextArea checkpoint

## TextArea-closure-13 audit

Integration repair for `0dfea8b1`: the browser suite's global AX name lookup
selected another showcase component's “Error message” textbox (`sarah@`). The
suite now resolves each recipe textarea through CDP `DOM.describeNode` and
`Accessibility.getPartialAXTree`, asserts matching `backendDOMNodeId` and textbox
role, then compares its accessible name, value and description. The Description
and Meeting notes assertions use the same identity-scoped lookup. No production
code changed. Node syntax, evidence JSON parsing and whitespace checks passed;
Cargo and browser execution remain delegated to the coordinator. Existing counter
and visual-reference blockers below remain unresolved.

Reviewed `AGENTS.md`, recovery notes, the saved TextArea files at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the counter/shared utility at
`79d8e87680aa53e384073b2c80390c970685006d`. Freshly read upstream
`TextArea.tsx` and all four assigned `TextAreaCharacterCount`, `TextAreaStates`,
`TextAreaValidation`, and `TextAreaWithIcon` template sources and docs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production behavior and the three supported recipes already exist; no component,
showcase, or CSS changes were needed. Extended `text_area_closure.browser` with:

- **14:** exact recipe label/value/placeholder and required/disabled/busy state
  matrix, decorative spinner presence, accepted required-field editing,
  disabled edit prevention with retained focus/tab stop, and loading-field
  restoration of declined edits. The pinned loading example intentionally has a
  no-op change handler; the existing `text_area.browser` separately verifies
  accepted edits while loading and retained focus.
- **15:** exact four initial values, severities, invalid semantics, attached
  message text/ID associations and on-control glyphs, including an error with no
  message or description ID. Edits to every field remain controlled; AX-tree
  assertions check native accessible names, edited values and exact descriptions.
  Existing Rust severity/placement/message matrix assertions remain declared.
- **16:** pinned compose example starts empty, has the expected description and
  placeholder, and a decorative leading SVG outside the textarea; new multiline
  editing and AX name/value/description assertions extend the existing checks.
  The upstream doc mentions chat as a possible hint, but the actual pinned
  template renders only the compose pencil; no extra chat example was invented.

**BLOCKED 13:** `max_length` and the shared grapheme counter are absent. Recovering
only the local example would not compile or implement under/over-limit behavior.
Prerequisite: coordinator recovery/approval of the saved shared owner/export
files `src/utils/mod.rs`, `src/utils/characters.rs`,
`src/utils/characters/tables.rs`, `src/lib.rs`, plus
`docs/unicode-data-license.txt` and `scripts/generate_grapheme_tables.py`, all
outside this assignment's allowlist (or approval of an alternative shared
segmentation dependency/owner). Then recover the counter/example and test counts
under/over 280, untruncated edits, invalid/error styling and non-color warning.
No scalar-count or native-maxlength substitute was added.

**BLOCKED pinned appearance (13–16):** no reproducible pinned upstream reference
captures or executable raster-comparison fixture are available. Prerequisite:
reference captures at the pinned revision with fixed browser, fonts, theme,
viewport and device scale, and a test comparing equivalently configured port
captures against those references. Behavioral/AX assertions above are not visual
parity evidence.

Node syntax checking, evidence JSON parsing and `git diff --check` were run.
Cargo, Chrome, services, manual device checks and spoken-output checks were not
run. Declared Rust/browser suites require coordinator execution; this audit does
not claim they passed. Parent closure and the checklist remain with the
coordinator.

## TextArea-closure-09 audit

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, the saved implementation and
notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and saved counter work
`79d8e87680aa53e384073b2c80390c970685006d`. Freshly fetched upstream
`TextArea.tsx`, `TextArea.doc.mjs`, `utils/characters.ts`, and the showcase
source/doc at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
No production or CSS changes: supported behavior already exists.

- **09:** `text_area_closure` now asserts the native label association,
  description/status ID references, placeholder, named label-help button and
  tooltip content, caller start content, semantic leading SVG, and simultaneous
  decorative start content/spinner/status overlays. The existing severity matrix
  covers attached/detached status with absent, empty and nonempty messages.
- **11:** `native_utf16_caps_are_present_in_ssr_without_counter_or_controlled_truncation`
  checks native caps 0/1/2/4 in server-rendered HTML, preserved emoji/flag/multiline
  over-length controlled content, and absence of counter/invalid/description
  coupling. The existing `textarea_renders_initial_text_and_native_limit` remains.
  Browser enforcement was not rerun. Applications must independently validate
  `value.encode_utf16().count()` against the native cap on the server; UI limits
  cannot validate requests that bypass the browser. No application submission
  validator is introduced in this rendering component.
- **12:** The existing `TextAreaShowcase` matches the pinned source's empty
  Description field and `Enter a description...` placeholder. New executable
  `text_area_closure.browser` asserts these defaults, native accessible name,
  controlled editing, placeholder visibility after input, and leading-icon
  description association. It is behavioral evidence, not visual parity.

**BLOCKED 10:** No `max_length` prop or exported `characterCount`/Rust equivalent
exists in the current implementation. Recovery `79d8e87` requires shared
`src/utils/characters.rs`, `src/utils/characters/tables.rs`, `src/utils/mod.rs`,
`src/lib.rs`, `docs/unicode-data-license.txt`, and
`scripts/generate_grapheme_tables.py`, all outside this assignment's allowlist.
Prerequisite: coordinator recovery/approval of that shared utility and export
(or approval of a grapheme dependency and its shared owner), then counter,
warning/color, zone-announcement and exported-count assertions. Do not recover a
partial counter or replace grapheme counting with scalar/UTF-16 length.

**BLOCKED pinned appearance (09/12):** No reproducible pinned upstream reference
captures and executable raster-comparison fixture were supplied. Prerequisite:
reference captures at the pinned revision with fixed browser, fonts, theme,
viewport and device scale, plus a comparison against equivalently configured
port output. DOM assertions do not establish pinned appearance.

Standalone rustfmt, Node syntax checks, JSON parsing and `git diff --check` were
run locally. Cargo, Chrome, background services, manual device checks and spoken
output were not run. Suites in `docs/closure-evidence/TextArea-closure-09.json`
are declared for coordinator execution, not reported as passed. Parent closure
and the checklist remain with the coordinator.

## TextArea-closure-05 audit

Integration repair: explicitly typed the keyboard-hints example's `onkeydown`
closure parameter as `KeyboardEvent`, matching TextArea's existing callback prop.
This addresses the reported E0282 at integration checkpoint `151d37a7` without
changing handler behavior. `git diff --check` passed; Cargo and Chrome remain
unrun per assignment, so compilation and executable suites require coordinator
verification. The pinned-appearance prerequisite below remains unchanged.

Reviewed `AGENTS.md`, recovery notes, and the saved TextArea implementation at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`; its component is unchanged in this
worktree. Freshly read upstream `TextArea.tsx`, `TextArea.doc.mjs`, and
`Field/textEntryTraits.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Requirements 05–08 already have production support; no production or CSS edits
were needed.

Extended `tests/text_area.rs` with exact native-token assertions for every
EnterKeyHint, InputMode, and AutoCapitalize variant, omitted default hints,
unmodified controlled content, and unchanged multi-token autocomplete. Extended
`tests/text_area.browser.mjs` to assert read-only edit prevention, retained form
value, opacity/color regression checks, disabled precedence and native tab stop.
Existing hover/focus reason and send-key newline assertions are retained.
`examples/showcase/text_area.rs` adds a keyboard-hints example for the browser
suite: numeric mode accepts letters/emoji, and only the caller's explicit Enter
handler prevents the newline. This is deliberately separate from the default
Return-as-line-break example.

Evidence and executable suites are declared in
`docs/closure-evidence/TextArea-closure-05.json`. Cargo, Chrome, background
services, and device/spoken-output checks were not run. The coordinator must run
the declared Rust and browser suites. Standalone rustfmt, Node syntax checking,
evidence JSON parsing, and whitespace checks were run locally.

BLOCKED for pinned appearance: no reproducible upstream read-only/disabled
reference captures or matching raster-comparison fixture are available. Exact
prerequisite is captures rendered at the pinned revision with fixed theme,
fonts, browser, viewport and scale, plus a test comparing identically configured
port captures against them. Computed DOM/CSS checks above do not prove visual
parity. Actual iOS/Android key labels, keyboard layouts, default sentence
capitalization and alias behavior remain browser/device-owned and unobserved;
observational closure requires coordinator-provided device execution/captures.
Parent closure remains with the coordinator.

`src/text_area/` composes Field with a native vertically resizable textarea. It supports caller-controlled text, configurable rows and size, optional start icon, native UTF-16 length limits, and linked field descriptions and status. A disabled field is focusable but read-only and omitted from form data; a read-only field still submits.

Sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TextArea/TextArea.tsx` (`03620f0362599897d75f8a6175021f28cce24c2e`), its English API and spec (`5b3934c97253e8f0065dc798201f7ef19490eb46`), `hooks/useInputStatusIcon.tsx`, `Field/fieldStatusPlacement.ts`, `utils/characters.ts`, and the five `blocks/components/TextArea` templates. The prior verification below describes the checkpoint before the agent-05 follow-up.

All five Rust checks and three Chrome suites passed. SSR verified the initial multiline content and native length limit. Chrome verified multiline editing, retained focus, label and description associations, and form submission behavior. The native editing follow-up adds autocomplete and spellcheck hints, an autofocus request, and focus, blur, and paste callbacks. The bundle check, all five Rust checks, and the TextArea, TextInput, Field, and showcase-navigation Chrome suites passed. Chrome verified the hint properties and event delivery, using a synthetic paste event without accessing the system clipboard. The loading follow-up adds caller-controlled `is_loading`. TextArea exposes `aria-busy` and reserves space at the inline end for a decorative spinner without blocking editing. The CSS bundle check, all five Rust checks, and the TextArea, TextInput, Field, and showcase-navigation Chrome suites passed. Chrome verified multiline editing and retained focus while busy, plus restoration of the original padding when loading ends. The Spinner motion suite was not rerun. Actual clipboard insertion, browser suggestions, autofocus behavior, visual parity, and spoken output were not verified. The checklist remains open.

The resize-grip follow-up adopts the pinned source's unpadded block frame and stacking level. The native textarea fills the frame inside its border and owns its text padding and vertical resize grip; the start icon and loading spinner remain overlays rather than consuming space in the frame. `html_max_length` remains a native `maxlength` passthrough. The focused SSR suite checks the overlay markup and the unchanged native length limit. The browser suite now asserts that the textarea fills the frame both idle and loading, but it was not run for this follow-up; actual grip dragging and visual parity remain unverified. Caller-supplied description IDs are still open.

The keyboard follow-up forwards `has_auto_correct` as `autocorrect="on"` or `"off"`; leaving it unset leaves the browser in charge. `enter_key_hint`, `input_mode`, and `auto_capitalize` are optional native hints. They neither validate input nor change what Enter does. On coarse-pointer WebKit with `-webkit-touch-callout` support, the textarea font is floored at `1rem` to avoid iOS focus zoom. These changes follow the pinned TextArea spec and Field-owned `textEntryTraits.ts` (`26f86c5d1d3144a3a2f34462e57a388b60ba7fff`). The three focused TextArea SSR tests passed, including attribute presence and omission and an over-length controlled value with native `maxlength`. Actual mobile keyboard and zoom behavior were not checked.

## Agent-05 follow-up

- **02, 09:** Attached status now uses the shared status glyph inside the control, even when there is no message. Detached status still delegates its message and glyph to FieldStatus. The status glyph and spinner reserve space independently.
- **03–05:** Optional overrides required consistently in the label and control. `onmounted` exposes the actual textarea, and `onkeydown` can override native key behavior. `disabled_message` anchors the shared tooltip to the frame without removing the textarea from the tab order. The textarea, not the frame, references the reason in its description. Disabled still wins over read-only and does not submit.
- **04:** `change_action` receives the proposed text and input event after the synchronous `on_change` and `on_change_event` callbacks. Preventing the event skips the action. Dioxus has no React transition hook; a scoped task displays the latest proposal while its action is pending, then returns to the caller's controlled value. Older completions cannot clear a newer proposal. Callers own persistence and the ordering of writes to the controlled value.
- **12, 14–16:** Added the pinned placeholder, required/disabled/loading, validation, and leading compose-icon examples. Kept the mounted ref, events, and form demo separate, and added a deterministic optimistic-edit demo.

### Verification only

- **01, 06–08:** Existing size/rows and keyboard-hint implementations were retained. Added coverage for the sizes/rows and for Return inserting a line break with `enterkeyhint="send"`. Mobile keyboard labels, capitalization, correction, and autocomplete suggestions still need device verification.
- **11:** Retained native `maxlength` passthrough. Prior SSR coverage verified the attribute and preservation of a controlled value longer than that limit. Browser enforcement was not rerun. Validate the UTF-16 limit independently on the server; neither a native attribute nor a soft counter validates a submitted request.
- Ran Rust formatting, `node --check tests/text_area.browser.mjs`, and `git diff --check`. No Rust build, SSR or browser suite, assistive-technology replay, or CSS regeneration was run for this follow-up; those checks remain open.

### Blocked

- **02 (`status_variant: Tooltip`):** The Field-owned `FieldStatusPlacement` enum is public and exhaustive. Adding the upstream variant would break exhaustive matches; substituting a TextArea enum would break the existing prop type. Exact parity requires an approved compatibility decision and an edit to `src/field/component.rs` (or approval for a different additive prop). The shared focusable status affordance would also need a shared owner; the current tooltip adapter in `src/text_input/tooltip.rs` is private to TextInput.
- **10, 13 (soft counter and its named example):** Saved work at `79d8e87` includes the counter and example, but its shared dependency-free grapheme implementation requires `src/utils/mod.rs`, `src/utils/characters.rs`, `src/utils/characters/tables.rs`, and the package export in `src/lib.rs`. Its generated tables also require `docs/unicode-data-license.txt` and `scripts/generate_grapheme_tables.py`. These paths were outside this assignment. Do not substitute scalar counts or use the native limit to stand in for the example.

The checklist is unchanged and remains open.

## TextArea-closure-01 audit

Reviewed the TextArea implementation and tests saved in Git at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, and freshly fetched
`packages/core/src/TextArea/TextArea.tsx` and `TextArea.doc.mjs` at pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The saved behavior is already present;
no production, showcase, or CSS change was needed for the supported cases.

Added `tests/text_area_closure.rs` to cover every severity in attached/detached
placement with absent, empty, and nonempty messages; it checks error semantics,
message linkage, glyph ownership and placement attributes. It also checks boolean
defaults, loading without disabled editing, explicit spellcheck false/autofocus,
and hidden optional labels with required precedence. Existing `text_area` Rust
and browser suites remain declared in
`docs/closure-evidence/TextArea-closure-01.json`. The browser suite already asserts
mounted-ref focus, focus/blur/paste delivery, controlled edits, form submission,
callback ordering and out-of-order optimistic completions. These are executable
assertions, not new claims of successful execution.

Ran standalone rustfmt on the new test file, Node syntax checking of
`tests/text_area.browser.mjs`, JSON parsing of the evidence, and `git diff --check`.
Cargo, Chrome, services, shared suites and device/assistive-technology checks were
not run, per assignment. Coordinator execution is required.

Remaining prerequisites: tooltip placement still requires the public compatibility
approval and shared-owner edits described above (outside the allowed paths).
Pinned visual closure requires reproducible reference captures at the pinned
revision and an executable raster comparison against the port; no such TextArea
fixture was supplied or generated here. DOM/SSR attributes do not prove visual
parity or native autofocus behavior. No manual device or spoken-output claims are
made. Parent closure remains with the coordinator.
