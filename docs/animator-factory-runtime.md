# Animator factory runtime and native recipe

Pin: `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Base: `7c240a82afae585e42ceb3a254c22c540ec493c8` (#540).

**Merge blocked:** native reduction landing measured opacity `0.067796` against
this contribution's `0.05` assertion. The pinned unit test applies `<0.05` to
model samples; its native browser test applies `<0.1` to the style-write landing.
No comparator is changed and no failed gate is waived. Aligning those observables
requires approval before this contribution can be merged.

This implements the source-owned JavaScript factory and native recipe, **not** a
Rust crate API or complete `createAnimator` migration. No new Rust public types,
DOM binding policy, dependency or serialized format is introduced. Inventory stays
**221/261**, 40 outside, 2,221 open details and 68 bounded accepted details.
No requirement, held queue or ledger is closed. The applied prerequisite review
is reused; historical applied research is not counted as runtime acceptance.

## Ownership and source

- `src/animator/create_animator.js` retains the whole original factory:
  finite known-channel filtering, state-change spring, translate coast versus
  other-channel momentum, opacity endpoint clipping, arrival/takeover promises,
  snapshots, set/stop, attachable construction and permanent destroy.
- `src/motion/` remains the separately owned genuine shared engine. Its files,
  raw inputs, generator, registry and existing immutable receipt are unchanged.
  No recipe-specific engine or duplicate role table is added.
- `examples/showcase/create_animator.js` retains the entire original native
  `mountDeck` body. Only its export/import and type-erasure boundary change.
  The original React mount/footer is replaced by a thin Dioxus fixture in
  `examples/create_animator.rs`; it is not compiled with a JSX/React toolchain.
- `examples/create_animator.js` owns fixture setup/teardown and a separate
  caller-owned focused-descendant exit example. The original card remains an
  unfocusable named image; no generic focus-transfer policy is inserted into
  the style-free factory or misattributed to that original card.

`scripts/animator_factory_sources.json` records two complete unchanged pinned
inputs with recomputed Git-blob/SHA-256 hashes. The adjacent original-test
provenance records identify inspected source/docs/tests, not execution of their
Vitest/React/interaction-harness suites.

```sh
node scripts/generate_animator_factory.mjs
node scripts/generate_animator_factory.mjs --check
node tests/fixtures/animator-factory/server-contract.mjs
```

Generation uses the existing Node builtin type erasure. It removes only erasure
padding from inputs without trailing whitespace, links explicit imports to the
existing motion graph and exports the original plain-JS recipe entry. There is
no new parser/formatter/physics engine, JS/TS package, compiler or bundler install.
The fixture retains the canonical existing motion modules and the factory/native
recipe as wasm-bindgen snippets; it does not expose those fixture globals as a
supported crate API.

## Verification scope

Executed commands and evidence are recorded in the immutable
[blocked verification receipt](animator-factory-runtime-blocked.json). The latest
full-union run failed; it is not reported as passing or accepted.
The selected browser union retains all nine #540 suites and adds:

- `create_animator`: actual native WAAPI seeking on the state-change curve at
  40/120/250/400/650ms with the original **0.5px** bound, handed release velocity,
  five-channel filtering/styles, independent nodes, real arrival/takeover,
  natural decay and both opacity endpoints, stop/destroy and promotion restore.
- `create_animator_reduction`: native fine/coarse media policy, endpoint-only
  x/scale landing while opacity is at most **0.05**, original **200ms** clock,
  tempo independence, actual translate momentum versus planned other channels,
  attachment/replacement/detachment/fresh remount, permanent destroy and cleanup.
- `create_animator_deck`: trusted CDP keyboard/pointer input, actual source
  release-window/flick/cancel behavior, one-discard guard, keyboard interruption,
  native fade-in channel ownership, named card/polite DOM status, light/dark token
  declarations, caller focus-before-removal and cleanup/remount.

The release-window tests supply controlled timestamps to **trusted CDP events**.
They test the source's 80ms sampling/1000px/s threshold, not physical hand speed.
Native animation pauses/finishes control observable exit/fade phases; they do
not replace the engine. DOM/AX/status and focus observations are not AT speech.
The server contract imports the actual module without a DOM and exercises the
inactive attachable factory; hook SSR and a Rust-root surface are not claimed.

## Source quirks and failed evidence

Native CSSOM canonically serializes source scale `0.5 0.5` as `0.5`. The native
style check delegates that exact source declaration to the same browser CSS
property, without a custom normalizer or changed numeric tolerance. Enter input
includes the native character payload, not a fallback programmatic click.
Failed initial fixture logs and staged trees remain archived.

The original factory resets its **model** to REST when attaching after a detach.
The underlying engine rebuilds only non-default or held-identity channels. A
reused detached node can therefore retain old nonidentity inline translation and
opacity even though `get()` reports REST; held identity declarations can be
released back to a matching stylesheet. A fresh node starts at native rest.
A separate native replay of the Git-blob-verified original factory body reproduced
this result against the same ported shared engine. That is a bounded source-body
replay, not the complete original package/runtime. This source behavior is
preserved, not silently corrected or presented as reused-node paint parity. Permanent destruction remains distinct from internal engine
`dispose()`. The recipe's original async continuations/removed-node ownership are
also retained; no broader cancellation contract is invented.

## Remaining gates

- Supported Rust root factory/handle types and DOM binding; the `useAnimator`
  hook and other consumers. No consequential bridge/dependency decision is
  inferred from this internal JavaScript implementation.
- Full original test union, inherited-velocity precision and exact controlled
  499/500ms promotion-boundary testing; observed native restoration alone does
  not establish that boundary.
- Independently executed original React/template appearance and cross-engine
  painted continuity. Source-derived style checks are not that comparison.
- WebKit/Safari/iOS, physical coarse/fine input, actual speech and hydration;
  complete foreign-document, visibility/custom-property/hit-testing gates.
- Theme forced-reduction API/wiring and all dependent parent migrations.

All thresholds and Browser75s/CI25min budgets are retained. Original #540
full-showcase/Timer failures and all historical failed heads/receipts remain
preserved and unwaived. This enabling slice earns **zero closure credit**.
