# createAnimator port status

Reviewed Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/animator/createAnimator.{ts,doc.mjs}`, the public animator tests, its motion engine and curve sources, and `packages/cli/assets/templates/blocks/components/createAnimator/AnimatorPlayingCardsVanilla.{tsx,doc.mjs}`. No implementation, example, or focused tests were found in the worktree, saved branches, or stashes. No runtime or checklist changes were made.

## Assignment createAnimator-closure-01 — recovery audit (BLOCKED)

Re-read `AGENTS.md`, `README.md`, and `docs/queue-recovery.md`. Saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast verification
scripts, not animator files. Its animator note records the same missing-engine
blocker. Current `src/`, `tests/`, and `examples/` still have no public factory,
animator hook, or focused animator executable suite. `src/motion/` contains only
`theme_timing.js`, `uikit/timing.js`, and `uikit/progress_bar.js`; none supplies
`createMotionEngine`. No production code or placeholder tests were added.

Retrieved and read pinned `packages/core/src/animator/createAnimator.ts`,
`createAnimator.doc.mjs`, and `createAnimator.test.ts` (the assigned behavior
cases), plus the shared `motion/animator.ts` architecture description, directly
from `https://raw.githubusercontent.com/meta/astryx/` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Assigned requirement findings (source review, **not passing port tests**):

- **createAnimator:01:** `reads every channel at rest: identity` compares
  `{x: 0, y: 0, scale: 1, rotate: 0, opacity: 1}` and zero velocities.
  `set puts values in place at once and writes them to the element` asserts
  `40px 8px`, `0.5 0.5`, `90deg`, and `0.3` styles. The factory is non-React;
  one animator per element is a documented caller rule, not a singleton check.
  Unknown width input leaves `box.style.width` empty. No local equivalent exists.
- **createAnimator:02:** `animate plays the springs.stateChange role on each
  channel` compares values/velocities to `solveSpring`; `animate starts from a
  given velocity, and otherwise from the one on screen` compares the supplied
  900 px/s trajectory and inherited velocity on retarget. The arrival test
  checks pending at 200 ms, resolved after 3,000 ms, and target values. The
  later-animate-or-decay takeover test checks settlement order and position
  continuity. All require the missing shared engine and spring role.
- **createAnimator:03:** `decay coasts x and y on the normal deceleration from
  the velocity` compares samples and resting positions to `solveDecay` and
  checks completion. Mixed x/rotate tests distinguish takeover from both
  channels stopping. The opacity-coast test asserts the lower endpoint 0;
  a local suite must additionally assert upper endpoint 1. The set-style test
  and set-takeover test check immediate values and early settlement. No local
  decay, channel takeover, or drag-following implementation exists to test.
- **createAnimator:04:** `stop halts every channel where it is on screen`
  compares a held snapshot after 2,000 ms, zero velocity and settlement.
  `destroy stops everything; the animator does nothing after it` asserts
  cancelled animations, no new animation records, resolved inert calls and
  zero velocity; `destroy removes every listener it added` compares removal
  and addition counts. The factory calls stop then dispose to retain displayed
  values. A local suite must also compare displayed styles before/after destroy.

**Exact prerequisite:** approve expanding the allowlist to the shared motion
owners listed below (and the public upstream `src/animator/` owner), or supply
those implementations in a coordinator commit. Alternatively, explicitly approve
relocating those owners under the allowed utility paths. The current allowlist
alone does not authorize changing upstream ownership boundaries. No new dependency
is requested. Focused tests are blocked by the absent runtime, not merely by the
instruction against running Cargo/Chrome. No visual parity, device check, or
spoken-output evidence is claimed; reference captures and image comparisons would
be required for a later appearance claim. Parent closure stays with the coordinator.

Declared existing executable regression suite: `use_entry_animation` (Rust).
Its `slide_down_is_the_default_preset` asserts SlideDown, and
`server_has_no_entry_style_even_with_the_scope_enabled` asserts five None styles
and visible SSR content. This adjacent suite **does not verify createAnimator**.
No animator browser suite exists. Checks for this audit: JSON parsing and
`git diff --check`; Cargo, Chrome, browser suites, and the full shared checks
were not run, as instructed.

## Verification only (source audit)

- **01 — ownership:** the public factory is framework-independent and wraps one element. One animator per element is a caller rule, not an enforced singleton. The factory should not own sizing, card paint, focus, or pointer listeners.
- **06 / 08 — example contract:** the named template owns native pointer handling and a four-card deck. It reads the last 80 ms of movement, springs home after a gentle or cancelled drag, and uses translation decay only for a horizontal flick above 1,000 px/s. The native Discard button uses a planned `animate` instead and ends an active drag. The next named card and polite announcement follow the exit fade; the template reuses the card node between deals and destroys its animator on teardown. Dioxus would only mount and unmount the example. Surface, text, radius and shadow are existing theme tokens, not animator styles.

## Blocked implementation

