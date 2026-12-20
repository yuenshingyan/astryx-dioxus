# Four read-only reviews: activation history

## Completed run

All four reviews applied. Current live state is **0 eligible, 250 held and
18 recorded results**. The 42 assigned IDs were researched, not closed.
Later user-approved ListItem/Chat implementation is recorded [separately](approved-item-chat-implementation.md).
The original source/report checkpoint and the activation instructions below remain
historical evidence. No completed review is rerun or overwritten.

The user authorized activation after the coordinator explained that the proposal
was not runnable. This change selects reviews only. It does not start a queue run.

## Ready selection

| Agent | Task | Only permitted output |
| --- | --- | --- |
| agent-01 | review-remaining-ListItem | docs/prerequisite-reviews/ListItem.json |
| agent-02 | review-remaining-TopNavMenu | docs/prerequisite-reviews/TopNavMenu.json |
| agent-05 | review-remaining-ResizeHandle | docs/prerequisite-reviews/ResizeHandle.json |
| agent-07 | review-remaining-ChatMessageList | docs/prerequisite-reviews/ChatMessageList.json |

Before execution: **267 tasks, 4 eligible, 250 held, 14 recorded results**.
The four tasks own 42 existing canonical detail IDs. No ownership changes.
The other tasks, original results, report bytes, archives and holds remain intact.
All implementation/verification drafts and API decisions remain held.

The original proposal is preserved at `26e0adde54689f83e356436756a1f34136729fb8`.
`.pi/parallel-completion-plan.json` remains the unchanged historical proposal.
Its checker now distinguishes that baseline from the authenticated live activation.
The installed settings remain version 2 with ten existing agent IDs, two concurrent
planning checks and the original planning-only check command.

## Source and report checkpoint

**Use public main `9daed2ab4b2db6ee773d0df3f5337195bed38f81`, not the private runtime
in your queue worktree.** The four tasks have that exact report checkpoint.
The other historical task/report checkpoints are unchanged.

Read `source_snapshot_root` in `.pi/parallel-review-activation.json`.
That absolute directory contains a read-only Git archive of the public checkpoint.
The queue check verifies the critical source families against Git objects at that
commit and the snapshot bytes. If the directory is missing or differs, stop.
Do not substitute the private checkout's code or silently fetch a different base.
The source remains pinned to Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Current task `instructions` replace `historical_instructions` completely.
Historical instructions remain archived context. Their old assessment checkpoint
is not the source/report checkpoint for this run.
Use the queue worktree's canonical IDs, saved assignments and original reports
as history. Read the public snapshot for current code, tests and later receipts.
Git inspection of saved commits is permitted. No build or runtime check is permitted.

## Review contract

Write exactly the assigned report path. Use the exact fields documented in
`docs/prerequisite-queue-plan.md`. Assess each assigned requirement separately.
Set `checks.execution` to `not-run`. A reviewed or blocked report is research,
not accepted implementation or a passing runtime result.

Name original prerequisite owners and exact files. Inspect saved code and failures
before proposing new work. Keep DOM/AX checks, helper probes, compiled runtime,
trusted CDP input, physical devices, source replay, React rendering, speech and
hydration claims separate.

Preserve these specific boundaries:

- ListItem: existing shared Item actions do not implement ListItem forwarding.
  Click-contract approval, original Swipe and keyed motion/reorder remain open.
- TopNavMenu: retain the Basic raster failure and all comparator/provenance/budget
  restrictions. The historical partial-merge waiver does not grant acceptance.
- ChatMessageList: omitted density and explicit Balanced need a concrete contract.
  The prior CommandPaletteItem approval does not authorize this API change.
- ResizeHandle: read applied useResizable research without rerunning or overwriting it.
  A suite-name repair or applied review does not prove hook/runtime completion.

Do not run Cargo, Dioxus builds, tests, browsers, services, other agents, queues or
publication. Do not edit source, tests, APIs, dependency files, live plans, canonical
boxes, historical reports or results. Do not release any implementation hold.

## Operator checks

```sh
python3 -B scripts/check_prerequisite_queue_plan.py --check
python3 -B scripts/test_check_prerequisite_queue_plan.py
python3 -B scripts/check_parallel_completion_plan.py
python3 -B scripts/test_parallel_completion_plan.py
python3 -B scripts/index_astryx_tasks.py --check
```

Exercise the installed parser in parse-only mode before running the queue.
The user may start `queue-run` only after these activation changes are committed
and the coordinator confirms the four eligible task IDs. This document does not
start agents. API approval and implementation admission are separate later steps.
