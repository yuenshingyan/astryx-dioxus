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
