# Component preparation queues

This workflow uses the existing user-wide Pi Agent Queues extension. It does
not change the extension or add a GitHub merge service.

## Separation

- The recovery branch and immutable source `ec5ee244` remain intact.
- The preparation task branch contains queue plans, validation tooling, and
  `docs/integration-preparation/<Component>.json` reports only.
- Each worker records its queue starting tip, switches its assigned worktree to
  `prep/component-<Component>` at the immutable fetched-main base in
  `.pi/agent-queues.json` under `componentPreparation`, extracts and commits the
  code, and returns to its detached queue starting tip before writing its report.
  The code remains reachable on the separate local branch. No extra worker
  worktree is needed; the coordinator materializes one for publication.
- The queue integrates reports, not component code. A queue `applied` result
  means the report passed structural checks. It does not mean component tests
  passed, a PR merged, or a migration requirement is complete.

## Coverage and ordering

The plan assigns all 254 unmerged ledger entries to their original ten owners.
The 18 entries without saved applied work are held: their failed/manual/API
work is not implementation work for this extraction pass. The other 236 entries
are eligible for independent extraction/dependency review. A separate tooling
review task owns the saved `scripts/` paths in the ledger's unassigned list.
Thus the initial plan has 255 assignments: 237 eligible and 18 held.

All eligible tasks can review independently. They must return `blocked`, not
import a prerequisite or repair missing behavior, when dependency review finds
a prerequisite missing from the pinned main base. The coordinator integrates
prerequisites first and explicitly releases/rebases consumers later. Queue
order and report path reservations do not implement dependency ordering.

Each task reserves its report and declared code candidates. Branch names and
assigned worktrees are unique. Shared source-scope candidates intentionally
serialize related families; independent components can prepare in parallel.
Workers must explain shared-file hunks and must not restore an entire unrelated
shared file. The gate rejects any component code in the queue contribution,
even though code paths are allowed while preparing the separate local branch.

Generated CSS, aggregate README changes, obsolete queue JSON removal, and the
published integration ledger remain coordinator-owned. The Toolbar shared
component file in the unassigned inventory is already published in #250.
The 947 historical requirement assignments and results remain accessible at
the immutable recovery tip; this preparation plan does not reset them.

## Run and stop

Commit the plan on a clean task branch, then use `/queue-run`. `/queue-status`
and `/queue-stop` refer to that same Pi session. The stop command prevents new
assignments and lets current work drain. Shutdown interrupts active work and
preserves unsubmitted changes under the existing extension's rules.

A coordinator can also invoke those same extension commands in a finite
Pi-Bolt RPC subprocess. Such a run is a different Pi session; the interactive
session's `/queue-status` cannot inspect it. Keep its process ID, private logs,
and status output visible. Send `/queue-stop` over RPC for graceful stop, or
close its stdin for shutdown. Do not install a service or add an unattended
remote publisher.

## Validation and publication

```
python3 -B scripts/build_component_preparation_queues.py --check
python3 -B -m unittest discover -s scripts -p test_component_preparation.py
python3 -B scripts/verify_component_preparation.py --report docs/integration-preparation/<Component>.json
```

Regeneration preserves preparation results and recovery metadata. Do not
regenerate or edit plans during a run.

Workers may run bounded non-building checks. They must not run Cargo, dx, or
Chrome: available disk is limited, and ten concurrent builds are unsafe. They
must declare the focused Rust/browser suites and mark unrun runtime checks
explicitly. The coordinator runs focused runtime checks with bounded resources
in each component worktree, reviews shared hunks and dependency claims, and
regenerates CSS when needed.

For each prepared component, the coordinator reviews/rebases the branch onto
current main without importing queue metadata, runs focused checks, opens a
component-only PR, waits for full CI on its exact head, and merges serially.
Verify GitHub `MERGED` and fetched-main ancestry before updating the integration
ledger. Preserve failed contributions and blockers; do not weaken assertions or
claim manual evidence. Branch refs in reports are preparation checkpoints; if a
coordinator later rebases one, retain the original commit and record the new PR
head in the published ledger rather than pretending the old report is current.
