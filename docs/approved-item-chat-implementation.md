# Approved ListItem and Chat density implementation

## Published result

The user approved both contracts after all four readiness reports completed.
The coordinator implemented the two changes concurrently in isolated main-based
worktrees. Independent code reviews ran separately. Historical queues were not
restarted or repurposed as implementation tasks.

- ListItem [#529](https://github.com/yuenshingyan/astryx-dioxus/pull/529) merged as
  `a90837a40b78ce01d3021da134a9019970bc3e33`.
- Chat density [#530](https://github.com/yuenshingyan/astryx-dioxus/pull/530) merged as
  `d6918fb6be9d19f8c8823faeb5ef231da5ea4e79`.

Both passed first-attempt push and pull_request CI at unchanged heads.
Checked, proposed and actual trees match. Confirmed merges, fetched-main ancestry
and each contribution's source fingerprint passed validation.
See the [combined publication record](prerequisite-implementation/Approved-ListItem-Chat-density-publication.json).

The coordinator runtime retains its private ancestry. Implementation and runtime
evidence belong to the main-based worktrees and fetched main, not this private
checkout. Do not push the coordinator branch or infer its code was rebased.

## Implemented contracts

ListItem forwards native actions, links, selected/disabled state and nested-control
references to existing Item. Typed `onclick` now uses the native action control,
not the old bubbling row-listener contract. Explicit raw root attributes remain
forwarded. Static and caller-owned slot coverage remains separate. Named source
recipes now contain their original action/selected/disabled states.

ChatMessage density is `Option<ChatDensity>`. Omission inherits the nearest list,
then defaults to Balanced standalone. Every explicit value overrides the list.
List context remains separate under the original ChatContext owner. Existing
message/Bubble context, history operations and ChatLayout scrolling remain intact.
Direct props construction must use `Some(value)` or `None`.

These two API approvals are resolved for the published scope. The original
parallel proposal remains an immutable historical snapshot, not current evidence
that these approvals are still pending.

## Executed verification

- ListItem: 44 focused Rust tests, 1,907 full Rust/doc tests and six compiled browsers.
- Initial Chat candidate: 29 focused Rust tests and seven compiled browsers.
- After ListItem merged, Chat was rebased and reverified: 1,915 full Rust/doc tests,
  13 compiled browsers covering both implementations, and 44 runner regressions.
- Strict native/WASM Clippy, no-default library, format and bundle checks passed.
- Independent read-only code reviews found no bounded blocker. Those reviews are
  not additional runtime evidence.

Builds used separate target directories. At most two heavy builds ran concurrently.
Trusted browser input and publication remained serialized. Chat's earlier head
was not used to authorize the rebased publication.

The ListItem fixture initially used missing native event builder setters. It now
uses existing typed attributes. A new broad SSR tab assertion incorrectly included
an intentionally focusable caller Avatar. The oracle now checks row roots and
positively preserves the Avatar's focusability. Original failing logs remain in
coordinator evidence. No production workaround, suppression, retry, comparator or
budget relaxation was used.

## Remaining work

**Inventory remains 220/261, with 41 outside and 2,229 open details.**
These changes resolve implementation blockers, not full component acceptance.
No canonical checkbox, inventory ledger or parent hold changed.

ListItem still needs original Swipe, keyed motion/reorder and coarse neighbor
hit-band work. ChatMessageList still needs complete composed appearance and
remaining history-root/lifecycle acceptance. Independent React rendering,
physical devices, speech and hydration remain separate gates.

TopNavMenu's read-only investigation found no new supported cause for its strict
20-pixel Basic failure. The failure and comparator remain unchanged.
ResizeHandle/Resizable runtime prerequisites remain held.

All 18 applied readiness/research outcomes and report bytes remain intact.
The live queue has zero eligible tasks and 250 holds. No further queue run is
implied by these publication records.
