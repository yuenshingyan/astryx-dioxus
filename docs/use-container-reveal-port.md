# useContainerReveal: closure audit (blocked)

Assignment: `useContainerReveal-closure-01` (requirements 01–04 only).

## Recovery and source review

Read `AGENTS.md`, `README.md`, and `docs/queue-recovery.md`. There were no
existing component port notes at this path. The supplied saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only
`scripts/verify_queue_contribution.py` and its test to use the standalone Stack
Toast example. It contains no recoverable Container Reveal implementation.
The recovery notes do not identify another saved Container Reveal contribution.

Reviewed these upstream files at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/hooks/useContainerReveal.ts`
- `packages/core/src/hooks/useContainerReveal.doc.mjs`
- `packages/core/src/hooks/containerReveal.stylex.ts`

Source URL prefix:
`https://raw.githubusercontent.com/meta/astryx/476a3153417dbf75c565f7df05b0784e94ddd59e/`.

The current Git tree has no Container Reveal hook, export, showcase, or focused
tests. This is a missing port, not a completed behavior needing extra assertions.
No production implementation or placeholder tests were added.

## Required behavior and future assertions

- **01:** Assert default enabled getters supply styles; disabled getters supply
  neither classes nor styles, including forced hidden content. Mount, toggle
  enabled off/on, and assert content becomes visible/restores natural behavior.
- **02:** Compare opacity before and after a dwell gate and after a short
  sweep; assert active skips the gate, inactive defeats mouse hover, and focus
  and coarse-primary-pointer media override inactive immediately.
- **03:** Assert natural/inverted opacity at rest and on hover; measure retained
  versus collapsed flow boxes; assert shown ignores container state and hidden
  reappears on focus. Upstream conceal and concealLayoutPreserved both use
  opacity-only styling: do not invent a collapsing inverted branch.
- **04:** Assert hover changes computed paint without component render count
  changes; nested containers reset inherited state/dwell; hidden buttons remain
  mounted, tabbable and accessibility-exposed; focus reveals; coarse primary
  pointer reveals natural content; reduced motion removes fade duration but
  retains the intentional mouse dwell. These are planned assertions, not tests
  that currently exist or have passed.

Upstream uses inherited custom properties for nested scope, discrete position
transitions for natural reveal, and shared `duration-fast` / `ease-standard`
tokens. A faithful implementation requires real pseudo-class/media CSS, not
hover event handlers or static SSR attributes.

## Exact prerequisites

1. Expand the assignment allowlist to permit a new source stylesheet under
   `assets/styles/` and registration in `assets/styles/order.txt`, and allow the
   coordinator to regenerate `assets/astryx.css`; alternatively explicitly
   approve a hook-local stylesheet adaptation. Project instructions require
   styles under `assets/styles/`, while this assignment permits neither that
   directory nor cascade registration and forbids generated-stylesheet edits.
2. Permit showcase registration in `examples/showcase.rs` (or provide a mounted
   fixture) for executable post-mount browser tests. Only the unregistered
   example file is currently allowed.
3. Supply reproducible pinned reference captures and their capture recipe, or
   authorize creating a pinned reference fixture/capture artifact location.
   No screenshot parity comparison is present; DOM assertions would not close
   appearance verification.

## Verification boundary

No Cargo commands, Chrome, services, device checks, or screen-reader checks were
run. Git tree/source inspection is not executable behavior verification. There
are no assigned-requirement test assertions or image comparisons to name yet.
The evidence JSON declares the existing executable Rust suite
`use_entry_animation` only as a neighboring-hook regression suite available to
the coordinator: its `slide_down_is_the_default_preset` assertion checks the
entry-animation default and provides **no Container Reveal coverage**. It was
not run. No unrelated browser suite is presented as Container Reveal evidence.
Parent closure remains with the coordinator.
