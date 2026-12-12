# Component verification queues

This is a report-only **review and focused-runtime** pass, not another extraction
or implementation pass. It uses the existing ten owner lanes. No queue is
started by the generator.

## Immutable source and coverage

Preparation plans, their results/recovery records, the ledger and all 237
preparation reports remain in Git at
`36f71ad42bf0454541eb674dd02bf6c0f2f51b98`. The generator reads that checkpoint,
not the active plans it replaces. The earlier saved-wave source and failed work
remain intact as well.

All 255 integration tasks retain exactly one original owner:

- 181 prepared reports become independent eligible `verify-<Component>` reviews.
- 56 prep-blocked reports stay held with their exact dependencies and blockers.
- 18 additional no-saved-work source-plan entries stay held with their original
  hold text and ledger assignment holds/recovery failure reasons.

`IntegrationTooling` is already one of the 237 reports, not an extra task.
AvatarStatusDot, Center and TabMenu go first in their respective lanes; all
remaining preparation ordering is stable. This is not dependency ordering.
Every task reserves **only** `docs/integration-verification/<Component>.json`.

Verification IDs never reuse preparation results. Regeneration preserves the
verification task's own `result` and `recovery` fields, including failed results;
it does not retry or reset them. Do not regenerate during a run.

## Coordinator setup and visible execution

Before the initial generation, the coordinator fetches `origin/main` and checks
that the root checkout's `target` directory is the intended cache seed. Initial
settings pin that fetched ref to a full immutable SHA, the absolute root
`target` path, and a 360-second deadline:

```json
"componentVerification": {
  "mainBase": "<full fetched origin/main SHA>",
  "targetSeed": "<absolute root checkout>/target",
  "timeoutSeconds": 360
}
```

The generator does not fetch or move component branches. Existing verification
settings remain pinned on regeneration; it does not silently advance the base.
It also preserves `componentPreparation` unchanged because the preparation
validator still consumes those settings.

After reviewing the generator and runtime gate, the coordinator generates and
checks the plans from the project root:

```sh
python3 -B scripts/build_component_verification_queues.py
python3 -B scripts/build_component_verification_queues.py --check
```

The generated version-2 main plan has `checkConcurrency: 2`,
`integrationBatchSize: 1`, and these commands:

```json
"checks": [["python3", "-B", "scripts/verify_component_runtime.py"]],
"cleanup": [["python3", "-B", "scripts/verify_component_runtime.py", "--cleanup"]]
```

**Only after the main agent confirms the reviewed plan is committed**, use the
visible `/queue-run` command in the intended Pi session. Inspect `/queue-status`
and use `/queue-stop` there to stop new assignments and drain current work.
Do not use RPC, a background launcher, an unattended service or another session
to start this pass. Generation and `--check` do not execute queues or runtime
checks. Held entries must not be released merely to consume the queue.

## Worker review contract

Read the preparation report and exact prepared commit, original source
assignments and ledger. Inspect the reported branch/tip and exact diff against
its preparation base, then prerequisites and compatibility on the pinned
verification main base. Review imports, exports, shared-file ownership, CSS,
fixtures, showcase mounts and declared suites. Candidate scopes overlap; they
are not permission to import another component. Preserve source failures and
all manual, visual/raster, accessibility, API-approval and parent-review gates.
A useful scope review states actual findings rather than simply saying
“reviewed.” Missing prerequisites produce blockers, not implementation work.

Workers stay in their assigned queue checkout. They must not edit component
branches or code, rebase, create worktrees, run Cargo/dx/Chrome, start services,
run the runtime gate manually, push, open PRs or merge. They commit only their
JSON review request. The configured queue check, not the worker, owns runtime.

The report has **exactly** these fields:

| Field | Contract |
| --- | --- |
| `component` | Assigned component name. |
| `status` | `request` or `blocked`. |
| `prepared_commit` | Exact immutable preparation report commit; null for a source hold without a prepared commit. |
| `main_base` | Exact `componentVerification.mainBase` SHA. |
| `rust` | Array exactly matching the preparation report, including order. |
| `browser` | Array exactly matching the preparation report, including order. |
| `scope_review` | Nonempty string array with substantive scope/dependency review and retained manual/visual gates. |
| `blockers` | Empty for `request`; nonempty string array for `blocked`. |
| `receipt` | Null initially and for review-time blockers; the gate's printed runtime receipt ID only after runtime failure. |

Do not omit suites, substitute a narrower suite, weaken assertions or fabricate
evidence. A held entry is not a request candidate. The 18 entries without prep
reports remain held, not runnable synthetic empty-suite requests.

If the configured runtime check fails, the worker may **only** change the
report to `blocked`, copy the gate's printed receipt ID into `receipt`, and put
the actual diagnostic in `blockers`. Keep its other fields intact. No repair,
rerun or assertion weakening is allowed. Missing receipts are blockers, never
permission to invent an ID. Known Avatar runtime failure on unchanged main is
handled by the ordinary gate, with no special case or autorepair.

## Runtime ownership and meaning of results

The runtime gate owns two separate APFS/reflink-cloned target-cache slots from
the configured seed, isolated browsers and explicit deadlines. On macOS the gate
uses `clonefile(2)` directly; `cp -c` is not safe because it can fall back to a full
copy. Linux uses `cp --reflink=always`. Full target copies are forbidden;
unsupported clone filesystems must be rejected rather than silently copying. Receipts live outside the checkout. Tested code stays
reachable through `verified/<Component>-<receipt-prefix>` refs, separate from unchanged
preparation branches. Workers must not edit those refs, caches or receipts.
Cleanup is a configured queue operation, not a request to repair components.
A 420-second outer deadline keeps each check below the extension's eight-minute
command timeout. Clone warmup has a 60-second budget and component execution a
360-second budget; nested deadlines retain the earlier parent deadline. Internal
budget/storage failures are explicit blockers, not proof of a component defect.
Unexpected SIGTERM/SIGKILL-style child termination stops the run rather than
recording repeated component failures.

An applied **request** means the gate verified the declared focused suites on
the pinned base. An applied **blocked** report means **blocked**, not verified.
Neither outcome completes a component, closes manual/visual gates, proves full
CI passed, or authorizes publication. This document does not claim runtime or
CI has passed.

The coordinator still reviews exact publication heads, runs full existing CI,
handles generated CSS/publication metadata, and performs serial GitHub merges.
It confirms GitHub `MERGED` and fetched-main ancestry before ledger updates.
Any later rebase or changed PR head needs its own validation; an old receipt
is not evidence for untested code.

For persisted outcome totals, run:

```sh
python3 -B scripts/verify_component_runtime.py --status
```

This distinguishes applied requests (focused verified), applied blocked reports,
held tasks, pending work and queue failures. A failed runtime check gets a
receipt outside the checkout. The worker records its ID and diagnostic in a
blocked report without changing code. Successful rechecks can reuse a receipt
only for the same prepared commit, pinned base, suites, review, gate/toolchain
fingerprint, and unchanged tested ref. Runtime cache clones are deleted by
queue cleanup; receipts and checked code refs remain. None of these artifacts
is a substitute for full CI or the outstanding raster/manual gates.
