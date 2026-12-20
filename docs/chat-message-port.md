# ChatMessage checkpoint

ChatMessage owns the named article, logical sender alignment, and optional avatar, name, and metadata slots. System messages suppress those slots. As upstream does, the wrapper leaves child content alone: put the name on the wrapper for a raw first child and on the bubble otherwise; put metadata on the wrapper for a raw last child and on the bubble otherwise. Raw content starts at the message edge. A ghost [ChatMessageBubble](chat-message-bubble-port.md) preserves the bubble's inline padding without painting a background. A wrapper name labels the article; a bubble name is visible text and does not set the article's name.

For the article's fallback, the existing `label` prop takes precedence over the active `InternationalizationProvider` catalog. The upstream key is `@astryx.chatMessage.messageFrom`, with English fallback `Message from {sender}`. The plain-text template substitutes `assistant`, `user`, or `system` for `{sender}`.

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatMessage.tsx` (`27f90727c6b1ab9fe1221c0ac3efeca7ec75ccb6`), its spec (`4b87dad31179f3f94bd211ad434bd8a177435e09`), `ChatMessageBubble.tsx`, `ChatMessageList.tsx`, `locales/en.json`, and all four catalog templates. The showcase uses transcript lists, caller-owned bubble slots and grouping, and fixed semantic `<time>` samples to match the catalog's minute precision. Avatar & Name adds a raw message to demonstrate wrapper slots; Showcase includes the assistant avatar and name requested by its documentation but absent from the pinned template JSX.

## Remaining work

### Verification only

- `ChatMessage:01` and the explicit/default portion of `:02`: the existing layout and sender semantics are unchanged; the approved density-resolution extension is described below. The focused checks cover RTL user alignment, centered system content, reactive sender changes, and standalone or explicit density.
- `ChatMessage:03–05`: the existing wrapper and bubble slots are unchanged. The added checks cover mixed raw/image and bubble slots, omitted and empty values (a false RSX branch renders no node), and the localized fallback. The browser fixture checks computed collapse and accessible naming when caller components return no content.
- `ChatMessage:06–09`: all four examples were present in the saved work. The Ghost example now demonstrates an explicit custom child, and browser assertions check raw versus padded alignment, slot ownership, first/middle/last grouping, and the showcase's delivery and assistant details.
- Formatting, JavaScript syntax, and diff whitespace checks ran locally. Rust builds, SSR tests, browser checks, generated CSS, manual assistive technology, and rendered comparison with the published examples were not run for this update.

### ChatMessage-closure-01 follow-up

Reviewed the applied saved result `9d49326a53c2f8886abbecc939d30e0ef3dc496f`
from the queue at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md`; the existing source and tests retain that work. Re-read
pinned `ChatMessage.tsx`, its consumer documentation and authoritative spec; the
source/spec Git blob hashes match those recorded above. No production code changed.

Added `tests/chat_message_closure.rs`:

- `explicit_density_and_sender_reach_article_and_bubble` asserts all nine
  sender/density combinations on both article and descendant bubble.
- `standalone_density_defaults_to_balanced_for_article_and_descendant` asserts
  balanced reflection at both levels when density is omitted outside a list.
- `first_and_last_child_independently_determine_caller_slot_ownership` asserts all
  four raw/bubble endpoint combinations: avatar/name/body/metadata order,
  wrapper-versus-bubble slot classes, wrapper-only article naming reference, and
  preservation of caller image, asset list and interactive tool-output content.
  Placement remains caller-owned, not automatic child inspection or relocation.

Extended `tests/chat_message.browser.mjs` to assert assistant logical-start
alignment in LTR and RTL, explicit spacious propagation to its bubble, and a 6px
body gap. Existing assertions cover user logical-end alignment in both directions,
centered system content, raw 0px versus ghost 16px content inset, and raw/bubble
slot ownership. These are DOM/layout checks, **not visual parity evidence**.

Local checks: direct `rustfmt --edition 2024` on the new Rust suite,
`node --check tests/chat_message.browser.mjs`, and `git diff --check`. Cargo,
SSR execution, browser execution, manual device checks and spoken output were not
run; the coordinator must run the declared `chat_message`,
`chat_message_closure` Rust suites and `chat_message` browser suite. Parent closure
remains with the coordinator.

### ChatMessage-closure-05 follow-up

Reviewed the saved ChatMessage contribution `9d49326a53c2f8886abbecc939d30e0ef3dc496f`
as preserved at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, the recovery notes,
and the current implementation. Re-read `ChatMessage.tsx`, its authoritative
spec, and `ChatMessage{AvatarName,Ghost,MultiBubble}.{doc.mjs,tsx}` directly
from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production code and showcase already implement the assigned behavior;
neither was changed.

Extended the `chat_message_closure` Rust suite with:

- `skipped_auxiliary_values_omit_wrappers_and_keep_sender_fallback`: absent,
  empty text and empty conditional branches omit avatar/name/metadata wrappers
  and `aria-labelledby`, while retaining body and sender fallback. Rust's
  `Option<Element>`/empty RSX branches represent the null/boolean-node cases;
  rendering the strings `"true"`/`"false"` would not test those cases.
- `non_rendering_components_keep_slots_for_dom_collapse_and_fallback`: caller
  components returning no nodes retain the three wrappers and the name reference,
  alongside the fallback label. CSS/accessible-name behavior requires the browser.
- `numeric_zero_is_visible_in_all_auxiliary_slots`: zero remains visible in all
  three wrappers and retains the name reference, guarding against truthiness skips.

