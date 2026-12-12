# ChatDictationButton

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatDictationButton.tsx`, `Chat/ChatDictationButton.doc.mjs`, `Chat/useChatDictation.ts`, `Chat/useSpeechRecognition.ts`, and the Basic and Showcase template sources and docs.

The existing `ChatDictationButton` API is unchanged. It takes a state and toggle separately; `use_metered_chat_dictation` returns both on one object. This metered, callback-driven path leaves the composer-input `use_chat_dictation` API available for input-handle integrations. The hook owns browser feature detection, recognition, and the live microphone meter, not the composer draft. Capture starts only on activation. The meter is best-effort; dictation can work without a separate audio stream for metering. Stop releases the meter and lets the recognizer finish; unmount aborts it and releases audio resources. The browser's speech service may process microphone audio remotely.

Both templates now use `ChatComposer.send_actions` and the metered adapter for upstream `useChatDictation`, and append final transcript segments to an ordinary controlled draft. Basic uses the default medium button. Showcase adds audio cues, speaking and volume feedback, and an unsupported-browser notice. The separate, microphone-free preview demonstrates the small button and the visible-disabled fallback. The textarea port previews interim text below the composer rather than inserting upstream's ghost text through a content-editable input handle. Upstream's additional hook options and full composer-input integration are not part of this button port.

## Assignment coverage

- **01–04:** The existing size mapping, send-action placement, hook-owned activation/meter state, unsupported fallback, and label logic were already implemented. The idle button now uses the shared named `microphone` icon, as upstream does. The small preview shows a custom name that remains stable while its meter is active.
- **05–06:** Both named examples were already wired to the live metered hook. They remain live; the fixed-sample preview remains separate and microphone-free.

## Verification only — open

- `tests/chat_dictation_button.rs` covers SSR defaults, hidden/disabled unsupported output, the small decorative microphone and custom name, and listening output.
- `tests/chat_dictation_button.browser.mjs` exercises both named examples through the browser API boundary, using mocks for speech and audio. It checks both meter sizes and slot placement, keyboard activation and focus, reduced motion, accessible names, typing and sending without browser speech support, listening feedback, interim/final draft behavior, graceful stop with track release, and a simulated permission error. These Rust and browser tests were not run in this worktree.
- Manually compare the render of both sizes and both named examples to the pinned source. In a supporting browser, confirm real permission grant and denial, keyboard and pointer start/stop, audio cues, real speech and meter response, interim/final draft behavior, and capture cleanup on stop and unmount.

## Closure follow-up: ChatDictationButton-closure-01

Reviewed `AGENTS.md`, the recovery notes, and saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue-verifier changes, not a dictation
patch). Re-read the pinned button, component doc, `useChatDictation`, and
`useSpeechRecognition` sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The assigned behavior already exists; production code and examples are unchanged.
The Rust adapter represents listening/volume/bands in `ChatDictation.state` and
exposes `toggle` on the same hook return object, rather than duplicating upstream
booleans on the button props.

- `chat_dictation_button_closure` adds
  `both_sizes_render_as_ghost_icon_buttons_in_composer_send_actions`,
  `label_override_is_stable_while_listening_and_when_unsupported`, and
  `hook_return_starts_unsupported_during_ssr_and_keeps_composer_available`.
- `chat_dictation_button` browser coverage now changes analyser samples from loud
  upper bands to a quiet low band. It asserts the first two bar scales against
  the pinned square-root boost formula, clipping returns to zero, normal-motion
  transitions target transform/background-color for 60ms, and activation starts
  recognition exactly once. Existing assertions cover keyboard toggling, the
  stable custom label, default state labels, both sizes and send-action placement,
  unsupported hiding/disabled fallback, and typing/sending without support.
- Ran `node --check tests/chat_dictation_button.browser.mjs`,
  `rustfmt --edition 2024 --check tests/chat_dictation_button_closure.rs`, and
  `git diff --check`. No Cargo, browser, live microphone, device, or spoken-output
  checks were run. The coordinator must execute the declared Rust/browser suites.

## Integration repair

The coordinator's check at `e1dabbe34b4f89841e1a0cc72f7e65412073530c`
reported E0061 in both closure-test composer fixtures: each omitted the required
`ChatComposer.on_submit` prop. Added explicit no-op submit handlers to those two
SSR fixtures only; production behavior and assertions are unchanged. Rechecked
standalone rustfmt, browser JavaScript syntax, evidence JSON, and diff whitespace.
Cargo and browser execution remain deferred to the coordinator as requested.

### Size assertion repair

The coordinator's check at `45142c60e4d0695a9d57549367f681ef40432773`
passed the four base tests and two closure tests but found three `data-size`
occurrences instead of two in the idle control. The decorative microphone SVG
also carries a size. The closure test now checks the wrapper and delegated
button opening tags independently, including the button's ghost variant and
accessible name, rather than counting size attributes across descendants.
Production code is unchanged. Standalone rustfmt, browser syntax, JSON parsing,
and diff whitespace checks passed; Cargo and browser execution remain deferred
to the coordinator.

## Closure follow-up: ChatDictationButton-closure-05

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (unrelated Stack Toast verifier
changes; no dictation patch to recover). Fetched the Basic and Showcase `.tsx`
and `.doc.mjs` files, button source/doc, and both upstream hooks directly from
`meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Requirements **05–06** already have implementation: `DictationComposer` calls
`use_metered_chat_dictation` under the local name `use_chat_dictation`, passes its
state/toggle to `ChatDictationButton` in `ChatComposer.send_actions`, and applies
final results to its controlled draft. Both named examples share this component;
the Showcase enables sounds and displays speaking/volume feedback. No production
code or example changes were needed. This is the callback/textarea adaptation
described above, not a claim of the upstream input-handle/ghost-text API.

Extended the existing executable `chat_dictation_button` browser suite with a
standard (unprefixed) SpeechRecognition boundary, alongside its existing prefixed
recognition and mocked analyser coverage. New assertions cover no recognizer
construction before activation, send-action containment in both named examples,
continuous/interim configuration and locale, typing before dictation, interim
text preserving the draft, trimmed finals appended exactly once using cumulative
`resultIndex`, a final result after graceful stop, idle restoration, and sending
the combined draft. Showcase speech-start/speech-end events must switch feedback
between `Speaking detected` and `Listening…`. This new scenario deliberately has
no AudioContext, checking that recognition still delivers results without audio
feedback/metering. These are service-boundary mocks, not actual microphone or
spoken-output evidence.

Local checks: `node --check tests/chat_dictation_button.browser.mjs`, evidence JSON
parsing, and `git diff --check`. Cargo and browser execution were not run, per the
assignment; the coordinator must run `chat_dictation_button` and the declared
Rust suites. Real microphone/permission/service verification remains **BLOCKED**
until an authorized supporting browser with microphone access and the speech
service is available. Pinned visual parity remains separately blocked below;
no DOM assertion here is offered as an image comparison or parent closure.

## Blocked items

Pinned visual parity remains **BLOCKED**: reproducible reference captures of the
pinned upstream small/medium controls in idle/listening states, with recorded theme,
viewport and samples, plus an executable pixel comparison against Dioxus captures
are still needed. Current geometry/style/DOM assertions do not prove appearance
parity and are not presented as image comparisons. This follow-up does not close
that verification or the parent checklist. Inline ghost text and the full upstream
dictation hook API are not claimed by this port.
