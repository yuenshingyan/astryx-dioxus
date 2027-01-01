# Private shared motion foundation

## Rust-only runtime ownership follow-up

The live implementation is Rust; the ES-module workflow and inventory figures below are retained historical checkpoint evidence, not current build instructions or migration counts.

The optional `motion-internals` Cargo feature exposes hidden, unstable namespaces for repository probes. Default builds keep the motion module private and omit reference-only math, registry inspection, and the custom-channel capability that has no current component consumer. Probe builds retain those implementations and link the library itself instead of recompiling private source trees. The `motion_contract_probe`, `motion_foundation`, and `create_animator` examples require this feature for WebAssembly builds. No dependency, warning suppression, component prop, or serialized value changed.

Spring tracks retain the physics returned by their solved curve for later rebasing. Resizable pane releases use the canonical relative-velocity conversion after their existing finite-distance validation. The timing facade owns its shared table instance and assembles the full timing table with the same exported press object; isolated contract instances keep their own caches. The Rust-only frozen legacy timing shape now lives in the existing contract-probe export, not the production table. Its exported shape, frozen objects, cached identity, and canonical curve are preserved.

The shared settle-duration calculation now consumes the already-solved movement used for rendering; the existing JS-facing probe interfaces still resolve and validate their role inputs at the boundary. The root marker writer consumes the canonical private attribute properties, without introducing a new Theme policy. Decay coefficients derive from the retained validated rate. Distance settling reuses the speed-threshold clock only when conversion preserves the ratio exactly; subnormal, overflow, and near-rest cases retain the original distance expression. New boundary tests preserve the old clock's floating-point result, including zero endpoints. Switch scale/opacity velocity uses the canonical normalized-coordinate conversion when carrying its value into a resized unit interval.

Timing registration now shares an explicit full/fade-only selection in its original owner. Fade registration still publishes only `timing.curves.move`; the mandatory 200 ms duration remains outside role scaling. The CSS easing parser owns the shared cubic-Bézier grammar, while role values still reject CSS keywords and non-Bézier easing.

The unchanged math, role (debug/release), server-factory, and Rust-boundary contracts pass. Full native tests and strict native all-target Clippy pass. Real browser release-glide, ProgressBar theme timing, Switch motion, foundation, compositor, and reduction suites pass. Theme root lifecycle, BottomSheet release/closure, and unchanged Switch browser cases also pass. The Lightbox coast test establishes a visible, focused page before frame-clock waits; its earlier timeout and the subnormal-test failure remain in evidence, with no automatic retry or weakened assertion. Default WASM lint and strict checks of all probe examples now pass. All unchanged math, role, server-factory, and Rust-boundary contract cases pass against the linked library. Full CI, device, appearance, and inventory acceptance remain separate. The initial exact-paint failures remain in evidence: standalone dark/0 differed in 2,400 channel bytes, and showcase light/2 differed in 18 channel bytes. The standalone caller's inherited text color is corrected, and all eight standalone wrappers now match exactly. The integrated showcase still fails. Ordinary-effect replacement now cancels before inline writes, endpoint timers request frame-aligned retirement, and promotion deadlines remain anchored to scheduled motion ends. Unchanged model and browser regressions pass. The zero-difference paint assertions remain unchanged. No warning suppression or dummy runtime caller is used.

## Historical checkpoint

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Base: public main `8b9523e805ab39585c0b6456ae1b865322f4ab05`.

This is an enabling implementation, not component acceptance. Public inventory
remains **221/261**, with **2,221 open details** and **68 bounded accepted details**.
No requirement, queue hold, assignment result or completion ledger is changed.
The existing applied `createAnimator` prerequisite review was reused, not rerun.

## Implemented slice

Twenty executable ES modules retain the original owners:

- `src/motion/`: spring/Bézier/decay/coast dynamics, sampled easing, role
  registration/resolution, theme tempo, reduction planning, presentation,
  frame-block timing and the complete internal compositor engine.
- `src/motion/uikit/`: the original springs, scroll and complete timing tables.
- `src/private_attributes/reduced_motion.js`: the original private attribute
  writer/reader, including the root mark for portaled content.
- `src/utils/`: development diagnostics and complete structural node/flat-tree
  ES-module helpers. Existing classic-script helpers remain unchanged.

The engine uses native WAAPI tracks per channel, not per-frame style interpolation.
Original start groups, late-retarget handling, analytic value/velocity reads,
keyframe sampling, end holds, presentation coordination, reduction landings,
property ownership, promise settlement, cleanup and promotion are retained.
This is not a recipe-specific or simplified animation engine.

## Source and adaptation boundary

`scripts/motion_foundation_sources.json` records 21 complete unchanged upstream
fixtures and their individual Git-blob and SHA-256 hashes. The fetched import
closure also included the public factory, which was read but is **not ported** in
this slice. The fixture copies are provenance inputs, not installed TS packages.
`tests/fixtures/motion-foundation/original-tests.json` separately records hashes
of nine inspected original test files; only the stated cases are adapted/executed,
not the complete original suites.

Regenerate or check with the **already-installed Node 22.13+ builtin**:

```sh
node scripts/generate_motion_foundation.mjs
node scripts/generate_motion_foundation.mjs --check
```

No JavaScript/TypeScript packages, compiler, bundler or other dependencies were
installed. Normal Rust consumers do not run a TS compiler. The generator erases
types, removes only erasure-added end-of-line padding (the pinned inputs have no
trailing whitespace), and changes import paths and the browser environment expression:

