# ChatMessageList coordinator checkpoint

## Verified public density inheritance

The user approved omission-aware ChatMessage density. Public main
[#530](https://github.com/yuenshingyan/astryx-dioxus/pull/530) now inherits omitted
density from the nearest list and preserves every explicit override, including Balanced.
[Publication evidence](prerequisite-implementation/Approved-ListItem-Chat-density-publication.json)
records the final 1,915 Rust/doc tests, 13 compiled browsers and exact-head CI/tree/source gates.
Full component appearance/history/parent/device/speech/hydration gates remain open.
No inventory credit is claimed. This private runtime was not rebased; the historical
checkpoint below does not describe the current public API.

## Historical checkpoint (agent-07)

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

## Blocked

- **01 — Inherited child density:** `ChatMessageProps::density` in `src/chat/chat_message.rs` is a public `ChatDensity` field defaulting to `Balanced`. It does not distinguish omission from an explicit `Balanced` override. A faithful implementation needs approval to change that field (for example to `Option<ChatDensity>`, which can preserve ordinary RSX `density: ChatDensity::…` syntax but changes direct struct construction). No child API was changed.
