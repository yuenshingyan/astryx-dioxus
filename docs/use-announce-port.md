# useAnnounce port notes

## Implemented behavior (01–05)

The existing `use_announce(anchor_id)` remains a polite joining callback. Use
`use_announce_with_options(anchor_id, UseAnnounceOptions { has_replace: true })`
for a changing result count, and keep a separate instance for independent
status such as selection. `announce` defaults to polite;
`announce_with_politeness` also accepts `AnnouncePoliteness::Assertive` for
urgent errors. An empty message clears the requested channel, including its
joined pending batch. Replacement takes back only the previous pending share
of the replacing instance, even when urgency or destination changes.

The native-dialog bridge uses the caller's anchor to choose the body or an
internal region. It rechecks exposure before a write and before settling it.
If a dialog is leaving the accessibility tree, pending text can move to the
revealed dialog or wait until native isolation ends. This does not migrate
React's `ModalAnnounceProvider`: where several native modals are open, the
bridge uses native focus to identify the exposed dialog and avoids guessing
from DOM order. It does not track the intent of a modal before native opening.
Internal rendered-text, busy, and other writers retain their existing
routing and lifecycle rules.

Announce visual-only outcomes rather than actions: result counts, loading or
saved confirmations, and validation summaries. Do not duplicate an already
accessible description or another live region. Both urgency channels mount
empty on first use; delivered text clears after two seconds without removing
the region. Settling a DOM write is not the same as observing actual speech.

## Verification-only (06)

The pinned [English HookDoc](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useAnnounce.doc.mjs)
has no inline named example. Contrary to the checklist's metadata wording,
the same commit has a separate CLI block,
[useAnnounce — Filter Result Count](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useAnnounceHookUsage.doc.mjs),
whose `exampleFor` is `useAnnounce`. No named inline example was added under
this assignment. The separate CLI block is not an inline HookDoc example;
requirement 06 must not be interpreted as asserting that no CLI template
metadata exists anywhere upstream. No showcase registration is needed to
verify the absence of named inline examples.

## Pending verification

`node tests/use_announce.browser.mjs` exercises the production eval scripts in
Chrome with real native dialogs and deterministic frame and timer scheduling.
It covers channel attributes, replace/join/clear, region persistence, and
handoff before and after a modal DOM write (including caller removal and a
still-isolating closing modal). Run the existing `tests/announcement.browser.mjs`
as a regression check for the shared writer's unchanged rendered-text routes.
The extended `use_announce` suite also checks each of `12 results`, `No results`,
`Loading results`, `Changes saved`, and assertive `Email address is required`:
frame-delayed delivery, exactly one 2000 ms cleanup, empty text after cleanup,
and identity of both persistent region nodes. It checks that changing a focused
button's accessible name without calling announce does not duplicate that label
in either region, and that both regions survive disposal of every caller.
This verifies caller opt-out, not automatic detection or suppression of labeled
strings passed explicitly to announce.

`node tests/use_announce_closure.browser.mjs` is an offline executable metadata
contract using unmodified pinned fixtures under
`tests/fixtures/use-announce-closure/`. It asserts absent HookDoc/usage inline
examples and absent HookDoc `exampleFor`, while explicitly asserting that the
separate ready CLI block has `exampleFor: useAnnounce` and its original name.
This offline suite passed in this worktree. Browser runtime and Cargo checks
were deliberately not run; the coordinator owns those checks.

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before changes. That saved result changes only
Stack Toast suite routing and its verifier test; it has no useAnnounce patch
to recover. Existing production behavior was retained unchanged.

Manual checks remain open: actual polite and assertive speech, de-duplication
against focused or already-labeled content, and routing on real Astryx Dialog
and BottomSheet transitions with assistive technology (e.g. VoiceOver/Safari
and NVDA/Chrome). The regions are visually clipped; there is no named inline
example with visual parity to compare.