- Filenames use snake_case and explicit `.js` extensions. Exported JS bindings
  retain their original names. One canonical graph retains role-object identity.
- Browser modules read `globalThis.process?.env?.NODE_ENV` instead of assuming a
  Node `process` exists. A missing setting remains **development**. Warning
  deduplication/arguments and unconditional runtime errors are preserved; no
  production-mode workaround suppresses diagnostics.
- Presentation imports the existing `shared_realm_module.js`. Its protocol key
  remains `motion/presentation`, version 1, under the existing **Dioxus-private**
  `astryx.dioxus.shared/` namespace. Neither realm implementation nor namespace
  is replaced. Unused broader upstream realm helpers are not added.
- `timing_module.js` is the complete canonical timing table. The generator derives
  the existing frozen `timing.curves.move` eval literal from that table. The
  legacy `timing.js` bytes, ProgressBar consumers and theme timing remain
  unchanged. No ESM syntax is inserted into their eval embedding.
- The fixture's generated application-owned `runtime_modules.rs` retains the
  original modules because wasm-bindgen does not traverse relative imports. It
  does not create a bundled engine copy or expose a public Rust animator API.

The generated program text is checked against these pinned inputs. No dynamics,
compositor, reduction, thresholds or source timer budgets are rewritten.

## Executable verification

The adjacent immutable receipt records executed commands and their scope.

- `math-contract.mjs`: original numeric vectors/precisions, independent RK4 and
  closed-form references, spring regimes, ramp targets, decay/coast boundaries,
  real detached-engine presentation/velocity/ownership and reduction planning.
- `roles-contract.mjs`: 22 cases for role identities/allowlists, timing registration
  order, tempo scaling/cache identity, parsing, diagnostics, shared-realm collision
  behavior and structural DOM boundaries. Structural fixtures are **not** browser
  or compositor proof.
- `motion_foundation.browser.mjs`: compiled Dioxus/WASM fixture, native WAAPI
  seeking with original **0.26px / 0.0045 opacity** bounds, shared commit clocks,
  end holds, identity/fixed-child release, stylesheet opacity, dialog backdrop and
  disposal.
- `motion_foundation_compositor.browser.mjs`: actual native screencast pixels
  through three **1,000ms** busy-main-thread windows, two independent compositor
  controls, four-quarter coverage, the source **3px** analytic bound and **6px**
  faster-curve discriminator, end-state holding and rejection of a main-thread
  rAF mutant. The mutant exists only as a negative test, never production motion.
- `motion_foundation_reduction.browser.mjs`: native fine/coarse media policy,
  opacity-only dip on the original **200ms** clock, blocked late landing,
  paused-before-start finish/resume, borrowed stylesheet opacity and private root
  mark cleanup. These are emulated media settings, not physical-device evidence.
- The runner retains the union of all three new browser suites plus existing
  ProgressBar, ProgressBar motion, Theme, typography animation and both entry
  animation suites. Browser75s / CI25min budgets are unchanged.

Browser calls invoke the actual internal engine; they do not execute the original
React application or a public Rust factory. Failed fixture attempts and raw logs
are retained separately, with no threshold change, mask or automatic retry.
The compositor fixture owns a separate CDP event connection to the same target;
the common target helper is unchanged. Independent static review strengthened the
fast-spring check: it must land **inside** the busy window, not merely in its tail.

The retained ProgressBar test exposed a pre-existing stale-coordinate bug on a
clean `8b9523e8` baseline. After coarse-pointer styles reflowed the showcase, its
old mouse point hit **Reverse target order**, not the mark; captured trusted
pointer/click targets established this. The test now measures the current coarse
box, asserts the native hit and trusted touch target, then retains the original
tooltip expectation. A separate raw idle trace then showed unrelated hidden
showcase Timers changing `datetime` while the sole visible animation was the
ProgressBar. `examples/progress_bar_patterns.rs` mounts the **same existing
ProgressBarExamples** and the same font/body/main framing, without mounting those
unrelated timers. Both retained ProgressBar suites use this fixture. Whole-document
idle tracing still counts every Layout/Paint/style update with the original limits;
no event is filtered. All 18 appearance comparisons, native interactions, idle and
blocked-thread checks remain. The original full-showcase failures and raw trace
remain preserved; full-showcase idleness is not claimed. No production
ProgressBar/tooltip/press code, comparator, assertion or budget is changed.

## Still open

- Public `animator/` factory and Rust/DOM bridge, hooks and shared layout/pane
  consumers; no existing component is incidentally routed through this engine.
- Theme-driven forced-reduction wiring. The helper is implemented/tested, but the
  existing Theme API has no forced-reduction prop. Tempo must not substitute for
  this setting; a new public API requires approval.
- Full upstream foundation-test union, WebKit/Safari/iOS, actual-device/speech,
  hydration, visibility transitions, registered custom-property animation and
  all gesture/presented-hit-testing integration gates.
- Complete foreign-document engine acceptance. Original global constructor,
  scheduling, stylesheet-diagnostic and `HTMLElement instanceof` cleanup quirks
  are deliberately retained, not silently corrected. Structural DOM checks do
  not establish engine iframe cleanup parity.

Resizable/ResizeHandle, layout/reorder, ListItem/Swipe and other dependent parent
migrations remain open. This implementation earns **zero** component or detail
closure credit.
