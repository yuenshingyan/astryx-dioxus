# Parallel completion proposal

## Current activation

The four read-only reviews completed and applied. The live plan now has
**0 eligible, 250 held and 18 recorded results**. See the
[activation history](parallel-review-activation.md).
The user subsequently approved the ListItem action and Chat density contracts.
Separate coordinator-owned implementation passed [main publication #529/#530](approved-item-chat-implementation.md).
Historical queue drafts and full component/parent gates remain held.
The original proposal and its baseline below remain preserved at commit `26e0adde`.
Its checker reports that historical baseline separately from the live activation.

## Proposal status at 26e0adde

**Proposal only. No agents or queues started. No live hold changed.**

Current inventory: **220/261 integrated, 41 outside integration**.
The checklist has **2,229 open detail IDs**. Integration is not full migration.

The live version-2 settings remain `.pi/agent-queues.json`.
Its ten task files remain `.pi/agent-queues/<agent-id>.json`.
They contain **267 tasks, 0 eligible, 254 held and 14 recorded results**.
One recorded result also has a hold. These counts are not mutually exclusive.

[The machine-readable proposal](../.pi/parallel-completion-plan.json) references
all 41 outside entries and their existing canonical owners. It does not create
another assignment queue. All 2,229 open IDs keep exactly one canonical owner.
The proposal contains four existing review references and eight future drafts.
All 12 phase records are held. They are not 12 additional live tasks.

The current queue checks admit planning reports only. The future implementation
and verification drafts cannot run under that profile. A reviewed admission change
must supply phase-specific checks before those drafts enter the live task files.
Running the existing queue now would not execute this proposal.

## First four lanes

These are independent readiness candidates, not four ready implementations.
Each first-wave review already exists, has no result, and keeps its original
agent, report path, requirement IDs and hold. No applied review is rerun.

| Lane | Existing review / implementation owner | Independent verifier | Detail IDs | Blocking condition |
| --- | --- | --- | --- | --- |
| Navigation: TopNavMenu | `agent-02` | `agent-10` | 5 | Retained Basic raster failure. Preserve the 20 Core-dark/open Home-corner pixels and existing comparator. |
| Lists: ListItem | `agent-01` | `agent-04` | 13 | Click-contract approval remains pending. Full completion also needs original Swipe, keyed-motion and reorder owners. |
| Chat: ChatMessageList | `agent-07` | `agent-08` | 8 | Omitted density must differ from explicit Balanced. The public optional-density decision remains pending. |
| Resize: ResizeHandle | `agent-05` | `agent-03` | 16 | Verify required useResizable runtime and its complete assertion union before handle completion. Motion/pane requirements need current source review. |

The existing review IDs are:

- `review-remaining-TopNavMenu`
- `review-remaining-ListItem`
- `review-remaining-ChatMessageList`
- `review-remaining-ResizeHandle`

Each future implementation ID is `parallel-implement-<Component>`.
Each future verification ID is `parallel-verify-<Component>`.
The JSON defines their exact file scopes, agents, prerequisite gates and suites.
Workers must report a missing path. They must not extend their scopes silently.

### Readiness and saved work

Reviews must inspect fresh fetched-main source, not the private coordinator runtime.
The last verified source snapshot is `9daed2ab4b2db6ee773d0df3f5337195bed38f81`.
Before activation, fetch main again and recheck changed source and dependencies.
The coordinator checkpoint is `d993c56dfa1bd5eb1ab7f84b0a1376cb4d40f352`.
The upstream source pin remains `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Relevant evidence was inspected before proposing these lanes:

- TopNavMenu already has partial recovery #502/#503. Its Basic raster still fails.
  The historical partial-merge waiver does not authorize acceptance or a new waiver.
- ListItem's saved `4e0b0f708` adds contract tests and blocked notes.
  Its static-Item diagnosis is stale: public main now contains shared Item actions,
  selection, disabled guards and delegation. ListItem still needs forwarding.
  That finding does not implement Swipe or motion.
- ChatMessageList's saved `34e6d9e4` tip repairs an evidence suite name.
  Its enclosing notes/tests retain the density blocker and unrun raster/speech gates.
  Do not treat that tip as a new implementation.
- ResizeHandle's `50b1fd40` and useResizable's `65973c0a` tips repair evidence or
  assertions. The enclosing useResizable implementation and failed config/storage/
  callback variants must be reconciled, not blindly cherry-picked.
  `docs/prerequisite-reviews/useResizable.json` is already applied research.
  Read it as a prerequisite input. Do not clear its result or run that review again.
- Registered historical worktrees include missing/prunable paths. Registration
  does not prove an active run or an available checkout. Keep Git refs, failures
  and saved paths. Do not prune or replace them during plan activation.

Historical hints are leads to recheck. They are not current readiness diagnoses.
Readiness reports must identify any newly discovered dependency or approval.

## Dependency and admission graph

Each lane follows this sequence:

1. Confirm that no queue run uses the checkout being changed.
2. Obtain explicit approval to select and dispatch the four read-only reviews.
3. Validate the exact selection change before releasing any selection hold.
4. Execute the existing review contract in isolated worktrees.
5. Review each report and approve its exact implementation scope.
6. Resolve that lane's API and shared-owner prerequisites.
7. Admit the future implementation task with reviewed runtime checks.
8. Integrate coordinator-owned wiring and regenerate bundles.
9. Admit independent verification on the complete candidate tree.
10. Publish accepted candidates sequentially under the existing strict gates.

Readiness does not authorize an API change. Scope approval does not prove a
prerequisite passed. An applied result does not prove runtime acceptance.

The proposal graph separates these conditions:

- `gate:dispatch-readiness` blocks all four review references.
- `gate:scope-<Component>` follows that component's review.
- ListItem implementation also needs its click-contract approval and verified
  original Swipe/motion/reorder prerequisites for the full admitted scope.
  The JSON names the existing Item, animator, gesture, layout and reorder review owners.
  Swipe has no admitted implementation assignment. The coordinator must inspect its
  pinned owner and assign a separate scope before that dependency can pass.
- ChatMessageList implementation also needs its density-contract decision.
- ResizeHandle implementation also needs verified Resizable runtime prerequisites.
  Compatible additive export wiring is not automatically a breaking-API decision.
- `gate:wiring-<Component>` follows implementation and precedes verification.
- TopNavMenu acceptance retains its strict paint gate.

The checker rejects missing edges and dependency cycles in this proposal.
The graph is not a claim that all future dependencies are known.
If a review discovers another prerequisite, keep the dependent work held and
update the plan before admission. Do not invent a cross-owner workaround.

`requires` is descriptive in the installed runner. It does not enforce scheduling.
Explicit `hold` fields remain necessary. No hold releases automatically.

## Ownership and intentional serialization

### Worker-owned files

Each implementation lane has narrow, disjoint component/example/test file paths.
Readiness reviews write only their existing report path. Independent verifiers
write only `docs/parallel-verification/<Component>.json` and do not edit tests.
Build artifacts belong to that worktree's private target directory.

### Coordinator-owned files

The coordinator applies shared hunks and generated output serially:

- `src/lib.rs`, relevant owner `mod.rs` files and shared hook exports.
- `examples/showcase.rs` registration.
- `assets/styles/`, including shared navigation CSS, and generated `assets/astryx.css`.
- Runtime-suite selection and other shared verification wiring.
- Live `.pi/` plans, canonical checkboxes, receipts and integration ledgers.

Workers submit proposed CSS hunks instead of editing a shared stylesheet.
The coordinator preserves `assets/styles/order.txt`. Reordering needs approval.
No worker edits generated bundles, dependencies or canonical closure records.

These are file conflicts, not prerequisite order. Coordinator ownership prevents
concurrent edits. The separate graph determines when a consumer may proceed.

ResizeHandle and useResizable share `src/resizable/`. Do not execute hook recovery
and handle implementation concurrently. The handle remains held until its required
hook behavior passes. LayoutPanel/pane work is a later dependent scope, not an
extra task inside the handle lane.

## Worktrees and resource limits

- At most four active workers. Do not occupy one agent with two concurrent tasks.
- Use new task branches/worktrees from fetched main. Do not publish private ancestry.
- Give every worktree separate Cargo and Dioxus output directories.
- Permit at most two heavy builds, each with `CARGO_BUILD_JOBS=2`.
- Run at most one trusted-input browser suite at a time on this host.
- Run at most one publication sequence at a time.
- Preserve the 75-second browser budget, the existing documented exception, and
  the 25-minute CI budget. Do not increase budgets to accommodate concurrency.

Independent low-resource coding and review can proceed while another lane waits
for verification. A new prerequisite or approval does not block unrelated lanes.
No worker may clear another lane's hold to keep the machine busy.

## Remaining inventory and later waves

The JSON includes all 41 outside entries. Each entry records its canonical agent,
exact requirement references, workstream membership and historical assignments.
The existing 15 discovery groups are not 15 guaranteed implementation steps.

After the first reviews, choose subsequent candidates by current readiness and
complete acceptance scope. Do not commit to the historical lane order.
In particular:

- Keep navigation consumers behind their actual shared-menu owner prerequisites.
- Keep ListItem motion/Swipe work with the original gesture, motion and reorder owners.
- Keep ResizeHandle/LayoutPanel behind the verified Resizable and pane contracts.
- Keep table consumers behind their actual shared geometry/windowing capabilities.
- Keep Outline behind the canonical Markdown heading projection contract.
- Keep Layer/Toast/Popover consumers behind their actual host/lifecycle contracts.
- Keep Lexical, deprecated inclusion, structured URL and localization policy work
  held until their concrete decisions are approved.

Partial implementation can be useful. It does not satisfy missing canonical IDs.
Prioritize complete inventory acceptance rather than repeated prerequisite-only
publications. Do not promise 261/261 from the number of workers.

## Acceptance and publication

Every admitted candidate needs its complete original assertion union, focused
native/WASM/browser checks, source comparison and required consumer checks.
No suite-name repair, helper-only test or saved applied state supplies missing
runtime proof. Keep synthetic input, trusted CDP input, physical devices, source
replay, independent React rendering, speech and hydration claims separate.

Retain the existing publication procedure:

1. Extract only approved files onto fresh fetched main.
2. Verify a clean candidate and first-attempt push and pull_request CI.
3. Confirm unchanged head and equal checked, proposed and actual trees.
4. Confirm the merge and fetched-main ancestry, then revalidate source hashes.
5. Verify the separate integration ledger before advancing inventory counts.

Do not merge stacked candidates concurrently. Refresh each candidate after the
previous merge. A prior candidate's CI cannot authorize a changed head.
This proposal changes no requirement box, parent hold, inventory count or waiver.

## Checks

Run from this coordinator checkout:

```sh
python3 -B scripts/check_parallel_completion_plan.py
python3 -B scripts/test_parallel_completion_plan.py
python3 -B scripts/check_prerequisite_queue_plan.py --check
python3 -B scripts/test_check_prerequisite_queue_plan.py
python3 -B scripts/index_astryx_tasks.py --check
```

Also exercise the installed v2 parser in parse-only mode before activation.
The proposal checker validates preservation hashes, all 41 references, canonical
ownership, phase holds, scope conflicts, dependency edges/cycles and resource limits.
It does not dispatch work or replace the existing live-plan validator.

Planning checks do not execute Rust, browsers or CI. This is a local coordinator
proposal. Do not push this private branch as a publication candidate.
