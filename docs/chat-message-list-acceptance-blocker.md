# Historical ChatMessageList acceptance conflict

**Resolved and published:** the user explicitly directed pinned executable source
behavior and authorized the audited correction. #531 and independent ledger #532
merged after exact source acceptance and fresh exact-head CI. Main is now221/261,
with2221 open IDs. See [verified publication](chat-message-list-published.md).
The investigation and failed-head records below are historical, not current blockers.

The continuation targeted all eight existing ChatMessageList IDs, not another
inventory entry or duplicate queue. Production stays at main merge
`d6918fb6be9d19f8c8823faeb5ef231da5ea4e79` until acceptance passes.

## Current draft follow-up

Draft #531 now points to `b0d4b8fe11fc2cd7e85e59c767ac9873ec947e2f`.
Two owner-local source defects were corrected without touching the list spacer:
metadata now uses original semantic Icon names and honors nearest/empty theme
artwork; CodeBlock now compacts code only below an unnumbered header.
Public props, canonical text, reference/comparator, saved assertions and budgets
remain unchanged. Original cascade order is preserved.

Current evidence: 1,921 Rust/doc tests, three focused Rust suites, six compiled
browsers, 44 runner regressions, no-default/bundles/format and strict WASM Clippy
passed. Independent static review found no bounded blocker. Local native Clippy
was interrupted by the 600-second multi-command tool deadline after full tests
finished. Its log is retained; it was not retried or claimed passed. New-head
push/PR CI was in progress when recorded; older green CI does not cover this head.

A fresh strict paint run still fails all 16 comparisons. Full Featured assistant
height now matches 340px, but total height still differs by the 16px spacer gap.
Density height differences are now exactly the 8/16/24px density gaps, or 20px for
the separate gap-5 probe. Basic fixed-height's first light difference is now
(478,266), red expected 209 / actual 255. Original Neutral installs Lucide icons;
the port's builtin Neutral is palette-only and uses the default catalog instead.
That missing original theme integration is distinct from metadata's corrected
catalog lookup. No fake per-message glyph or reference adjustment was added.

Original Neutral icon/theme sources were fetched into
`.git/astryx-evidence/chat-list-primitives-260b9063/upstream/` and verified against
pinned Git blobs `0a1fd9830d30f6ae6e8f3241e3bc84995fdc0b86` and
`69b053e64622468f34212b9b3b7dc274c8f38947`. No dependency was installed.

All acceptance holds below remain. The draft has not been merged.

## Initial saved work

[Draft #531](https://github.com/yuenshingyan/astryx-dioxus/pull/531) contains the
main-based test/example work at `58b3f408cb10ae5fa175cc4d9c0fb7056f60b40a`, on
`test/chat-message-list-acceptance`. It is pushed, **not accepted or merged**.
No private coordinator ancestry was pushed.

Added paths include `examples/chat_message_list_acceptance.rs`,
`tests/chat_message_list_acceptance{.rs,.browser.mjs}` and
`tests/chat_message_list_acceptance_paint.browser.mjs`, with an independent
source-derived HTML fixture. The actual named Density and Basic examples now
restore the pinned text, supporting labels, keyed Fragment/VStacks and source
percentage-height wrapper. The fourth gap transcript is explicitly a separate
local diagnostic. No production Rust/CSS, old test assertion, canonical text,
inventory ledger, queue, historical report/result or hold changed.

## Executed evidence

- 1,918 full Rust/doc tests, including three new SSR cases.
- Eight compiled functional browsers: seven existing Chat suites plus the new
  history/streaming example. Native viewport/layout/ancestor/document observer
  roots, same-node retargeting, pending removal/unmount/disconnect and parent-owned
  completion were executed. Multi-token same-log DOM/AX busy and focus passed;
  this is not actual speech.
- 44 runner regressions; strict native/WASM Clippy for showcase and the dedicated
  example; no-default library, format, style/runtime bundles and JS syntax passed.
- The initial exact paint matrix executed all 16 light/dark comparisons and all
  failed. The reference, comparator, captures, 75-second budget and old assertions
  remain unchanged. After restoring source text/wrappers, current paint has not
  been rerun. No appearance success is claimed.

The replay is independent manual HTML/CSS derived from pin
`476a3153417dbf75c565f7df05b0784e94ddd59e`, not executed React.
Metadata/Full Featured mismatches need further oracle/primitive diagnosis; they
are not automatically assumed to be library defects.

## Decision needed

Pinned `ChatMessageList.tsx` gives the spacer only `flex:1;min-height:0`.
Port `assets/styles/components/item-list-toolbar-chat.css` also uses a negative
end margin to cancel the adjacent row gap. That cancellation preserves the
unchanged canonical `ChatMessageList:03` and saved assertions requiring Top/Bottom
overflow equivalence.

The initial balanced Basic auto-height replay measured:

| | Pinned-source replay | Port |
| --- | --- | --- |
| List height | 334px | 318px |
| Article starts | 68 / 150 / 252px | 52 / 134 / 236px |

Overflow has the same 16px discrepancy. Short fixed-height row geometry matches.
Removing the compensation to match pinned source would break the existing
overflow contract/assertions. Keeping it preserves that contract but does not
pass literal source appearance. No reference, requirement wording, assertion or
production style has been revised to conceal the conflict.

The source-versus-contract priority requires explicit user approval. In
particular, following literal source would need an audited correction of
`ChatMessageList:03` and its saved assertions, not an unannounced test relaxation.
No other correction or acceptance waiver follows automatically from that choice.

Draft CI, even if green, cannot authorize merging known failed local acceptance.
No merge verifier was invoked for #531. CI status is not claimed here.

**Inventory remains 220/261, 41 outside, 2,229 open details.**
All 18 private research outcomes, archived report bytes and 250 live holds remain
historical evidence. This continuation did not run or release historical queues.
The coordinator runtime is still private and has not been rebased to the main code.
