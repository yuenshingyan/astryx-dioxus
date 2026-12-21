# ChatMessageList bounded acceptance candidate

All eight assigned detail contracts are locally verified by 1,927 Rust/doc tests,
20 compiled-browser suites and 16 exact light/dark source-replay captures.
See [current evidence and retained failures](chat-message-list-paint-evidence.md).
Implementation was independently verified merged in #531 at
`3700071fdc0aceb1712d65c394de24cd38f663bc`; this separate ledger records its eight
bounded detail IDs and 220→221 inventory advance. No full parent, actual
React/device/speech/hydration completion is claimed.
The user authorized the [audited overflow correction](chat-message-list-source-correction.md)
to follow the pinned executable source rather than its contradictory prose.

Compared the existing port with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Chat/ChatMessageList.tsx`, its English docs and component spec, `ChatContext.tsx`, `ChatMessage.tsx`, `ChatLayout.tsx`, and all three named catalog templates. The eight bounded details are checked; the full parent remains open.

## Implemented

- **03 — Alignment:** use the pinned bottom spacer without negative-margin compensation; retain its adjacent gap even in auto-height/overflow and keep the history sentinel in normal flow. Top omits the spacer. ChatLayout still owns scrolling/auto-scroll; the list does not register a second resize observer. The prior overflow-equivalence claim and saved assertion are corrected through the narrowly authenticated source audit.
- **04 — Empty state and history:** omitted children, top-level placeholders, and empty loops can show the empty state. `scroll_to_top_action` observes a sentinel only when supplied. The first visible intersection can request history, including on mount when the top is already visible. The sentinel uses ChatLayout's scroll target or the viewport when standalone. The decorative top spinner remains visible while a request is pending; a separate polite channel announces loading without changing the log's streaming `aria-busy`. Removing the action or list disconnects the observer. The list does not specify overlap or exhaustion policy, or own data fetching or scroll position.
- **06–08 — Named examples:** Density compares all three densities and shows a compact list with a larger independent row gap; Full Featured uses date/system rows, grouped and ghost bubbles, rendered Markdown/code, tokens and timestamp/status metadata; the basic example renders alternating messages with a date divider. The Density example now omits child density so messages derive it from the list. Separate diagnostics retain explicit Balanced (and Compact/Spacious) overrides without changing the named example's source data.

## Verification-only

- **02:** the existing `ChatDensity` and `SpacingStep` cover the requested list variants and gap values. Gap still changes row spacing without changing density insets.
- **05:** the existing focusable `role="log"`/polite semantics and streaming-only `aria-busy` were retained.
- `tests/chat_message_list.rs` covers the log attributes/defaults, every gap token, empty-state substitution and content precedence, and sentinel markup without a pending spinner on SSR. `tests/chat_message_list.browser.mjs` covers computed gaps and alignment, overflow and auto-follow, loading history on scroll, spinner placement and settlement, the loading live-region text, streaming markup/accessibility-tree semantics, and named example content, including the exact timestamp instants in the basic and Full Featured conversations. Rust and browser suites were not run by the agent; the coordinator runs them and regenerates `assets/astryx.css`.
- Open manual checks: compare the rendered examples and spinner against the published templates; confirm spoken streaming completion and history-loading announcements with a screen reader. DOM/AX checks do not prove spoken output. The browser fixture exercises ChatLayout's own scroll root; standalone and external scroll targets still need interactive checks.

## Approved density implementation and additive assertion recovery

The applied prerequisite report at checkpoint
`9daed2ab4b2db6ee773d0df3f5337195bed38f81` was read as source evidence, not as a
queue assignment or runtime receipt. Its density API blocker is addressed by the
explicit approval for `ChatMessageProps::density: Option<ChatDensity>`.
Direct props construction now requires `Some(value)` for an explicit override or
`None` for inheritance; ordinary typed RSX remains convenient. See
[ChatMessage API notes](chat-message-port.md#approved-omission-aware-density-implementation).

The list provides a reactive, separate `ChatListContext` from its original owner,
`chat_context.rs`. Each list defaults independently to Balanced. Messages that
omit density read the nearest provider; explicit values, including Balanced,
override it. Article and existing message context receive the same resolved
value, so Bubble and its name/metadata siblings continue inheriting through the
existing message-context path. ChatLayout scroll ownership, history operations,
streaming/announcement policy, child emptiness and sender semantics are unchanged.

Executed source inspection: supplied Git-blob-verified pinned originals under
`.git/astryx-evidence/parallel-implementation-07d71242/upstream/packages/` in the
coordinator checkout, at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `core/src/Chat/{ChatContext,ChatMessage,ChatMessageList}.tsx`: separate context
  ownership, nearest-list precedence and list-owned density provider.
- `cli/assets/templates/blocks/components/ChatMessageList/ChatMessageList{Density,FullFeatured,Showcase}.{tsx,doc.mjs}`:
  Density omits child overrides; the other examples retain code/Markdown, group
  ordering, files, date/system rows and timestamp/status source data. Existing
  Unix-second Rust timestamp inputs and exact UTC assertions are unchanged.

Recovered the saved SSR assertions at
`34e6d9e41680f18dcfa55a0bd85af8e112c69b19` additively: all 33 density/gap
combinations, omitted-gap/default density, default versus explicit Bottom and
decorative spacer, and ordered system/message content over empty state. Recovered
`67e35cf8bd053e7160b9b27e96facae435c42ef2`'s owned streaming-attribute assertion
and complete `tests/chat_message_list_closure.browser.mjs` (same-node polite/busy,
exact default/streaming/completion tuples, sender/variant/file/emphasis/code/status
and bubble counts). Existing `tests/chat_message_list.browser.mjs` is unchanged:
its exact gap/inset/alignment, overflow, auto-follow, history, group and timestamp
assertions remain in addition to the recovered suite, not replaced by it.

Worker-phase additions, before coordinator execution:

- SSR: `tests/chat_message.rs` standalone Option/typed-RSX tests;
  `tests/chat_message_list.rs` 36 parent/override/sender combinations and 12 nested
  nearest-list/default cases, asserting both articles and bubbles.
- Compiled showcase: `tests/chat_message_list_density.browser.mjs` uses stable
  `chat-density-*` IDs and controls from the separate `DensityDiagnostics` fixture.
  It checks all explicit variants under each parent, restoration of omission,
  standalone/default nested Balanced, independent nearest-provider live updates,
  stable DOM identity, article/body gaps and bubble/slot propagation. The named
  Density example is also checked without explicit child-density props.

The worker ran no builds, SSR tests, browser suites or servers. Later coordinator
execution passed 29 focused Rust tests, all 1,904 Rust/doc tests, strict native/WASM
Clippy and seven compiled browser suites on the initial main-based candidate. Coordinator
must run the existing `chat_message`, `chat_message_closure`, `chat_message_bubble`,
`chat_message_list`, `chat_layout` and `chat_system_message` suites, plus the
existing browser consumers and additive `chat_message_list_closure` and
`chat_message_list_density` browser suites against compiled showcase output.
The worker did not change runner wiring. The coordinator added narrow density/
context selectors covering the closure, inheritance and enclosing consumer suites. Ran `cargo fmt`, `cargo fmt --check` and `git diff --check`
successfully. A worker-phase comparison confirmed the recovered closure browser matched its
saved Git version. The coordinator subsequently retained those assertions and
added scoped backend-ID AX assertions for the exact streaming log.
These formatting/source checks are not runtime verification.

## Remaining verification boundaries

Pinned source inspection does not establish composed paint parity or independent
React rendering. Reproducible original-output comparison, actual screen-reader
speech, physical-device/cross-engine checks and hydration remain unverified.
Standalone/external history targets and lifecycle cases retain the prior
verification needs; no async policy or scroll-controller changes were made.
The coordinator updated the README's inherited-density status after verification.
After ListItem #529 merged, the coordinator rebased this candidate onto that
fetched-main merge and reran the complete 1,915 Rust/doc tests, strict native/WASM
Clippy and 13 compiled browser suites spanning both independent implementations.
The runner has 44 passing regressions. Final source hashes/check commands are in
`docs/prerequisite-implementation/ChatMessageList-density-verification.json`.
No canonical inventory/checklist/closure receipt or parent closure is claimed.