- **01–05 / 07 — motion foundation:** the pinned public factory delegates presentation sampling, velocity handoff, independent channel ownership, interruption, stop/dispose, merged `will-change` and reduced-motion planning to `motion/animator.ts`. The port needs a shared owner at `src/motion/animator.js` (new), with curve and policy slices at `src/motion/spring.js`, `src/motion/decay.js`, `src/motion/coast.js`, and `src/motion/reduced_motion_plan.js` (new). The state-change spring and scroll deceleration belong at `src/motion/uikit/springs.js` and `src/motion/uikit/scroll.js` (new); the cross-fade timing belongs in `src/motion/uikit/timing.js` (existing). These paths are outside the assignment. The existing timing readers and component-specific motion do not provide this engine. Moving it under `src/utils/create_animator/` would change upstream ownership and needs approval. No inert facade or independent substitute was exported.
- **05 / 06 / 08 — runnable example:** the example needs the real public factory and a mount/route entry in `examples/showcase.rs`, which is outside the assignment. Hand the focus of any card descendant to the stable Discard button before exiting. Await the exit before removing the node; destroy when releasing it, not between deals if the node is reused. No disconnected showcase or mock animator was added.

## Assignment createAnimator-closure-05 — remaining requirements audit (BLOCKED)

Re-read the instructions, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. Re-fetched the pinned public
factory/tests, shared motion animator and `AnimatorPlayingCardsVanilla.tsx` and
`.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Current local
`src/`, `tests/` and `examples/` still contain no createAnimator implementation
or executable animator suite. The earlier ownership blocker remains; no production
code or placeholder tests were added.

- **createAnimator:05:** upstream `set puts values in place at once and writes
  them to the element` compares translate `40px 8px`, scale `0.5 0.5`, rotate
  `90deg`, and opacity `0.3`. Shared `writePromotion` merges existing inline or
  stylesheet reasons, and `scheduleDemote` uses `PROMOTION_LINGER_MS = 500`
  after the latest segment, rescheduling while motion/start groups remain.
  These are source findings, not local runtime assertions. Local tests must
  assert preserved reasons during motion and restoration at the 499/500 ms
  boundary after the last motion, plus exit completion before removal and
  destroy. The deck reuses its card; its teardown destroys before removing it.
- **createAnimator:06:** upstream native Discard calls
  `await animator.animate({x: 400, opacity: 0})`; only the actual pointer throw
  calls `decay`. There is no local keyboard/AT or focus-transfer implementation.
  Future tests must assert native keyboard activation, focus transferred from a
  focused card descendant to the stable Discard button before exit, and polite
  status/deal ordering after exit. Source `role=img` and `aria-live=polite` alone
  do not prove keyboard behavior or spoken output.
- **createAnimator:07:** upstream `on a coarse pointer, a move becomes a
  cross-fade: the travel lands while transparent` asserts all sampled x values
  are endpoints and landing opacity is below 0.05. `on a fine pointer, a move
  lands at once` asserts immediate x=200/scale=2. `a release coast keeps its
  momentum: it continues the throw` compares x with `solveDecay` at 200 ms.
  The public factory sends x/y to `motion.decay` and scale/rotate/opacity to
  `motion.play`; the shared engine reads user/theme reduction without an
  override. Local tests must additionally cover touch scale and mixed-channel
  decay; these upstream assertions were read, not executed here.
- **createAnimator:08:** the pinned doc names “createAnimator — Playing cards
  in plain JavaScript”. `mountDeck` owns native pointer capture/listeners,
  writes x/y/rotation during drag, derives release velocity from the last
  80 ms, springs home on gentle/cancelled release, and flings only above
  1,000 px/s horizontally. The wrapper only mounts/cleans up. No local example
  exists to compare. Appearance needs reproducible pinned reference captures
  and an executable image comparison, not DOM-only assertions; neither is
  supplied by this audit.

**Exact prerequisites:** coordinator supplies the shared motion engine/curve,
policy and role owners listed above and public animator owner, or approves their
allowlist expansion (or explicitly approves relocation under allowed paths).
Also authorize `examples/showcase.rs` routing for the real mounted example.
Pinned reference captures and an image-comparison test remain prerequisites to
any appearance claim. No dependency is requested. No manual device or spoken
output checks are claimed. Parent closure remains with the coordinator.

Existing executable suite declared for coordinator regression: `use_entry_animation`
(Rust); `slide_down_is_the_default_preset` and
`server_has_no_entry_style_even_with_the_scope_enabled` are actual existing
assertions but do not verify these animator requirements. No animator browser
suite exists. Only evidence JSON validation and `git diff --check` were run;
Cargo, Chrome, background services and shared suites were not run as instructed.

## Verification still open

No regression tests were added because no behavior changed. No browser, Rust build, or test suite was run. Once unblocked, use real DOM tests for presentation/velocity across retargets, per-channel takeover and promise settlement, opacity edge stops, freeze/destroy with retained styles, and merged `will-change` restoration 500 ms after the last motion. Cover fine-pointer instant landing and coarse-pointer transparent landing with motion reduction, including mixed decay (x/y keep coasting, other channels follow the planned transition). Exercise pointer capture/cancellation, a held release versus a flick, and keyboard Discard with focus and announcement order. Manual checks remain for touch and mouse on real devices, fade and spring continuity across engines, light/dark appearance, and screen-reader announcements and focus.
