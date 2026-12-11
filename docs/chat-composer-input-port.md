# Chat Composer Input: native editing checkpoint

`src/chat/chat_composer_input.rs` retains the native textarea and supports a local draft or caller-controlled `value`/`on_change`. `ChatComposer` uses the latter with its shared draft. The defaults are `Message input`, `Type a message...`, eight rows, enabled history, and the `send` keyboard hint. All seven keyboard hints use the shared `EnterKeyHint` type.

The browser bridge sends trimmed, nonblank text on unshifted Enter when a submit handler exists. The caller's `on_key_down` sees the key before built-in submit/recall; `prevent_default` claims the key. Shift+Enter retains the native newline path. Native composition state, including the legacy IME key code, blocks built-in submit. ArrowUp recalls at the start and ArrowDown advances at the end, selecting recalled entries for repeated traversal and restoring the draft when history ends. `on_paste` can claim plain text; otherwise it inserts at the selection. Pasted/dropped files use the renderer's `FileData` without passing file contents through the JS message bridge. `ChatComposerInputHandle` provides `insert_text`, `focus`, and `get_value`.

`use_speech_recognition` reports support, listening, and partial transcripts and delivers finalized phrases only once per result slot. `use_chat_dictation` uses the internationalization provider's locale, keeps interim text out of the draft, and inserts final phrases through the input handle. The showcase has controlled, disabled, voice input and transcript patterns alongside the existing standalone example. The voice example previews interim text below the field; it does not display it at the caret.

