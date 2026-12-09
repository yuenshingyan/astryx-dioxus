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

## ChatLayout-closure-05 follow-up (requirements 05–07)

Reviewed the recovery notes and saved commit `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(which changes Stack Toast queue verification, not ChatLayout). Read the pinned
`ChatLayout.doc.mjs`, `ChatLayout.tsx`, `ChatLayoutPanelChat.tsx` and
`ChatLayoutShowcase.tsx` and both template metadata files at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing host `100dvh`, compact
panel and named showcase content already implement this assignment; production
code was not changed.

Added `tests/chat_layout_closure.rs`, rendering the actual showcase module:
`full_page_showcase_uses_dynamic_viewport_height_on_host`,
`panel_view_preserves_named_compact_review_conversation`, and
`named_chat_layout_showcase_preserves_token_and_ghost_reply`. Extended
`chat_layout.browser` to check shrink/re-expand viewport sizing, composer bounds
inside the viewport, and compact panel containment/content at narrow widths.
These are contract/geometry checks, not rendered appearance comparisons.

Checks run: direct rustfmt for the new Rust test, JavaScript syntax check,
three existing Node controller tests (`chat_layout_closure.browser`), JSON parse,
and `git diff --check`. Cargo and Chrome were not run as instructed; coordinator
must run `chat_layout`, `chat_layout_closure`, and `chat_layout.browser` against
the combined build. No services, manual device tests or spoken-output checks.

BLOCKED for pinned appearance of both named templates: obtain upstream rendered
reference captures with pin provenance, viewport, theme, font and browser/version
metadata, plus an executable image comparison of port output against those
captures. No reference captures or image comparison are available here. Viewport
emulation is not evidence of actual phone-toolbar behavior. Parent closure stays
with the coordinator. Evidence: `docs/closure-evidence/ChatLayout-closure-05.json`.

### Integration assertion repair

The coordinator's `chat_layout.browser` run observed a 602px panel border box:
600px content height plus two 1px borders. Repaired the narrow-panel assertion to
compare `host.clientHeight` to 600, rather than comparing its border-box rectangle
to the content-height declaration. Production code is unchanged. This preserves
the exact height check without a tolerance or a stylesheet change.

Checks run for the repair: `node --check tests/chat_layout.browser.mjs`, all three
Node controller tests in `chat_layout_closure.browser`, JSON parsing, and
`git diff --check` passed. Cargo and Chrome were not run; the repaired real-browser
assertion still requires coordinator execution. The pinned appearance blocker
above remains unchanged.
