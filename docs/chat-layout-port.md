# ChatLayout checkpoint

Source comparison: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Chat/ChatLayout.tsx`, `ChatLayout.doc.mjs`, `useChatStreamScroll.ts`, `ChatLayoutScrollButton.tsx`, the shared spacing tokens, and both catalog templates and their metadata.

| Item | Implementation |
| --- | --- |
| ChatLayout:01 | Existing compact, default balanced, and spacious geometry matches the source values: dock inline/end spacing steps 2/2, 3/3, 4/3; spacious message width capped at 800 px with a step-4 inset; blur heights 80/100/120 px. |
| ChatLayout:02 | The existing message area stays in flow and centers the empty slot when children are absent. The sticky dock stays in flow; the fixed external dock reserves its measured height. Both show the frosted blur. |
| ChatLayout:03 | The integrated button remains the default; `Hidden` omits it and `Custom` replaces it. The custom slot now accepts pointer input without making the whole dock intercept clicks. The default pill appears more than 100 px from the end, independently of whether the user has unlocked following. |
| ChatLayout:04 | Existing `ChatLayoutScrollRef::ElementId` (scrolling ancestor) and `ChatLayoutScrollRef::Document` delegate both following and the integrated button to one target. Without a ref, both use the root. The controller restores the target's original anchoring when unlocked or disconnected. The external root no longer establishes size containment that could trap its fixed dock. Mount only one layout per scroll target; an unresolved or already-owned target does not fall back to the root. |
| ChatLayout:05 | The existing full-height showcase uses a flex host with `height: 100dvh`. Set this on the host in a full-page app, not on the reusable layout, so panels can retain their own height. |
| ChatLayout:06 | The existing **ChatLayout — Panel View** has the upstream review conversation and composer in a 450 × 600 px panel (width capped at 100%). The port sets compact density explicitly as required by the template metadata. |
| ChatLayout:07 | The existing **ChatLayout** showcase has the `/review` badge token, ghost assistant reply and composer. Its host demonstrates `100dvh`; the pinned template itself does not set a height. |

The growing-transcript example can now switch between the root, a parent panel and the document. A separate empty-chat example demonstrates a clickable custom action and then hides it when a message appears. Software keyboard handling, transcript ref registration, unread labeling and spring motion are outside this assignment.

## Verification only

- Focused `rustfmt`, JavaScript syntax and `git diff --check` passed. A mocked Node run of the controller passed for pinned growth, the button threshold, external ownership, target switching and cleanup. It does not verify DOM layout or actual scroll events.
- The expanded SSR and browser tests were not run. Browser coverage is prepared for density, the centered empty state, a real click on the custom action, internal/external scrolling and target cleanup, and the full-height host on viewport resize. Actual mobile toolbar behavior and rendered comparison of both named templates still need verification.

## Blocked items and handoff

No known implementation blocker. The coordinator runs Cargo and browser checks and regenerates `assets/astryx.css`, which is outside the assigned paths. The checklist remains open.

## ChatLayout-closure-01 follow-up

Reviewed `AGENTS.md`, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (the saved commit changes the Stack
Toast verification target, not ChatLayout). Re-read the pinned `ChatLayout.tsx`,
`ChatLayout.doc.mjs`, component specification, and scroll hook. Requirements
01–04 already have production implementations; no production changes made.

Extended `chat_layout.browser` density comparisons to include the composer-inner
width cap and blur mask, and require normal-flow, growing/non-shrinking message
areas. Existing assertions cover centered empty content, custom/default/hidden
actions, sticky/fixed dock placement, and real internal/parent/document scrolling.
These are behavioral/style assertions, **not a visual parity comparison**.

Added `chat_layout_closure.browser`, executable without Chrome via
`node --test tests/chat_layout_closure.browser.mjs`. Its three passing tests run
the actual scroll controller against mocked browser and bridge boundaries. They
assert exclusive target ownership/reacquisition, no invalid-target root fallback,
same-target following/action, anchor priority restoration, and listener/observer
cleanup. They do not replace the existing real-browser suite.

Checks run: all three Node controller tests passed; both browser scripts passed
`node --check`; `git diff --check` passed. No Cargo or Chrome execution, services,
manual device tests, or spoken-output verification were performed. Coordinator
must execute declared Rust and real-browser suites.

BLOCKED for pinned appearance: obtain reproducible upstream rendered captures for
compact, balanced and spacious layouts (with pin provenance, viewport, theme,
fonts and browser/version metadata), an approved reference asset location, and
an executable image comparison against port captures. No captures/comparison are
present here, so density/frosted-dock visual parity and parent closure remain open.
See `docs/closure-evidence/ChatLayout-closure-01.json`.
