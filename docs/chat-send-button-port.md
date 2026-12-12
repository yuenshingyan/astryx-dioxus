# ChatSendButton checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatSendButton.tsx` (`5eb063911b7fb17c654ed3e7f12c2604da2053c8`), its spec (`aeff7e9cd4341b0a78f43686eea8ff04b3be517e`), `ChatContext.tsx`, the composer wiring, `Icon/defaultIcons.tsx`, and the four catalog templates. The checklist remains open.

## Implemented

- **:02 (built-in control), :03:** The built-in composer control inherits readiness and streaming state. In a composer, explicit callbacks win, otherwise send submits the current composer draft and stop calls the composer's stop handler. Standalone explicit state and callbacks still work. Stop stays enabled and the action still runs before the generic click handler.
- **:04 (defaults):** Default artwork uses `Icon` with the shared `arrowUp` and `stop` names. Registry overrides and built-in artwork follow normal `Icon` resolution at the Button's contextual size. Explicit artwork bypasses the lookup.
- **:06, :08:** In Composer now uses `ChatComposer` and shows context-driven readiness and sending/stopping rather than manually calculating readiness from a native input. States shows disabled/ready/streaming at both sizes, following the template metadata (the pinned TSX shows only one size).

## Verification-only

- **:01:** Button already handled small (`sm`) and default medium (`md`).
- **:02 (standalone), :04 (custom artwork), :05, :07:** The existing standalone primary/secondary and disabled/ready behavior, arbitrary send/stop elements, Custom Icon (paper plane/check/sparkles and a custom stop icon), and Showcase (ready/custom/streaming) were retained. The custom example uses local SVGs rather than the upstream Heroicons package.

## Blocked

- **:02 (caller-rendered controls):** The public `ChatSendButtonProps` fields `is_stop_shown` and `is_disabled` are `bool`. The component cannot distinguish omitted state from an explicit value, so custom controls inside the composer still need explicit state to reliably override it. Full prop-over-context parity needs approval for a public API change or an approved compatible alternative. The built-in control inherits context without changing those props.

## Verification pending

Focused SSR coverage checks the medium default, inherited composer states, and named icon registry resolution versus arbitrary explicit artwork. The browser test covers the two-size state matrix, standalone keyboard/click behavior and callback order, and composer draft readiness, blank activation suppression, latest trimmed submission, clearing, focus retention, and stop. These Rust and browser tests have not been run for this change. Published visual comparison (including custom artwork and both sizes across themes) and manual assistive-technology checks remain open.

## Accessible-name follow-up

The default name now resolves through `InternationalizationProvider` using the pinned `@astryx.chatSendButton.send` and `@astryx.chatSendButton.stop` keys (FR1, FR2, AR2). Nonblank `send_label` and `stop_label` values still override their respective translations. Blank overrides defer to the catalog; missing or blank catalog entries fall back to English. Button still owns rendering the native control and its `aria-label`.

Focused SSR coverage checks the state-specific translated names, explicit label precedence, and fallback behavior. The original checkpoint passed all five standard Rust checks, and Chrome verified send/stop transitions, retained focus, action order, disabled activation suppression, and the stop button's accessible name. ChatSystemMessage and showcase navigation regressions also passed at that checkpoint. This follow-up did not rerun browser checks. Published visual parity and manual assistive technology remain unverified.

## State and override closure review

The saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` already contains the built-in composer wiring and registry defaults from `709b7a39`. The SSR and browser suites cover the existing size, state, action and icon contracts. The browser suite now also clicks explicit send and stop controls inside a streaming composer and checks that neither composer fallback runs, the disabled send does not run, and the draft remains untouched. No reusable component code changed; the coordinator will run both suites.

**BLOCKED (:02):** Caller-rendered controls still cannot inherit each omitted state prop. Approve a public `ChatSendButtonProps` change that distinguishes omission from explicit `true`/`false` (for example, optional boolean fields), or approve a compatible API that exposes that distinction. The built-in control and explicit overrides are not blocked.

The declared assertions verify behavior, not appearance. A pinned visual comparison would require reproducible reference captures from a build of `476a3153417dbf75c565f7df05b0784e94ddd59e` and a browser test comparing them against port captures under matching settings.

## Recipe closure review (:05–:08)

Assignment `ChatSendButton-closure-05` reviewed the recovery notes, saved tree
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, current component/showcase/tests,
and the pinned component, context, specification, and all four recipe metadata
and TSX files. The saved implementation already supplies these recipe behaviors;
no reusable component or showcase changes were needed. The subsequent explicit
composer override example belongs to the earlier assignment and is retained.

`chat_send_button_closure` renders the actual showcase module, rather than a
separate recreation. It asserts the Custom Icon plane/check/sparkles/custom-stop
paths, selected names and variants; Showcase's three ready/custom/streaming
actions; and States' disabled/ready/streaming matrix at both sizes. An additional
public-API test supplies arbitrary `strong`/`em` artwork and checks that only the
selected state's content renders. The browser suite `chat_send_button` now checks
the custom recipe artwork and Showcase tuples, alongside its existing two-size
state matrix and context-driven composer typing/submission/stop checks.

Validation here: `node --check tests/chat_send_button.browser.mjs`,
`rustfmt --edition 2024 --check tests/chat_send_button_closure.rs`, and
`git diff --check` passed. Cargo, Chrome, and runtime suites were not run, as
requested; the coordinator must execute `chat_send_button` (Rust and browser)
and `chat_send_button_closure` (Rust). No device or spoken-output claim is made.

**BLOCKED (pinned appearance, :05–:08):** No reproducible captures of these
pinned upstream recipes under matching theme/font/viewport/browser settings are
available in this assignment. Supply those captures (including both sizes),
their reproducible capture procedure, and a runnable reference build/capture
path so an actual port-versus-reference pixel comparison can be added and run.
DOM/path assertions do not establish visual parity. In particular, the existing
locally authored outline glyphs are not the template's solid Heroicons; these
tests preserve existing recipe behavior, not a claim of identical artwork.
Parent closure remains with the coordinator.
