# useImageMode local acceptance

The five canonical requirements are verified and published in
[PR #494](https://github.com/yuenshingyan/astryx-dioxus/pull/494): **210 → 211/261**
integrated. Both exact-head CI events, tree equality and fetched-main ancestry
passed. The full-migration parent remains open. [Publication proof](use-image-mode-integration.json)
records the isolated contribution; unrelated local work was not published.

## Source and recovery

Inspected at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/hooks/useImageMode.{ts,doc.mjs,test.ts}` and
`packages/cli/assets/templates/blocks/components/Hooks/useImageModeHookUsage.{tsx,doc.mjs}`.
The existing production Rust/JS implementation is reused unchanged. Only private
Rust validation tests were added to its owner module; no dependency, API or owner
boundary changed.

Saved `daa15d2143eb0596ffa6d72caf5838fa13738c35` and
`2d96fa15620f4907438e8c3bf4913e490e5844c0` were inspected and their independent
sampling, fallback and failure/recovery assertions recovered without removing
current tests or rewriting applied results. Historical worker exit 143 remains
in the integration ledger.

The browser test previously skipped all compiled-hook checks unless an extra
URL was supplied. Requiring the regular runner's showcase URL reproduced the
missing mount. The negative run is retained separately; the fix registers the
existing example and keeps those checks mandatory.

The original night photo is now checked in, replacing the forest substitute:
`apps/docsite/public/template-assets/moody-scene-horizontal-1.png`, Git blob
`05115dd7bce5a8089c10f560e06cca9e7003bb02` (669,332 bytes). Its bytes were verified
against the pinned Git blob before use; attribution is in THIRD_PARTY_NOTICES.md.
The source template's mountain title/alternative text are restored. This fixes
asset provenance, not independent upstream paint comparison.

## Canonical evidence

| ID | Observable evidence |
| --- | --- |
| `useImageMode:01` | Default None and all None/Dark/Light SSR fallbacks; actual compiled consumers retain each fallback for absent source, held fetch, CORS/network rejection, HTTP and decode errors. Live fallback changes do not refetch; successful detection remains authoritative. |
| `useImageMode:02` | Whole non-square bitmap and rounded normalized source coordinates asserted through native OffscreenCanvas; actual compiled whole-image dark to bottom-right light transition; equal inline region values/rerenders do not refetch. Invalid region/settings retain fallback without fetching. |
| `useImageMode:03` | Default 0.5, strict equality boundary and 64 decoded-color/threshold combinations against the pinned APCA formula; compiled threshold change reanalyzes the same red image and changes its result. |
| `useImageMode:04` | Real bitmap decode, 10x10 OffscreenCanvas sampling, channel averaging before sRGB linearization/power curve; transient DOM-creation and layout API guards plus no visible canvas. No worker or paint-time guarantee is claimed. |
| `useImageMode:05` | Mandatory full showcase uses MediaTheme and actual pinned photos; compiled failure/recovery, source/options changes, cancelled late decode, bitmap closure, owner unmount/remount and missing canvas. Documentation retains the warning against rapidly changing video frames. |

`examples/image_mode.rs` is an isolated caller-owned sampler, not a second hook
implementation. Its controls supply ordinary public options; tests exercise the
actual compiled Rust consumer. Fetch failures and transports completing after
abort are explicit controlled-boundary simulations; pixel decoding/sampling are
native browser operations. No real cross-origin server or physical device claim.

Existing Rust behavior validates normalized settings and closes bitmap resources;
fallback-only changes update unresolved output without another fetch. These
existing choices differ from some pinned React effect dependencies/cleanup and
are recorded rather than presented as newly approved API changes.

## Verification and remaining gates

Current receipt: [`prerequisite-implementation/useImageMode.json`](prerequisite-implementation/useImageMode.json).
It records exact executed commands, source/log hashes and the original missing-
mount failure. Focused SSR/private units, library units/doctests, native/WASM
focused Clippy/checks, styles/format/syntax and four browser suites passed. Browser
coverage includes all three image-hook suites and existing MediaTheme coverage,
with unchanged 75-second budgets and no automatic retries or suppressions.

The five detail boxes may close on this local evidence. The parent remains open:
independent upstream paint/foreground-contrast comparison, cross-engine and any
applicable parent gates are not claimed passed. Full-suite remote CI passed for
the extracted candidate: full Rust, all-target Clippy and WASM, on both exact-head
push and PR events without retries or budget changes. Unrelated previously recorded ButtonGroup
native half-gap and ProgressBar idle-layout failures are neither repaired nor
relabeled passing here. No unrelated Layer work is included in publication.
