# Applied review history after bounded detail closure

This is the narrowly approved recording policy for an applied read-only review.
It does not authorize queue execution, report rewriting, hold release, a public
API/report-schema change, or full migration acceptance.

The existing executed-closure gate runs first. It verifies exact canonical text,
receipt hash, passing Rust/browser evidence, per-ID assertions and remaining
parent gates. The only canonical-text correction exception remains the audited
Container Reveal template inventory correction.

If a canonical owner still has an applied historical report after some of its
IDs close, `applied_report_assignment` validates that report against its recorded
original assignment, not an invented list of old IDs:

1. Require the preserved applied result and its full 40-hex ancestor commit.
2. Read exactly one original assignment from that commit's owning agent queue.
3. Read the report from the same commit and require byte identity with the
   retained report file, including formatting.
4. Require unchanged identity, owner, phase, checkpoint, instructions, paths and
   dependencies. Require the original requirement order, with only separately
   verified closed IDs removed from current open ownership.
5. Keep an original hold unchanged, or add an explicit parent/dispatch hold when
   the historical assignment had none. Never remove it.
6. Validate the original report schema, status, ordered assignment and findings
   against the original task. Then keep the current task's requirements unchanged.

Missing/nonancestor commits, edited reports, missing/ambiguous queue assignments,
changed scope, unproved IDs, missing results and released holds fail. Sixteen
shared regressions exercise these cases without depending on private coordinator
commits in main's CI. A coordinator-only anchor in its hashed closure receipt
records the expected applied result/report hash, so deleting both live artifacts
cannot skip validation. That private anchor is not copied into main's receipt;
main retains its own four original outcomes.

Canonical coverage compares exact ID sets and rejects reopening historical checked
IDs, not only count changes. Main proves its pre-closure open-ID baseline from the
full ancestor commit that first introduced the plan, including its source checklist,
empty closure registry and exact original summary. This preserves the 28 historical
pre-plan closures without treating them as new claims or permitting count-preserving
checkbox swaps. The coordinator uses its existing assessment archive's exact set.

The coordinator retains all fourteen report/result snapshots. Its newly explicit
closed Group-review hold overlaps that preserved result: 254 held, 14 recorded,
zero eligible. Main retains its own four original results and 263 holds. The
fourteen private outcomes are not copied into main. Existing immutable predecessor
archives/tasks/reports remain under their original stricter byte-exact checks.

Four Group details have separate executed evidence; the full Group parent stays
unchecked. Inventory changes only after exact-head CI/tree/ancestry verification
and a separately verified ledger. Existing report fields and version-2 queue
formats do not change. The installed parser is checked without starting a queue.
