# Animator factory runtime: blocked draft publication

Private coordinator record; do not publish historical coordinator ancestry.

- Draft PR: [#541](https://github.com/yuenshingyan/astryx-dioxus/pull/541).
- Head: `3a7aa5fb9c0a16da90ed93a350d6125722440c2a`.
- Base remains #540 main `7c240a82afae585e42ceb3a254c22c540ec493c8`.
- Committed/pushed from fresh-main public worktree branch
  `feat/animator-factory-runtime`; **not merged**.
- Immutable blocked receipt: `docs/animator-factory-runtime-blocked.json`.
- All 20 changed-file/receipt fingerprints verified at head; 49 prior shared
  engine/input/generator/receipt/Cargo/root-export files unchanged.
- All 18 historical results/reports, 10 queue files and 30 archive files preserved.

## Implementation and checks

The source-owned factory, whole original plain-JavaScript mountDeck body and thin
Dioxus fixture are implemented. Shared engine remains separate and unchanged.
No new Rust public API, dependency or serialized format is introduced.

Factory generation/shared generation, actual no-DOM server contract, core native
factory, deck native input/focus/lifetime, fmt/styles/runtime bundles, 52 runner
checks, strict new-fixture WASM Clippy and post-commit planning CLI passed.
The deck run observed 53 trusted CDP events with controlled release timestamps;
this is not physical velocity or speech proof. Full native tests and remaining
strict checks were not run locally for this contribution; first-attempt CI is
pending. Static independent review found no scoped implementation blocker but
explicitly left execution/acceptance conditional.

## Merge blocker requiring approval

Latest fail-fast whole 12-suite browser run failed reduction: native computed
opacity before the source translation landing was **0.067796**, against the new
**0.05** assertion. The pinned source unit test uses **<0.05 on model samples**;
the pinned native interaction test uses **<0.1 on style-write landing**. The
comparator has not been changed and the failed strict measurement remains
unwaived. Approval is requested before aligning those distinct observables.
No whole-union success or merge authorization is recorded.

Failed fixture attempts are preserved, including CSSOM scale canonicalization,
correct native Enter character payload, and an overbroad reused-node CSS-string
expectation. A native replay of the original factory body against the same ported
engine confirmed its model-REST/native-left80-opacity.7 reused-node quirk. The
port preserves that behavior, held-identity release and fresh-node reset rather
than silently repairing upstream semantics. Replay is not full original runtime.

Evidence: `.git/astryx-evidence/animator-factory-7c240a82/`, including failed and
successful logs, snapshots, original-body replay, source/test provenance,
review, fingerprints and `blocked.json`.

Inventory stays **221/261**, 40 outside, 2,221 open details and 68 bounded
accepted details; no ledger/requirement/held-queue credit. Rust bridge/hook APIs,
full original tests/paint, inherited velocity precision, exact 499/500ms timing,
WebKit/device/speech/hydration and other parent gates remain open. Do not merge
this draft on CI alone, retry CI automatically, weaken comparisons, alter source
semantics or infer approval for the unresolved test-observable mapping.
