# ChatMessage checkpoint

ChatMessage owns the named article, logical sender alignment, and optional avatar, name, and metadata slots. System messages suppress those slots. As upstream does, the wrapper leaves child content alone: put the name on the wrapper for a raw first child and on the bubble otherwise; put metadata on the wrapper for a raw last child and on the bubble otherwise. Raw content starts at the message edge. A ghost [ChatMessageBubble](chat-message-bubble-port.md) preserves the bubble's inline padding without painting a background. A wrapper name labels the article; a bubble name is visible text and does not set the article's name.

For the article's fallback, the existing `label` prop takes precedence over the active `InternationalizationProvider` catalog. The upstream key is `@astryx.chatMessage.messageFrom`, with English fallback `Message from {sender}`. The plain-text template substitutes `assistant`, `user`, or `system` for `{sender}`.

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatMessage.tsx` (`27f90727c6b1ab9fe1221c0ac3efeca7ec75ccb6`), its spec (`4b87dad31179f3f94bd211ad434bd8a177435e09`), `ChatMessageBubble.tsx`, `ChatMessageList.tsx`, `locales/en.json`, and all four catalog templates. The showcase uses transcript lists, caller-owned bubble slots and grouping, and fixed semantic `<time>` samples to match the catalog's minute precision. Avatar & Name adds a raw message to demonstrate wrapper slots; Showcase includes the assistant avatar and name requested by its documentation but absent from the pinned template JSX.

## Remaining work

### Verification only

- `ChatMessage:01` and the explicit/default portion of `:02`: the existing layout and sender/density context are unchanged. The focused checks cover RTL user alignment, centered system content, reactive sender changes, and standalone or explicit density.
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

### Blocked

- Pinned appearance: no reproducible upstream reference captures or executable
  output-image comparison are available for this assignment. Supply captures at
  `476a3153417dbf75c565f7df05b0784e94ddd59e` with viewport, theme, fonts,
  deterministic content and capture recipe, plus an approved location for the
  reference assets and raster-comparison test; then run the comparison against
  Rust output. DOM assertions above must not be used to close visual parity.

- `ChatMessage:02`, list inheritance only: `src/chat/chat_message.rs` exposes `ChatMessageProps::density: ChatDensity`, and the generated builder applies `Balanced` before rendering. An omitted density and explicit `Balanced` are indistinguishable. Changing the field to `Option<ChatDensity>` would break callers constructing the public props directly. An API-compatible representation of omission or approval to change the prop is needed. The required precedence is explicit density (including `Balanced`) → nearest list density → `Balanced`, on both the article and the descendant message context.
