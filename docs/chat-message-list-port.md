# ChatMessageList checkpoint (agent-07)

Compared the existing port with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Chat/ChatMessageList.tsx`, its English docs and component spec, `ChatContext.tsx`, `ChatMessage.tsx`, `ChatLayout.tsx`, and all three named catalog templates. The checklist remains open.

## Implemented

- **03 — Alignment:** kept the existing bottom spacer, but canceled its adjacent row gap so a collapsed spacer no longer changes overflow geometry. ChatLayout still owns auto-scroll and already observes its message area; the list does not register a second resize observer.
- **04 — Empty state and history:** omitted children, top-level placeholders, and empty loops can show the empty state. `scroll_to_top_action` observes a sentinel only when supplied. The first visible intersection can request history, including on mount when the top is already visible. The sentinel uses ChatLayout's scroll target or the viewport when standalone. The decorative top spinner remains visible while a request is pending; a separate polite channel announces loading without changing the log's streaming `aria-busy`. Removing the action or list disconnects the observer. The list does not specify overlap or exhaustion policy, or own data fetching or scroll position.
- **06–08 — Named examples:** Density compares all three densities and shows a compact list with a larger independent row gap; Full Featured uses date/system rows, grouped and ghost bubbles, rendered Markdown/code, tokens and timestamp/status metadata; the basic example renders alternating messages with a date divider. The Density example explicitly sets child density until inheritance is available.

## Verification-only

- **01 (partial) and 02:** the existing `ChatDensity` and `SpacingStep` cover the requested list variants and gap values. Gap still changes row spacing without changing density insets.
- **05:** the existing focusable `role="log"`/polite semantics and streaming-only `aria-busy` were retained.
- `tests/chat_message_list.rs` covers the log attributes/defaults, every gap token, empty-state substitution and content precedence, and sentinel markup without a pending spinner on SSR. `tests/chat_message_list.browser.mjs` covers computed gaps and alignment, overflow and auto-follow, loading history on scroll, spinner placement and settlement, the loading live-region text, streaming markup/accessibility-tree semantics, and named example content, including the exact timestamp instants in the basic and Full Featured conversations. Rust and browser suites were not run by the agent; the coordinator runs them and regenerates `assets/astryx.css`.
- Open manual checks: compare the rendered examples and spinner against the published templates; confirm spoken streaming completion and history-loading announcements with a screen reader. DOM/AX checks do not prove spoken output. The browser fixture exercises ChatLayout's own scroll root; standalone and external scroll targets still need interactive checks.

## Closure-01 follow-up (agent-07)

Re-read the saved checkpoint at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before reviewing the current code. Re-fetched the
pinned `ChatMessageList.tsx`, `ChatMessageList.doc.mjs`, `ChatContext.tsx`, and
`ChatMessage.tsx` from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`.
No production changes were needed for requirements 02–04.

Extended `tests/chat_message_list.rs` to assert all eleven gap overrides across
all three list densities; omitted-gap markup for every density and the balanced
default; default/explicit bottom equivalence and top-only spacer omission; and
ordered system/user/assistant children taking precedence over the empty state.
These are contract/markup assertions, not visual-parity evidence. Existing
`tests/chat_message_list.browser.mjs` remains the executable geometry and async
history suite: it compares short-list positions, density insets/gaps, unchanged
overflow geometry after toggling alignment, appended-message auto-follow, and the
top spinner before and after history settlement.

Ran direct `rustfmt --edition 2024 tests/chat_message_list.rs`,
`node --check tests/chat_message_list.browser.mjs`, and `git diff --check`.
Cargo and Chrome were not run, per assignment; all Rust and browser runtime
assertions await the coordinator. No device or spoken-output checks were made.
No pinned raster reference/capture comparison is available here, so these tests
do not establish pinned appearance parity. That gate needs reproducible upstream
captures plus an executable output comparison before it can be claimed.

## Closure-05 follow-up (agent-07)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and recovery notes before repeating work. Re-fetched and read the pinned
`ChatMessageList.tsx`, consumer doc, component spec, and all three named template
sources and `.doc.mjs` descriptions at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing behavior and examples
already cover the assigned semantics/content; no production changes were made.

Added `streaming_defaults_to_false_and_owned_live_attributes_cannot_be_overridden`
to `tests/chat_message_list.rs`: omitted streaming equals explicit false;
forwarded role/live/busy/tabindex cannot override the component contract in either
streaming state. Added `tests/chat_message_list_closure.browser.mjs` to compare
initial/streaming/completed log tuples, inspect polite+busy on one AX node, and
assert rich/basic example sender order, divider variants, Markdown emphasis,
exact code text, file names, bubble count and delivery status labels. The existing
`chat_message_list.browser` suite still asserts density geometry and independent
gap, date dividers, groups and timestamp instants.

Ran direct `rustfmt --edition 2024 tests/chat_message_list.rs`, syntax checks for
both browser suites with `node --check`, and `git diff --check`. Cargo and Chrome
were not run, as required; runtime assertions await the coordinator. Declared
suites and requirement-specific evidence are in
`docs/closure-evidence/ChatMessageList-closure-05.json`.

**BLOCKED — pinned appearance for 06–08:** no reproducible pinned upstream
Density/Full Featured/Showcase raster captures with recorded viewport, theme,
font and timezone settings, and no executable actual-output comparison are
available. The DOM/geometry tests do not establish visual parity. Capture
execution also requires coordinator authorization/execution because this
assignment prohibits Chrome. No spoken-output or manual device checks were made;
ARIA busy transitions alone do not establish a once-only spoken announcement.
Parent closure is left to the coordinator.

## Blocked

- **01 — Inherited child density:** `ChatMessageProps::density` in `src/chat/chat_message.rs` is a public `ChatDensity` field defaulting to `Balanced`. It does not distinguish omission from an explicit `Balanced` override. A faithful implementation needs approval to change that field (for example to `Option<ChatDensity>`, which can preserve ordinary RSX `density: ChatDensity::…` syntax but changes direct struct construction). No child API was changed.
