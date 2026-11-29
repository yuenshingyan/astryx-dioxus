# ChatMessageBubble checkpoint

ChatMessageBubble inherits sender and density from ChatMessage, with assistant and balanced defaults when standalone. It renders a single painting surface plus optional sibling name and metadata slots. Filled and ghost variants share inline padding, and grouped corners follow the sender's logical side. An explicit validated width replaces the default cap.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Chat/ChatMessageBubble.tsx` (`b240230fdbfe24fdcb943e6c8753f4954bea27ef`), its spec (`3cf27ef1059e92e770638f1f7bc63f8ba20207a2`), and the six catalog template docs and implementations. The existing Rust/CSS already matched the assigned runtime behavior by source comparison: both sender paint paths use the neutral token by default, ghost removes block padding, grouping uses logical corners, and compact and balanced share insets but not radius. Dioxus callers represent nullish/boolean-empty content with omitted or empty slots; the shared predicate also omits empty text and keeps rendered `0`. Name and metadata placement is caller-controlled, as upstream. No runtime or CSS changes were needed.

At the initial checkpoint, all five standard Rust checks and four Chrome suites passed. Focused checks covered sibling markup, standalone defaults, RTL grouped corners, name-row avatar offset, inherited densities, and full-width ghost geometry.

Reflow follow-up (pinned spec AR3): the bubble-owned name and metadata wrappers now wrap unbroken text in a narrow transcript. The name row uses the upstream spacing token as a minimum rather than a fixed height, so wrapped text can grow without changing the usual short row. This is a port-side reflow adaptation; padding, slot gaps, bubble width, and ChatMessage avatar placement rules are unchanged. The showcase and browser regression cover both slots at 320 CSS px. The new browser assertions were not run in this follow-up.

## Showcase follow-up

The six patterns now use `ChatMessageList` and the existing Chat components. Showcase and Grouping include timestamps and delivery status; Variants shows both treatments for both senders, as the template doc describes (the pinned TSX only shows two of the four combinations). Density sets density on both the list and each message and uses a grouped assistant reply to expose the inter-bubble spacing. This does not implement list-to-message density inheritance. Metadata demonstrates an aligned sender name, timestamp, model footer, and read status; the upstream footer's clipboard shortcut is outside the assigned slot pattern. Custom Content includes the preceding filled reply, a full-width ghost bubble with a clickable report card (local demo toast, no report backend), and timestamp and model metadata below the card.

## Agent-01 checklist review

Compared the existing Rust, CSS, and saved showcase work (`031684c`) with the pinned implementation, API doc, spec, and all six template docs and TSX files.

- **Verification-only, ChatMessageBubble:01–06:** the implementation already covers filled/ghost, logical grouping, sender and density from `ChatMessage`, caller-supplied content and aligned slots, empty slot omission with zero retained, and the default/explicit width paths. Dioxus does not accept a boolean as a slot `Element`; a non-rendering conditional is the equivalent. The SSR tests now also cover standalone defaults, system/compact context, numeric width, custom child markup, and the parent slot for a raw last child.
- **Verification-only, ChatMessageBubble:07–12:** all six examples already existed. Added fixture selectors and browser assertions to check full-width artifact alignment and timestamp, density geometry and default width cap, sender-side corners, name/timestamp insets, the showcase sequence, and all four sender/variant combinations.

## Remaining verification

Agent-01 ran targeted `rustfmt --check`, `node --check` on the browser script, `git diff --check`, and the read-only stylesheet bundle check. No Rust build or browser was started.

- Coordinator Rust and WASM checks and execution of the focused browser suite, including the existing 320 CSS px slot reflow case. Historical results above do not cover the new assertions.
- Rendered comparison with the pinned templates, demo toast interaction, and manual assistive-technology and light/dark contrast verification.

## Blocked items

No implementation blockers for ChatMessageBubble:01–12. The density example passes density explicitly to each message because implicit list-to-message inheritance belongs to `src/chat/chat_message_list.rs` and `src/chat/chat_message.rs`, outside this component's assignment. The upstream Metadata example's clipboard action is outside the assigned slot pattern.
