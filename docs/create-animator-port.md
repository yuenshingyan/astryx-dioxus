# createAnimator port status

## Current Rust-only repair

The recipe and factory now run in Rust. The standalone caller resolves its text color on the same local surface that changes color scheme. This keeps the Discard button white in dark mode. Its eight complete-wrapper comparisons now pass with the original references and zero tolerance.

The shared engine now matches the pinned source's ordinary-effect replacement order and frame-based endpoint retirement. Promotion deadlines use the scheduled motion endpoint, not a delayed retirement time. Unchanged controlled-model checks, including promotion boundaries, and motion/factory regressions pass. The pixel observer requires stable geometry and presentation across consecutive frames. No pixel mask, reference image, numeric tolerance, or assertion was weakened.

Retirement now has a separate handoff path: it writes the final inline pose before cancelling the native effect. Rebuilds retain cancellation-before-start-write ordering. Grouped rebuilds release identity properties after all channel writes, and promotion reasons retain channel join order. Browser regressions observe these boundaries. The appearance observer disables HTTP caching so reused debug asset URLs cannot select a previous WASM build.

The CI job budget is now 45 minutes with user approval. The previous 25-minute runs were cancelled after their completed checks passed. No check or product timing assertion was removed or extended.

The integrated showcase still fails the exact-paint check after motion. Source review confirmed the runtime ordering differences above but did not prove the cause of the remaining shadow differences. Release, live-server, and renderer diagnostics remain in evidence. This repair is incomplete and adds no inventory credit. A separate CI failure from Rust 1.101's native `needless_bool` check is corrected without changing Tokenizer debounce behavior.

## Historical accepted checkpoint

The source-owned factory and shared motion engine are implemented; the supported
[Rust API](rust-animator-api.md) is available. The normal showcase now includes
**createAnimator — Playing cards in plain JavaScript**, with Dioxus-owned
mount/unmount and the unchanged source recipe owning interaction and motion.

Local checks cover independent spring/decay precision, inherited velocity,
arrival/takeover promises, stop/destroy and exact 499/500 ms promotion boundaries.
All eight complete-wrapper captures match the deployed original exactly across
both schemes and all four faces. Comparison uses the approved identical caller
position, no masks and zero tolerance. The caller's missing `0 solid` border reset
was corrected; the factory and motion physics were not changed.

Implementation merged in [#544](https://github.com/yuenshingyan/astryx-dioxus/pull/544)
after both exact-head CI events passed on their first attempt. The required
[acceptance receipt](prerequisite-implementation/createAnimator.json) closes the
eight canonical details locally and advances the integrated inventory to 222/261.
The full-migration parent remains open. Cross-engine/device, AT speech, hydration
and original Vitest execution remain unverified.

## Historical source audit

The following audit predates the implementation and is retained as history.

Reviewed Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/animator/createAnimator.{ts,doc.mjs}`, the public animator tests, its motion engine and curve sources, and `packages/cli/assets/templates/blocks/components/createAnimator/AnimatorPlayingCardsVanilla.{tsx,doc.mjs}`. No implementation, example, or focused tests were found in the worktree, saved branches, or stashes. No runtime or checklist changes were made.

## Verification only (source audit)

- **01 — ownership:** the public factory is framework-independent and wraps one element. One animator per element is a caller rule, not an enforced singleton. The factory should not own sizing, card paint, focus, or pointer listeners.
- **06 / 08 — example contract:** the named template owns native pointer handling and a four-card deck. It reads the last 80 ms of movement, springs home after a gentle or cancelled drag, and uses translation decay only for a horizontal flick above 1,000 px/s. The native Discard button uses a planned `animate` instead and ends an active drag. The next named card and polite announcement follow the exit fade; the template reuses the card node between deals and destroys its animator on teardown. Dioxus would only mount and unmount the example. Surface, text, radius and shadow are existing theme tokens, not animator styles.

## Blocked implementation

- **01–05 / 07 — motion foundation:** the pinned public factory delegates presentation sampling, velocity handoff, independent channel ownership, interruption, stop/dispose, merged `will-change` and reduced-motion planning to `motion/animator.ts`. The port needs a shared owner at `src/motion/animator.js` (new), with curve and policy slices at `src/motion/spring.js`, `src/motion/decay.js`, `src/motion/coast.js`, and `src/motion/reduced_motion_plan.js` (new). The state-change spring and scroll deceleration belong at `src/motion/uikit/springs.js` and `src/motion/uikit/scroll.js` (new); the cross-fade timing belongs in `src/motion/uikit/timing.js` (existing). These paths are outside the assignment. The existing timing readers and component-specific motion do not provide this engine. Moving it under `src/utils/create_animator/` would change upstream ownership and needs approval. No inert facade or independent substitute was exported.
- **05 / 06 / 08 — runnable example:** the example needs the real public factory and a mount/route entry in `examples/showcase.rs`, which is outside the assignment. Hand the focus of any card descendant to the stable Discard button before exiting. Await the exit before removing the node; destroy when releasing it, not between deals if the node is reused. No disconnected showcase or mock animator was added.

## Verification still open

No regression tests were added because no behavior changed. No browser, Rust build, or test suite was run. Once unblocked, use real DOM tests for presentation/velocity across retargets, per-channel takeover and promise settlement, opacity edge stops, freeze/destroy with retained styles, and merged `will-change` restoration 500 ms after the last motion. Cover fine-pointer instant landing and coarse-pointer transparent landing with motion reduction, including mixed decay (x/y keep coasting, other channels follow the planned transition). Exercise pointer capture/cancellation, a held release versus a flick, and keyboard Discard with focus and announcement order. Manual checks remain for touch and mouse on real devices, fade and spring continuity across engines, light/dark appearance, and screen-reader announcements and focus.
