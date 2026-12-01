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

### Blocked

- `ChatMessage:02`, list inheritance only: `src/chat/chat_message.rs` exposes `ChatMessageProps::density: ChatDensity`, and the generated builder applies `Balanced` before rendering. An omitted density and explicit `Balanced` are indistinguishable. Changing the field to `Option<ChatDensity>` would break callers constructing the public props directly. An API-compatible representation of omission or approval to change the prop is needed. The required precedence is explicit density (including `Balanced`) → nearest list density → `Balanced`, on both the article and the descendant message context.
