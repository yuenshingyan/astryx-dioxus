# ChatLayoutScrollButton checkpoint

Source checked: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Chat/{ChatLayoutScrollButton.tsx,ChatLayoutScrollButton.doc.mjs,ChatLayout.tsx,useChatNewMessages.ts}`, the component specification, and both catalog templates and their metadata.

| Item | Implementation |
| --- | --- |
| ChatLayoutScrollButton:01 | The existing controlled pill fades in as a compact icon and becomes inert immediately when hidden. Any non-blank caller label expands the pill. The default ChatLayout action now displays “New messages” when the last message changes on transcript resize while following is unlocked. Resizing the same message (streaming) does not mark it unread. |
| ChatLayoutScrollButton:02 | The default action dismisses unread before jumping to the end, keeping the existing keyboard focus handoff. The unread pill can appear inside the existing 100 px threshold for the compact icon. `ChatLayoutScrollAction::Custom` still replaces the default; `Hidden` is the Rust equivalent of `null`. There is no size or color enum. The default unread label uses the catalog key `@astryx.chatLayout.newMessages`. |
| ChatLayoutScrollButton:03 | **ChatLayoutScrollButton — Labels** uses the pinned vertical arrangement: the generic icon-only prompt (named “Scroll to bottom”), “New messages”, and “3 unread replies”. |
| ChatLayoutScrollButton:04 | **ChatLayoutScrollButton** uses the pinned hidden, visible-icon, and expanded “New messages” rows with their original captions. The standalone activation probe remains separate from the named examples. |

## Verification only

- Focused `rustfmt`, Node syntax checks for the browser suites, and `git diff --check` passed. A mocked Node run of the controller exercised compact visibility, streaming resize, unread expansion and dismissal, pinned append, and listener cleanup; it did not verify browser behavior.
- Browser tests were prepared, not run. The scroll-button suite covers both named examples, pill geometry, accessible names, Enter activation, inert exit, and reduced motion. The layout suite covers unread labeling after an append while scrolled up (root, ancestor, and document targets), the threshold override, dismissal and focus handoff on activation, and no unread indicator after pinned append or resize of the same message. Existing SSR tests cover default, custom, and omitted slots; Cargo was not run.
- Manual screen-reader verification and a rendered comparison with the upstream examples remain open, including fade/expansion timing and focus-ring appearance.

## Blocked items

No implementation blocker for the four assigned items. The checklist remains open.
