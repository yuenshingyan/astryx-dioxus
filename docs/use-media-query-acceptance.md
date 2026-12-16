# useMediaQuery: next-step acceptance criteria

## Goal and boundary

Drive one unfinished entry toward completion: **useMediaQuery**.
Success is evidence-backed requirement closure, not another implementation commit
or a change to the aggregate integration count.

This document is a plan, not execution evidence. It does not authorize queue
execution, dependency/API changes, push or merge. Work remains local.

## Fixed requirement set

Assess these three currently unchecked requirements from `COMPONENT_CHECKLIST.md`:

| Canonical ID | Requirement | Acceptance condition |
|---|---|---|
| `useMediaQuery:01` | Query and SSR state | Accept an arbitrary CSS query. The first render returns false for SSR safety; subsequent client state follows the current query's `window.matchMedia` result and changes in either direction. |
| `useMediaQuery:02` | Missing browser capability | When matchMedia is unavailable, retain false without throwing. Matching/nonmatching are behavior states, not visual variants. |
| `useMediaQuery:03` | Documented usage | Provide working examples for viewport-width layout switching, color-scheme preference and motion preference. Explain when existing responsive tokens/props are preferable and that the hook does not guarantee a matching first paint. |

Use the original canonical requirement IDs when recording evidence; do not invent
new IDs or close the parent merely because implementation exists.

## Required procedure

1. Inspect the pinned implementation, English documentation, relevant tests and
   original owner structure at
   `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`.
2. Inspect saved contributions and current code/tests. Retain correct existing
   work, assertions and failure evidence; implement only demonstrated gaps.
3. Map each of the three requirements to explicit observable assertions and
   executed results. Do not use commit count, source inspection or historical
   passes as substitutes for current runtime evidence.
4. Make the smallest owner-preserving changes needed to meet that contract.
   Check query replacement and subscription cleanup where relevant to that
   implementation; do not claim those behaviors from initial matching alone.
5. Run focused Rust/SSR and browser checks, strict focused Clippy, no-default
   library, showcase WASM, formatting and bundled-style checks as applicable.
   Record exact commands, candidate identity, results and any failures.
6. Reconcile the checklist and authoritative status records only where their
   closure rules and the new evidence permit it. Preserve historical research
   results and parent holds; do not fabricate an applied queue result.

## Evidence required for local acceptance

- Explicit SSR/first-render false assertions, including an initially matching
  client environment; final-state-only assertions do not prove the first render.
- Client tests showing matching and nonmatching states, plus live transitions
  in both directions for representative documented query categories.
- A controlled missing-matchMedia case that establishes false and no exception.
- Executed coverage of the mounted examples, not screenshots or text alone.
- Relevant query-update, unmount and stale-subscription behavior checked without
  live network dependencies or new application-owned services.
- All selected checks pass, or every exception is reported as a blocker with
  evidence. No weakened assertions, comparator changes, automatic retries,
  diagnostic suppressions or expanded existing budgets to obtain a pass.

## Stop rule: two permitted outcomes

### A. Accepted locally

All three requirements have current supporting evidence, their applicable local
checks pass, and no implementation gap remains in this bounded scope. Report
which canonical requirements actually closed and the resulting status changes.

**Local acceptance is not automatically full completion.** Mark the component
fully complete only if its existing parent and independent gates are also met.
Do not silently waive CI, hydration, cross-engine or other applicable gates.

### B. Blocked

Stop with one precise next blocking issue instead of silently starting another
prerequisite chain. State:

- the affected requirement and observed failure or missing evidence;
- why it prevents closure;
- the smallest decision or external evidence needed to proceed;
- which other requirements, if any, were legitimately closed.

List other known gates separately; do not imply the named blocker is the only
remaining project issue. Ask before consequential API, dependency, ownership or
compatibility changes. Publication/remote CI remain unrun unless separately
authorized; if required for full closure, report that limitation explicitly.

No unrelated Layer repairs, new workstreams or hold releases belong in this step.
A partial implementation commit by itself satisfies neither outcome.

## Required completion report

```text
useMediaQuery
- Requirements: [actual closed count]/3; list IDs and evidence.
- Local acceptance: accepted / blocked.
- Full component status: complete / incomplete; name remaining gates.
- Checklist/status delta: exact changes, or explicitly none.
- Checks: passed, failed, unavailable and unrun.
- Next blocker: precise issue and required decision/evidence, if any.
- Publication: local only; no push or merge.
```

Do not replace this report with an aggregate integration count. If zero
requirements close, say **zero** and explain why; do not present the step as
completion progress.
