# useMediaQuery

The three canonical detail requirements (`useMediaQuery:01`, `:02`, `:03`) are
verified locally and checked. The parent remains unchecked. Integration is
publication, not full migration completion; its count changes only after a
verified merge onto fetched main.

## Contract and source

The existing `use_media_query(&str) -> bool` and its hook-owned Rust/JS browser
bridge are reused unchanged. The first SSR/client render returns false; effects
then follow the current query. Equal queries share a native listener; replacement
and final unmount disconnect the appropriate readers. Missing `matchMedia`
retains false. Modern and older listener pairs are supported.

Source inspected at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`:
`hooks/useMediaQuery.ts`, its English documentation and `.test.ts`, plus
`utils/coarsePointer.ts`, all under `packages/core/src/`.

The pinned React implementation additionally accepts a `serverDefault` argument
and can immediately return a matching client snapshot. Those additional API
semantics are not claimed ported: this contribution verifies the existing Rust
fixed-false contract specified by the canonical English/checklist requirements.

## Current contribution

- Register the existing viewport/color/motion examples in the full showcase.
- Require the compiled showcase URL instead of silently skipping those checks.
- Reuse the same example in isolated `examples/media_query.rs` to test a genuinely
  missing browser API without unrelated showcase assumptions.
- Exercise caller-entered arbitrary CSS, shared readers, replacement, whole-parent
  teardown/remount and removed-callback simulation. First-return observations
  record actual Rust results even when all three native queries initially match.
- Retain guidance preferring responsive tokens/props and CSS for a matching first
  paint. Matching/nonmatching are boolean behavior, not hook visual variants.

The negative baseline exposed the missing mount. Its original failure, saved
`7234610994be2249071a654f5219158c455421fe`, local acceptance and source hashes are
preserved in [the original local receipt](prerequisite-implementation/useMediaQuery.json).
That receipt describes the earlier local branch, including its private planning
state; those unrelated follow-ups and research results are **not** published by
this contribution.

The extracted candidate is based directly on published `98610ba1`, not on the
unpublished local Layer work. Its own executed checks and source fingerprint are
recorded separately in
[`useMediaQuery-publication.json`](prerequisite-implementation/useMediaQuery-publication.json).
Removed callbacks are explicitly simulated; viewport and preference transitions
use native desktop Chromium media-query events. Neither is physical-device or
cross-engine evidence.

## Publication and remaining gates

[PR #492](https://github.com/yuenshingyan/astryx-dioxus/pull/492) is verified merged:
push CI and the explicitly authorized PR rerun passed for the exact unchanged
head, checked/proposed/actual trees matched and fetched-main ancestry passed.
The original PR CI 25-minute timeout remains recorded; no budget was changed.
[Publication proof](use-media-query-integration.json) records the 209 → 210
inventory advance. No parent gate is cleared by publication.
Full upstream API fidelity, cross-engine and hydration evidence are not claimed.
Previously recorded unrelated ProgressBar idle-layout and ButtonGroup native
half-gap failures are not repaired or relabelled passing here.