Extended the existing executable `chat_message` browser suite: the partial AX
query targets the empty-name article itself and asserts `Message de : assistant`;
removing its collapsed wrappers must not change article or body bounds. Existing
`bubbleOwner`/`rawOwner` assertions cover Avatar & Name ownership. New composition
assertions check ghost only on bubble children, preservation of the custom div,
logical connecting-corner reduction for first/middle/last in LTR and RTL, and
one metadata slot owned by each final bubble. These complement the existing
group-order, transparent-background and 16px inline-inset assertions. **None of
these DOM/layout assertions establishes pinned visual parity.**

Local checks passed: direct `rustfmt --edition 2024 tests/chat_message_closure.rs`,
`node --check tests/chat_message.browser.mjs`, and `git diff --check`.
Cargo and Chrome were not run, per assignment. The coordinator must execute
Rust suites `chat_message` and `chat_message_closure` and browser suite
`chat_message`. No manual device checks or spoken output are claimed. Parent
closure remains with the coordinator; appearance for `:06–08` remains blocked by
the reproducible reference/capture-comparison prerequisite below.

### ChatMessage-closure-09 follow-up

Reviewed the saved contribution `9d49326a53c2f8886abbecc939d30e0ef3dc496f`
as preserved at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes,
current wrapper/bubble/metadata implementations and showcase. Re-read pinned
`Chat/ChatMessage.tsx` and `ChatMessageShowcase.{doc.mjs,tsx}` directly from
`meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The doc explicitly requests avatar and name although its TSX omits them; the
existing Rust showcase includes both. No production or showcase code changed.

Extended executable browser suite `chat_message` with the named assertion
`ChatMessageShowcase grouped user/read receipt and named ghost assistant details`.
It compares the exact two-article transcript: user first/last filled bubbles and
copy; exactly one final-bubble-owned metadata row; semantic timestamp value and
caption; read status value, caption, title and decorative icon; assistant single
ghost bubble/copy, transparent paint, one avatar, bubble-owned Agent name,
semantic timestamp and model footer; no wrapper name/metadata or assistant
receipt; and the 600px list cap. Existing group-corner and alignment assertions
remain. These are composition/layout checks, **not pinned visual comparisons**.

Local checks: `node --check tests/chat_message.browser.mjs` and `git diff --check`.
Cargo and Chrome were deliberately not run; the coordinator must execute existing
Rust suites `chat_message` and `chat_message_closure` and browser suite
`chat_message`. No manual device checks or spoken output are claimed. Pinned
appearance for `:09` remains BLOCKED by the reference/comparison prerequisite
below; parent closure stays with the coordinator.

### Blocked

- Pinned appearance: no reproducible upstream reference captures or executable
  output-image comparison are available for this assignment. Supply captures at
  `476a3153417dbf75c565f7df05b0784e94ddd59e` with viewport, theme, fonts,
  deterministic content and capture recipe, plus an approved location for the
  reference assets and raster-comparison test; then run the comparison against
  Rust output. DOM assertions above must not be used to close visual parity.

### Approved omission-aware density implementation

The separately approved API change makes `ChatMessageProps::density` an
`Option<ChatDensity>`. `None` resolves to the nearest `ChatListContext`, then
`Balanced` outside a list. Every `Some` value, including `Some(Balanced)`, wins
independently of the parent. The resolved value supplies both the article and
existing `ChatMessageContext`; Bubble continues consuming that context, including
its name/metadata siblings. No separate bubble density engine was added.

Ordinary RSX keeps `density: ChatDensity::Compact` (and the other typed variants)
through the Option adapter; omission and `density: None` inherit. **Direct public
props construction is changed:** replace `density: ChatDensity::Balanced` with
`density: Some(ChatDensity::Balanced)` to retain an explicit override, or use
`density: None` to inherit. The props field no longer accepts a bare enum.

Source inspection executed for this task: the supplied pinned copies of
`ChatContext.tsx`, `ChatMessage.tsx` and `ChatMessageList.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, plus all three list template/doc
pairs. The original context owner defines list and message contexts separately;
the list context was added to the already registered `chat_context.rs`, without
moving the existing message context. The original resolution is explicit prop →
nearest list → balanced. This is source inspection, not independent React
rendering or an appearance comparison.

Worker-phase additions, before coordinator execution: `tests/chat_message.rs` covers standalone omission/all explicit
values, article/bubble/name/metadata agreement, public Option-field assignment and
typed RSX convenience. `tests/chat_message_list.rs` adds the parent/override/sender
matrix and nested nearest/default list cases. The compiled-showcase probe suite
`tests/chat_message_list_density.browser.mjs` checks retained-node live list and
override updates, resuming inheritance after clearing an override, nested
precedence, and downstream bubble/slot density and computed spacing. See the
[list notes](chat-message-list-port.md) for recovered assertions and verification
limits. The worker ran no Cargo build/test or browser suite. Coordinator verification
below now covers compiled runtime; speech, physical devices, hydration and full
parent acceptance remain unclaimed.
For this implementation, `cargo fmt`, `cargo fmt --check` and `git diff --check`
ran successfully. The recovered closure browser file was also compared byte-for-byte
with its saved Git version before coordinator additions. The coordinator retained
those assertions and added an exact backend-ID AX check for the streaming log.

### Coordinator execution

The approved implementation passed 29 focused Rust tests, the complete 1,904
Rust/doc-test suite, strict native/WASM Clippy, no-default-feature library checking
and WASM showcase checking on its initial main-based candidate. Seven compiled
browser suites passed, including retained-node inherited/explicit/nested updates
and all existing Chat message, bubble, list, layout and notice consumers.
An independent read-only review found no bounded blocker. Source hashes and
final candidate verification are recorded in the contribution receipt. These
checks do not close canonical details, inventory or the full parent.
