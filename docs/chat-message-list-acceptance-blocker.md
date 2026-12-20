# ChatMessageList acceptance: source/overflow contract conflict

The continuation targeted all eight existing ChatMessageList IDs, not another
inventory entry or duplicate queue. Production stays at main merge
`d6918fb6be9d19f8c8823faeb5ef231da5ea4e79` until acceptance passes.

## Saved work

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
