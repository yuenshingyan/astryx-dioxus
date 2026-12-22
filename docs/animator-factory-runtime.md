# Animator factory runtime and native recipe

Pin: `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Base: `7c240a82afae585e42ceb3a254c22c540ec493c8` (#540).

Follow-up: the additive [public Rust factory/handle](rust-animator-api.md) now
supplies caller-owned DOM attachment over this unchanged executable factory.
The original #541 receipt remains a historical immutable record; the newer Rust
API does not turn its earlier unrun or deferred checks into past successes.

The initial draft is preserved in the immutable blocked receipt: native landing
opacity `0.067796` failed a model-only `0.05` assertion. After the explicit
proposal, the user's continuation approved matching the original observables:
controlled **model samples <0.05**, native **style-write landing <0.1**. The failed
head and receipt remain unchanged; they are not relabeled successful. No other
comparator, timer budget or production algorithm is changed.

The original #541 slice implemented the source-owned JavaScript factory and native
recipe, **not** a Rust crate API or complete `createAnimator` migration. It added no
Rust public types, DOM binding policy, dependency or serialized format. Inventory stays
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

The original failed run remains in the immutable
[blocked verification receipt](animator-factory-runtime-blocked.json). The
[new verification receipt](animator-factory-runtime.json) records the corrected
head's actual results separately.
The selected browser union retains all nine #540 suites and adds:

- `create_animator`: actual native WAAPI seeking on the state-change curve at
  40/120/250/400/650ms with the original **0.5px** bound, handed release velocity,
  five-channel filtering/styles, independent nodes, real arrival/takeover,
  natural decay and both opacity endpoints, stop/destroy and promotion restore.
- `create_animator_model`: the actual factory/shared engine with the original
  recording WAAPI stand-in and a controlled external clock/frame boundary. Model
  samples retain **<0.05** minimum and first-jump opacity assertions. This is a
  controlled model test, **not native compositor proof** or execution of Vitest.
- `create_animator_reduction`: native fine/coarse media policy, endpoint-only
  x/scale landing while native opacity is **<0.1**, original **200ms** clock,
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

- The separate approved [Rust API follow-up](rust-animator-api.md) supplies root
  factory/handle types and caller-owned DOM binding. The `useAnimator` hook and
  other consumers remain separate; no new dependency or Theme decision is inferred.
- Full original test union, inherited-velocity precision and exact controlled
  499/500ms promotion-boundary testing; observed native restoration alone does
  not establish that boundary.
- Independently executed original React/template appearance and cross-engine
  painted continuity. Source-derived style checks are not that comparison.
- WebKit/Safari/iOS, physical coarse/fine input, actual speech and hydration;
  complete foreign-document, visibility/custom-property/hit-testing gates.
- Theme forced-reduction API/wiring and all dependent parent migrations.

Original thresholds remain attached to their original observables as explicitly
approved. All other thresholds and Browser75s/CI25min budgets are retained. Original #540
full-showcase/Timer failures and all historical failed heads/receipts remain
preserved and unwaived. This enabling slice earns **zero closure credit**.
