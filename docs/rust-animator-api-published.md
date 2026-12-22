# Public Rust animator API publication

Private coordinator record; historical coordinator ancestry was not published.

- [PR #542](https://github.com/yuenshingyan/astryx-dioxus/pull/542) merged.
- Head: `6f23484fd4d365d133a9904e66e911e74efb72a4`.
- Merge/fetched main: `2bd7635a51edf4c8f38d298a338572c70b1b0601`.
- Checked/proposed/actual tree: `3b869b90e5cb56d03b18165e17ef9ad95ed69d4e`.
- Push `51077260893` and PR `51077408975`: exact-head attempt-one success;
  both raw logs archived. All 23 changed-file hashes, immutable new/old receipts,
  clean-index planning CLI and main ancestry revalidated.
- Receipt `docs/rust-animator-api.json` SHA-256:
  `e4928c42d62064e66f66d5b2144e5a354fbd02cd803ca3b973f131032224d8ff`.

## Actual production feature

The user approved the immediately proposed additive `create_animator` and
`AnimatorHandle` surface: caller-supplied DOM attachment, detached SSR behavior,
animation futures, sampling/stop/explicit destroy, no dependency or existing API
changes. Root exports now provide the supported Rust factory, shared handle,
typed optional channels/options/snapshots, completion future and error categories.
This is not merely a test correction or fixture-only JavaScript interface.

Calls eagerly start the actual shipped source animator before polling the Rust
future. Dropping a future clears its waiter but does not cancel motion. Destroy
remains explicit/caller-owned and is demonstrated with component `use_drop`.
Snapshots are synchronous; typed HtmlElement attachment imposes no selector or
renderer policy. Native/SSR construction is inert identity rest without a fake
server engine. Source reused-node inline/model divergence and permanent destroy
semantics remain unchanged. No `useAnimator` hook or Theme API was added.

The library owns canonical 21-module asset retention under the existing motion
owner. Distinct Rust static descriptor names fix real linker-global wasm-bindgen
collisions with legacy fixture retainers without changing JS names/paths/roles/
registry/namespace. The old fixture retainer is byte unchanged. Factory/recipe
executable bodies and raw source inputs remain unchanged; generated comment
headers now accurately describe the adapter.

## Verification and preserved failures

All **1,983 Rust/rustdoc tests passed**, zero failed/ignored: ten new public
native/SSR tests and four private future/waker tests. Complete retained
**13 native browser suites plus one controlled-model harness** passed. The new
suite uses trusted clicks through actual Rust handlers, not JS factory/bridge
commands, and proves packaging, native 0.5px spring/velocity seek, clones/finite
values/peer, takeover/stop, unpolled-future drop, coast/arrival, attachment quirks,
destroy, unmount/remount and mandatory fine/coarse media reduction.

21 named checks passed: strict all-target native/four-example WASM and production
WASM-lib Clippy, production no-default native/WASM, showcase WASM, generation,
actual-module no-DOM and boundary contracts, shared math/roles, styles/runtime
bundles/fmt/index, 52 runner tests, 54 planning tests/validation. Three entry points
were explicitly WASM-linked (legacy motion/factory and new Rust example), not just
checked; CI retains that regression gate. Clean-index planning CLI passed after
commit. Static independent review found no scoped blocker; no independent
execution claim. Browser75s/CI25min and existing numeric bounds remain unchanged.

Preserved local failures: borrowed temporary JsValue NULL, duplicate descriptor
linker errors, incorrect computed translate literal versus native serialization,
and the Clippy-rejected private no-op waker probe (replaced with meaningful wake
count assertions). No suppression, mask, tolerance relaxation, package install
or CI retry. Initial failed source tree protected by private ref
`refs/astryx-preserved/rust-animator-initial-browser-tree`.

852 existing public paths, two source executable bodies, 18 historical
results/reports, ten queue files and 30 archive files preserved. All #540/#541
accepted/blocked receipts and prior failed heads/logs remain immutable. Historical
full-showcase Timer idle failure remains unwaived.

Inventory remains **221/261**, 40 outside, 2,221 open details and 68 bounded
accepted details; no requirement, ledger or held queue credit. Full original
factory tests/runtime/independent appearance, inherited velocity precision,
controlled 499/500ms promotion boundary, hook/consumer integration,
WebKit/device/speech/hydration and foreign-document/visibility/custom-property/
hit-testing gates remain open. No additional API/dependency/Theme decision was
inferred from this approval.

Evidence: `.git/astryx-evidence/rust-animator-api-65a6c536/`, especially
`complete.json`, `publication/`, `browsers-final/`, `final-*.log`, failed logs,
source snapshots, `approval.json`, static review and preservation snapshots.
