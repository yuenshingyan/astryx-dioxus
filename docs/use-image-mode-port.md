# useImageMode verified contract

The five canonical detail requirements (`useImageMode:01–05`) are locally
verified and checked. The full-migration parent remains unchecked. Integration
advanced **210 → 211** after both exact-head CI events and a verified merge in
[PR #494](https://github.com/yuenshingyan/astryx-dioxus/pull/494).

## Source and reuse

Inspected at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/hooks/useImageMode.{ts,doc.mjs,test.ts}` and the CLI-owned
`Hooks/useImageModeHookUsage.{tsx,doc.mjs}` template. The existing production
Rust and JS logic is reused unchanged; only private validation tests are added.
No public API, dependency or upstream ownership boundary changes.

Saved `daa15d2143eb0596ffa6d72caf5838fa13738c35` and
`2d96fa15620f4907438e8c3bf4913e490e5844c0` supplied the recovered independent
sampling/fallback/failure assertions. Their applied states and historical worker
exit 143 remain intact. The original local receipt is retained at
[`prerequisite-implementation/useImageMode.json`](prerequisite-implementation/useImageMode.json).
It describes the earlier local branch, not this isolated main-based candidate.

The original night photo replaces the forest substitute. Its pinned Git blob is
`05115dd7bce5a8089c10f560e06cca9e7003bb02` at
`apps/docsite/public/template-assets/moody-scene-horizontal-1.png`; all 669,332
bytes were verified before use and attributed in THIRD_PARTY_NOTICES.md. Mountain
caption/alternative text now match the template. Asset provenance does not prove
independently executed upstream appearance.

## Requirement evidence

- **01:** None/Dark/Light default and SSR matrix; actual compiled absent/loading/
  CORS/network/HTTP/decode fallback alternatives; fallback-only changes do not
  refetch or overwrite a successful detection.
- **02:** Whole non-square bitmap and normalized rounded crop coordinates;
  compiled same-image regional switching; equal inline region values and caller
  rerenders do not fetch again; invalid settings return fallback safely.
- **03:** Default 0.5, strict equality boundary, 64 decoded-color/threshold cases
  against pinned APCA, and compiled threshold-driven reanalysis of the same image.
- **04:** Native decode and 10x10 OffscreenCanvas; RGB average before sRGB/power
  curve; transient DOM/layout guards and no visible canvas. Not a worker or timing
  guarantee.
- **05:** Mandatory registered Photo Caption/MediaTheme showcase; failure and
  subsequent recovery; actual compiled source changes, late decode, bitmap close,
  owner unmount/remount and unavailable-canvas fallback. Not for video frames.

The regular showcase URL is required; compiled checks no longer silently skip.
`examples/image_mode.rs` isolates caller-owned public options without implementing
a second hook. Fetch rejections and late transports are controlled boundaries;
pixel decoding/sampling are native. No real cross-origin server claim is made.

Review caught an ambiguous white-image/light-fallback missing-canvas assertion.
It now uses black pixels with light fallback, completion acknowledgement and
additional bitmap decode/closure assertions; all selected checks passed afterward.
The review and original missing-mount failure remain in the local receipt.

## Extracted candidate and publication

This contribution is isolated directly on published main `f025b73a`, excluding
unrelated local Layer work, private reconciliation and ten private research results.
Executed checks and the new candidate's fingerprint are recorded in
[`useImageMode-publication.json`](prerequisite-implementation/useImageMode-publication.json).
The existing Rust fallback-only and resource-cleanup behavior differs from some
React effect dependencies/cleanup; this work does not introduce a new API policy.

Publication is verified. Push and PR CI both passed for the unchanged head;
checked/proposed/actual trees matched and fetched-main ancestry passed. Full Rust,
all-target Clippy and WASM checks passed in CI for the isolated contribution.
[Publication proof](use-image-mode-integration.json) records the exact identities. Parent gates
remain open: independent original paint/foreground contrast, cross-engine and any
applicable wider migration review. No budget, comparator, suppression or automatic
retry is introduced. Unrelated known ButtonGroup half-gap and ProgressBar
idle-layout failures are neither repaired nor relabelled passing here.
