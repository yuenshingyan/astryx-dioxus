# Public Rust animator API

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`animator/createAnimator.ts`, backed by the separately owned shared motion graph.
This is the explicitly proposed additive Rust factory/handle and DOM attachment
slice, not the `useAnimator` hook or complete component acceptance.

## Public contract

`create_animator() -> Result<AnimatorHandle, AnimatorError>` constructs a detached,
standalone handle. It needs no Dioxus runtime. On native/SSR it needs no DOM:
values remain identity rest, velocities remain zero, and operations are inert.
There is no fake server-side motion engine.

- `AnimatorValues` has five optional `f64` fields: `x`, `y`, `scale`, `rotate`,
  `opacity`. `with(AnimatorChannel, value)` supplies one field. Omitted channels
  stay untouched; operation boundaries ignore nonfinite values, as upstream does.
  Opacity/scale inputs are not silently clamped by the Rust adapter.
- `AnimatorOptions.velocity` supplies optional initial velocities. Translation
  uses pixels/second, rotation degrees/second, and the other channels units/second.
- `AnimatorSnapshot` contains all five numbers. Its default is identity rest;
  a velocity reading has zero scale/opacity velocity, not their identity values.
- `animate(target, options)` and `decay(velocity)` **start immediately**, before
  their `AnimatorFuture` is polled. Arrival or takeover resolves `Ok(())`; taking
  over one channel settles that call while other channels can continue.
- Dropping a future **does not cancel motion**. It removes its stored waiter;
  the source promise retains its once-callback until settlement. Stop or destroy
  explicitly when required. No task, executor or cancellation library is added.
- `set`, synchronous `get`/`get_velocity`, `stop` and `destroy` forward to the
  actual original factory. Recoverable interop failures use `AnimatorError`
  categories rather than exposing arbitrary JavaScript exceptions or prop values.
- On `wasm32`, `attach(Some(&web_sys::HtmlElement))` binds a caller-supplied node;
  `attach(None)`/`detach()` releases it. No selector, renderer, generated-ID or
  framework-ref policy is imposed by the library. The example's ID lookup is
  application code, not factory behavior.
- Clones share the same actual source object. Use **one animator per element**;
  this remains the caller's convention, not a new enforced singleton registry.
- **Call `destroy()` explicitly**, including in a component's `use_drop` cleanup.
  Dropping the final Rust handle alone is not an implicit destroy policy.
  Destroy is idempotent, settles pending calls, freezes the source snapshot and
  makes later operations/attachment inert.

The source's attachment quirks remain: detach resets the model but leaves the old
node's paint. Reusing a previously painted node is not a request to erase its
nonidentity inline declarations. A genuinely fresh node starts at rest. External
WAAPI seeking does not change the engine model's clock.

`examples/rust_animator.rs` demonstrates caller-owned attachment, actual public
Rust calls, eager futures, independent elements and explicit unmount cleanup.
It has no direct JS factory invocation, fixture module linker or engine fallback;
the **library itself** must deliver the complete original runtime graph.

## Ownership and packaging

`src/animator/create_animator.rs` owns the typed Rust surface and standard-library
future/waker state. `create_animator_dom.{rs,js}` is a thin synchronous-value and
promise-callback boundary over the existing `createAttachableAnimator`. The
JavaScript factory and dynamics are not reimplemented, copied into Rust, parsed
from CSS, or replaced with requestAnimationFrame motion.

`src/motion/runtime_modules.rs` retains the canonical 21 ESM modules because
wasm-bindgen does not traverse local JS imports. It is generated from the same
manifest as the unchanged historical fixture retainer. Library static **Rust
symbol names** have a distinct prefix to avoid linker-global wasm-bindgen
static-descriptor collisions; original JS export names, module paths, role
identity, presentation registry and shared-realm namespace stay unchanged.
Only generated factory/recipe comments are updated to describe the now-available
Rust adapter. Their original executable bodies and pinned raw inputs are unchanged.

No dependency, existing component API, source physics, reduction opt-out,
serialized format, Theme API or shared CSS cascade is changed. Original
#540/#541 receipts and all prior failure records remain immutable.

## Verification boundary

The [immutable verification receipt](rust-animator-api.json) records executed
checks. The native Rust tests cover detached/SSR public contracts; private unit
tests cover waiter replacement, completion, drop and reentrant waker cleanup.
The Node boundary contract executes the real detached source and separately
labels eight structural promise/error-routing cases, not compositor proof.

`tests/rust_animator.browser.mjs` operates through trusted clicks on actual Rust
handlers and observes native DOM/WAAPI. It does not call a JS factory or bridge to
perform the public Rust operations. The original 13-script union is retained,
including its separately labeled controlled-model harness. Native trajectory
bounds, 75-second browser processes and 25-minute CI remain unchanged.

This slice does not close inventory rows or detail IDs. `useAnimator`, full
original unit/browser/template runtime and independent appearance, inherited
velocity precision, exact controlled 499/500ms promotion boundary, foreign-document
and visibility/custom-property/hit-testing, WebKit/devices/speech/hydration, Theme
forced-reduction wiring and dependent parent acceptance remain separate gates.
Inventory stays **221/261**, 40 outside, 2,221 open details and 68 bounded accepted
details until actual bounded acceptance is established.
