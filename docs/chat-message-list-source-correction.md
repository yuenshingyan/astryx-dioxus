# Audited ChatMessageList:03 source-behavior correction

## Authority and narrow scope

The user asked why the port did not simply follow the original library. The
coordinator proposed matching the pinned implementation, documenting/correcting
the conflicting overflow expectation, preserving exact visual checks, and keeping
#531 unmerged until acceptance passes. The user explicitly authorized that work
with **go**.

This authorization corrects only the unchecked `ChatMessageList:03` text and its
affected saved overflow assertion. It does not authorize arbitrary prose edits,
reference/comparator/capture/budget changes, a weakened validator, or any migration
credit before independent acceptance and publication. Historical assignments,
reports, result bytes, failure traces and immutable archives remain unchanged.

## Exact source

- Pin: `476a3153417dbf75c565f7df05b0784e94ddd59e`.
- Path: `packages/core/src/Chat/ChatMessageList.tsx`.
- Git blob: `bdfb265682e7d7b5b33aa820b3c29aa5dcc93324`.
- SHA256: `dd3c9effc5b496aef8efccb6446dedf76b57d291a0cac9b45ed9347e1cead072`.
- Byte-identical fixture: `tests/fixtures/chat-message-list-acceptance/ChatMessageList.source.tsx`.

The original prose claims overflow equivalence, but its executable CSS gives the
spacer only `flex:1;min-height:0`, keeps the adjacent flex gap, and renders the
history sentinel as an ordinary zero-height child. There is no negative spacer
margin or absolutely positioned 1px sentinel. The original list does not own
scrolling/auto-scroll; ChatLayout does.

The strict source replay established the discrepancy before correction. Balanced
Basic auto-height was source334px versus port318px; article starts differed by16px.
Short fixed-height row geometry matched because free spacer space compensated.
The original failing records are retained. Actual implementation, not the
contradictory comment, is authoritative for this faithful port.

## Canonical correction

Original, still preserved in historical assignments:

> `align`: `top`, `bottom` (default); spacer bottom-aligns short conversations only, overflow/auto-scroll remains same.

Corrected while still unchecked:

> `align`: `top`, `bottom` (default); bottom adds a flex spacer and retains its adjacent row gap even in auto-height/overflow; top omits the spacer. Scrolling and auto-scroll remain owned by ChatLayout, not the list.

The existing overflow browser assertion is replaced by an exact source-derived
16px difference in both scroll extent and first-row offset for the fixed16px-rem,
Balanced fixture. No tolerance is introduced. Existing rest-position, appending,
auto-scroll, pending spinner and history assertions remain.

A dedicated behavior-correction allowlist authenticates this exact requirement,
old/new text and source hashes, plus an ancestor commit showing the corrected
requirement still unchecked before any later closure. The prior ContainerReveal
template-inventory allowlist and all historical assignment gates remain strict.
