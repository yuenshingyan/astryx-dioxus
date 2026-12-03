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
