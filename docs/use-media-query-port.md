# useMediaQuery local acceptance

**Outcome: three of three canonical requirements verified and closed locally.**
The bounded contract in [the acceptance plan](use-media-query-acceptance.md) is
accepted. It was subsequently verified published in [PR #492](https://github.com/yuenshingyan/astryx-dioxus/pull/492): **210/261 integrated**. This is not a completed parent migration. [Publication proof](use-media-query-integration.json) records exact-head CI, tree equality and main ancestry.

Current receipt: [`prerequisite-implementation/useMediaQuery.json`](prerequisite-implementation/useMediaQuery.json).

## Source and recovered work

Inspected at `meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/hooks/useMediaQuery.ts`
- `packages/core/src/hooks/useMediaQuery.doc.mjs`
- `packages/core/src/hooks/useMediaQuery.test.ts`
- `packages/core/src/utils/coarsePointer.ts`

The receipt records their hashes from the previously verified complete pinned
Core cache. Saved `7234610994be2249071a654f5219158c455421fe` and its original
closure receipt were inspected through Git; neither its applied result nor its
held parent was replaced with a new queue result.

The existing Rust hook, its Rust browser owner and its JS bridge were reused
**unchanged**. They already implement query-keyed answers, shared native watches,
modern/legacy listeners, replacement and drop cleanup. No dependency, public API
or owner boundary changed.

The pinned React implementation additionally accepts a `serverDefault` argument
and can return a matching client snapshot immediately. The existing Rust API
retains the fixed-false first-render contract required by the canonical English
documentation/checklist and this acceptance plan. This work does not claim that
those additional React API semantics were ported.

## Demonstrated gap and correction

The old browser suite exercised the actual JS bridge, but silently skipped its
compiled-hook section without `USE_MEDIA_QUERY_SHOWCASE_URL`. The regular runner
provides `SHOWCASE_URL`. Requiring that URL exposed the missing showcase mount:
`Wait failed document.querySelector('#use-media-query-layout')?.dataset.direction === 'horizontal'`.
The original failure log and its hash are retained in the receipt.

`UseMediaQueryExamples` is now registered in `examples/showcase.rs`. Its three
existing usage categories remain intact. Caller-owned mount controls, an editable
secondary query and first-return observations exercise the same hook without
adding library diagnostics or application services.

`examples/media_query.rs` mounts that same example in isolation. This permits a
real compiled consumer to run with `window.matchMedia` absent without conflating
unrelated showcase components' browser-capability assumptions.

## Requirement closure

| ID | Current observable evidence |
| --- | --- |
| `useMediaQuery:01` | Required `fn(&str) -> bool` API and compound-query SSR false; actual compiled initial results false while native viewport, dark and reduce queries all match; exact caller-entered compound CSS forwarded through Rust to native matchMedia; both-direction changes; query replacement, shared readers, final cleanup and remount. |
| `useMediaQuery:02` | Existing bridge missing-API/legacy cases retained; fresh compiled isolated document has no matchMedia, renders false, processes effects, replaces queries and mounts/unmounts/remounts without runtime exceptions. Matching/nonmatching remain boolean behavior, not visual variants. |
| `useMediaQuery:03` | Mandatory compiled full-showcase viewport, color and motion transitions; SSR assertions retain all headings/defaults and guidance preferring responsive tokens/props and CSS when first paint must match. |

The lifecycle suite also invokes captured removed callbacks explicitly. This is
**queued-callback simulation**, not a trusted native event or physical input
claim. Native viewport/preference changes are tested separately. First-result
observations record actual Rust hook returns; final matching state alone is not
used as evidence for a false first render.

## Executed local verification

All selected runtime checks passed with two Cargo jobs and incremental/debug
artifacts disabled:

- 2 focused SSR tests, 84 library unit tests and 22 doctests.
- Both mandatory browser suites: `use_media_query` (full showcase) and
  `use_media_query_lifecycle` (isolated compiled consumers), desktop
  `Chrome/159.0.8154.59`; unchanged 75-second per-suite budgets.
- Native focused Clippy: library, focused test and both examples, `-D warnings`.
- WASM focused Clippy and checks: library/both examples, `-D warnings`.
- No-default library check, rustfmt, bundled-style check, JS syntax checks and
  21 browser-runner regression tests.

The receipt contains exact command arrays, exit codes, source fingerprint and raw
log hashes. The planning/index validators, 36 planning regressions and the actual
installed version-2 parser also passed; parsing did not register or dispatch queues. No failed assertion, budget or comparator was weakened; no
automatic retry or diagnostic suppression was added.

## Status and remaining gates

The three detail boxes are checked; the `useMediaQuery` parent stays unchecked.
Its canonical review has zero remaining detail IDs and retains its hold, without
an invented applied result. The original 2,289-requirement planning snapshot and
historical research receipts remain unchanged; the live open count is 2,286.
The integration row now records the verified PR #492 merge; its status is `merged`.

**Publication completed after authorization.** The contribution was isolated on
published main, excluding unrelated local Layer and research changes. Both exact-head
CI events passed; full Rust/all-target Clippy and WASM were verified remotely for
that extracted candidate. The first PR job hit its existing 25-minute limit; one
explicitly user-authorized rerun passed without budget changes. Original failure
evidence remains recorded. Parent/independent cross-engine and hydration evidence
is not claimed. Desktop preference emulation is not physical-device evidence.
Previously recorded unrelated ProgressBar idle-layout and ButtonGroup native
half-gap failures remain unresolved and were not rerun in this focused step.
