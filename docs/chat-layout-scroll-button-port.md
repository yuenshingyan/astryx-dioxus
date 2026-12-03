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
- The coordinator’s first run passed both focused SSR suites and the ChatLayout browser suite. Those check the layout slots and unread behavior across root, ancestor, and document scroll targets, including the threshold override, dismissal and focus handoff, and no unread indicator after a pinned append or a resize of the same message.
- The first scroll-button browser run read the hidden example’s computed visibility before it settled. The repaired test waits for the hidden style before asserting both named examples. After Enter activation it checks inertness and lost focus, then waits for the visual exit to settle. It still checks pill geometry, accessible names, and reduced motion. The repaired suite awaits the coordinator’s rerun.
- Manual screen-reader verification and a rendered comparison with the upstream examples remain open, including fade/expansion timing and focus-ring appearance.

## Closure review: ChatLayoutScrollButton-closure-01

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a Stack Toast verifier repair, not a scroll-button implementation) and `docs/queue-recovery.md`. Re-read the pinned component, specification, ChatLayout default action, and Labels/States template sources and metadata at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production behavior and named examples already cover the assigned states; no production changes were needed.

Prepared focused assertions:

- `chat_layout_scroll_button`: `visible_icon_only_action_uses_the_application_accessible_prompt`, `application_labels_are_open_ended_content_not_variants`, and `empty_application_labels_remain_named_icon_only_actions` cover icon naming, arbitrary/localized application labels, expansion, and blank-label fallback. The existing labelled test now also asserts visible state.
- `chat_layout_scroll_button.browser`: existing state/inertness, accessible-name, pill geometry, Enter activation, and reduced-motion assertions now also check all three original captions, the Labels explanatory text, and opacity/max-width transition properties. These are behavior assertions, **not** a visual parity comparison.
- Existing `chat_layout` Rust and browser suites assert default/custom/hidden slot rendering and scroll-to-end plus unread dismissal, including the 100 px threshold override and pinned/streaming cases.

This worker ran direct rustfmt, Node syntax, and whitespace checks only. Cargo, Chrome, manual device checks, and spoken output were not run or claimed. The coordinator must execute the declared Rust/browser suites.

## Blocked items

Pinned appearance closure is BLOCKED: no reproducible upstream rendered reference captures and output-comparison fixture for the Labels and States templates are available in this assignment. A prerequisite is capture of both actual templates at the pinned revision with recorded theme, viewport, font assets, browser version, and settled animation state, plus an allowed location for reference assets and a raster comparison against the Rust output (including fade/expansion timing if claimed). This worker is prohibited from starting Chrome; DOM/style assertions cannot substitute for that comparison. No visual parity or parent closure is claimed. The checklist remains open.