## Source comparison and remaining work

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Chat/ChatComposerInput.tsx`, `ChatComposerInput.doc.mjs`, `useTriggerMenu.tsx`, `useChatPasteAsToken.ts`, `useChatDictation.ts`, `useSpeechRecognition.ts`, and the ChatComposerInput CLI templates. Upstream uses a contenteditable editor with portaled token children. The current textarea cannot host noneditable token children or position ghost content in its text flow. Remaining requirements:

- Serialized token placeholders, token insertion/expansion and rich editor behavior (01, 07).
- `@`/`/` trigger search and token selection (single-word and bounded multi-word queries, rich per-trigger empty states, debounce and async results, menu before caller key handling), plus Mentions, Multiple Triggers and Slash Commands patterns (02–04, 10, 11, 13).
- Expandable long paste over 200 characters, the explicit inline opt-out, customizable threshold/label and the threshold-40/Pasted note pattern (06, 15).
- Inline-at-caret partial dictation ghost (14). Adjacent preview, provider locale and one-shot final insertion are present.
- The named showcase (12) now includes the composer shell and original placeholder/width constraint. The underlying input remains a textarea adapter; pinned visual comparison is still unrun.

The previous plain-text checkpoint was checked in Chrome for textbox name, blank submission, Shift+Enter, synthetic composing Enter, trimming, clearing and focus retention. The new bridge and examples have not been run in a browser or built; native IME/device checks and visual parity remain open.

## Closure-06 audit (requirements 06 and 07)

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That result changes only the Stack Toast
verification runner and its test; it contains no ChatComposerInput implementation
to recover. Retrieved the pinned `ChatComposerInput.tsx` and
`useChatPasteAsToken.ts` directly from upstream commit
`476a3153417dbf75c565f7df05b0784e94ddd59e` for this audit.

Production code was left unchanged. The existing paste callback's true result
already suppresses insertion, file paste/drop already uses renderer `FileData`,
and the handle already implements `insert_text`, `focus`, and `get_value`.
`chat_composer_input_closure.browser` adds executable assertions against the
showcase fixture: selection replacement and caret position, handle readback and
focus, false-return inline paste, true-return long-paste takeover, multiple pasted
files, dropped files, and attachment text/hook bypass. These assertions have not
been executed here; the coordinator must run the browser suite and shared builds.
Only Node syntax, direct rustfmt checking of the changed example, and
`git diff --check` were run locally. No Cargo, Chrome, manual device or spoken
output checks were performed.

**BLOCKED (partial requirements 06/07):** the textarea still has no token-capable
editor, token serialization/insertion/expansion, `paste_as_token` prop, or
`use_chat_paste_as_token` hook. The exact prerequisite is the rich-editor/token
foundation tracked in ChatComposerInput:01, preserving upstream ownership of
`useChatComposerTokens`, selection helpers, and `ChatPastedTextToken`, followed by
the paste policy/hook port. This assignment does not replace those missing APIs
with inert stubs or label inline long text as an opt-out implementation. Default
201-character conversion, 200-character boundary, expansion, explicit inline
opt-out, and custom threshold/label remain unverified and unimplemented.
No pinned appearance claim is made: reproducible upstream reference captures and
an actual output-comparison test are still required before visual closure.

### Integration repair

The coordinator reported E0282 in the closure fixture's `on_files` callback.
Imported `dioxus::html::FileData` and annotated its argument as `Vec<FileData>`,
matching the existing `ChatComposerInput` prop. No production behavior changed.
Direct `rustfmt --edition 2024 --check`, Node syntax checking of
`tests/chat_composer_input_closure.browser.mjs`, and `git diff --check` passed.
Cargo and Chrome remain unrun by instruction; the coordinator must rerun the
shared build and executable browser suites. The partial-requirement blockers
above are unchanged.

### Browser startup repair

The coordinator's next run failed before any behavioral assertions: the first
`waitFor(field)` dereferenced a null fixture root while the showcase was mounting.
The closure suite now polls the root first, then the textarea. This preserves
all existing assertions and timeout behavior without changing production code.
Node syntax checking, a Node-only startup simulation (initially null root,
followed by mount, with descendant lookup asserted to occur only after mount),
and `git diff --check` passed. The simulation is not a browser behavior check.
Cargo and Chrome remain unrun by instruction; executable suite verification is
still delegated to the coordinator. The token foundation blockers are unchanged.

## Closure-13 audit (requirements 13, 14 and 15)

Reviewed `AGENTS.md`, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast runner changes only).
Retrieved the three assigned `.doc.mjs` / `.tsx` template pairs and core
`ChatComposerInput.tsx`, `useChatDictation.ts`, `useSpeechRecognition.ts`, and
`useChatPasteAsToken.ts` from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected the current Rust input,
its JS bridge, dictation and speech hooks, showcase and focused suites.
Production code is unchanged.

- **13 — BLOCKED:** the pinned Slash Commands example searches summarize,
  translate, search, code and help, includes descriptions, and selects yellow
  tokens with matching `/command` labels and serialized values. The textarea
  has no trigger/search/token API. Prerequisite: requirement-01 rich editor and
  upstream-owned `useTriggerMenu`, token insertion and serialization integration,
  then the named slash-command example and executable selection assertions.
- **14 — partial / BLOCKED:** existing hooks forward provider locale, separate
  interim text from committed text, deduplicate final result slots, and stay
  unsupported until the browser reports support. The dictation showcase now
  explicitly uses a `fr-FR` provider. `chat_composer_input_closure.browser` mocks
  only recognition before mount and asserts the constructed session's `lang`,
  interim preview without draft mutation, one-shot final insertion after a
  replayed slot, stop preserving the draft, and disabled/off unsupported state
  after reload. It runs through the real Rust hook and input bridge when the
  coordinator executes it. It deliberately does not claim the adjacent preview
  is an inline ghost. Prerequisite for that missing behavior: rich editable
  selection/ghost integration under the original dictation owner.
  `dictation_showcase_starts_unsupported_with_disabled_start_control` in
  `chat_composer_input` asserts SSR status, Message/Start names, disabled Start
  and one field/control. Neither suite was executed here.
- **15 — BLOCKED:** upstream uses configurable threshold 40 and a neutral
  `Pasted note` factory, leaving text of length <=40 inline and converting
  41–200-character pastes too. This is example policy, not fixed styling. The
  current input lacks `paste_as_token`, `insert_token`, and
  `use_chat_paste_as_token`. Prerequisite: requirement-01 token foundation and
  the upstream-owned paste hook, followed by 40/41/200-character boundary,
  token label/value, short-inline and expansion assertions. Existing generic
  paste takeover tests do not prove this policy. No inert substitute was added.

Pinned appearance for these examples is **BLOCKED** pending reproducible
upstream rendered captures (pin, theme, fonts, viewport and states recorded)
plus an executable comparison against actual Rust renders. No reference captures
were supplied; no DOM assertion is presented as a visual comparison. Parent
closure remains with the coordinator. No manual device or spoken-output checks
are claimed.

Locally passed: Node syntax check of `chat_composer_input_closure.browser`,
direct rustfmt on the two changed Rust files, and `git diff --check`. A Node-only
mock harness executed the actual speech JS and asserted language forwarding,
interim emission, one final per replayed slot, unsupported no-op and abort/handler
cleanup on disposal. This is not browser/provider integration verification.
Cargo, Chrome, browser execution and the shared suites were not run, as instructed.
Coordinator suites: `chat_composer_input` (Rust) and
`chat_composer_input_closure` (browser).

### Closure-13 integration repair

The coordinator reported that the SSR test incorrectly required `aria-label="Start"`.
Inspection of the shared Button confirms ordinary labels derive their accessible
name from visible text, and unavailable controls remain focusable with
`aria-disabled="true"` rather than native `disabled`. The SSR assertion now
checks the Start label inside the actual button and scopes the unavailable-state
assertion to that button. The closure browser suite now waits for supported state
and checks unsupported state using `aria-disabled`, while retaining its attempted
unsupported activation and unchanged status/draft assertions. Production code is
unchanged; no integration checkpoint was merged.

Re-read the recovery notes and saved result, and retrieved the three assigned
upstream docs at the pinned revision. Direct rustfmt checking of the Rust test,
Node syntax checking of the closure browser suite, evidence JSON parsing and
`git diff --check` passed. Cargo and Chrome were not run by instruction;
`chat_composer_input` and `chat_composer_input_closure` remain executable suites
for coordinator verification. The missing rich editor, slash/paste hooks, inline
ghost and reproducible reference/output image comparisons remain blockers.

## Closure-10 audit (requirements 10, 11 and 12)

Reviewed the project instructions, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast runner changes;
no ChatComposerInput work to recover). Retrieved and read the three CLI template
pairs `ChatComposerInputMentionTrigger`, `ChatComposerInputMultipleTriggers`, and
`ChatComposerInputShowcase` under
`packages/cli/assets/templates/blocks/components/ChatComposerInput/` at upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Also retrieved the pinned core
`packages/core/src/Chat/ChatComposerInput.tsx` and confirmed it matches the source
used in the previous audit.

- **10 — BLOCKED:** upstream selects Cindy/Alex/Sam/Jordan via a static `@`
  search source, renders roles in the menu, and inserts blue tokens with display
  labels distinct from serialized values (for example, `Cindy Zhang` / `@cindy`).
  The current Rust input and JS bridge have neither triggers nor inline tokens.
  Prerequisite: the requirement-01 rich-editor/token foundation and upstream-owned
  `useTriggerMenu` integration, including search-source selection, token insertion
  and serialization. A fake mention menu around a textarea would not close this.
- **11 — BLOCKED:** upstream combines that user source with
  summarize/translate/search/code commands, using blue mention tokens and yellow
  command tokens. The same editor/trigger foundation is required before testing
  both selections in one draft, independent token colors and serialized output.
  No DOM or screenshot comparison is claimed for missing examples.
- **12 — partial:** replaced the standalone showcase input with the existing
  `ChatComposer` adapter, retaining the original `Ask me anything about Astryx...`
  placeholder and 450px/max-100% wrapper. No reusable production code changed.
  `named_showcase_renders_composer_shell_placeholder_and_disabled_empty_send`
  in `chat_composer_input` renders the actual showcase and asserts its name,
  wrapper constraints, single input, composer body, placeholder, accessible names,
  and disabled empty send action. `chat_composer_input.browser` now asserts the
  shell and placeholder, and verifies that typing enables Send, clicking it
  submits trimmed text, clears the input, and disables Send again, alongside the
  existing keyboard/composition assertions. These are behavior/structure checks,
  not visual evidence.

**Pinned appearance BLOCKED:** reproducible rendered reference captures for these
three upstream templates at the pinned revision (with theme, font, viewport and
state recorded), followed by an executable Rust-output image comparison, are
still required. No reference capture was supplied and Chrome was prohibited here;
no reference was fabricated from the port. Parent closure stays with the
coordinator. No manual device or spoken-output checks are claimed.

Locally passed: `node --check tests/chat_composer_input.browser.mjs`, direct
`rustfmt --edition 2024 --check` for the example and new Rust suite, and
`git diff --check`. Cargo, browser execution, and the full shared suite were not
run, per assignment; the coordinator must execute the declared suites.
