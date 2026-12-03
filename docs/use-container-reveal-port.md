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

## closure-05 follow-up audit (requirements 05–06; blocked)

Reviewed the instructions, recovery notes, saved commit and pinned hook, docs,
stylesheet again for assignment `useContainerReveal-closure-05`. `git ls-tree`
and a source search across `src`, `examples`, and `tests` still find no hook,
showcase, export, or Container Reveal test. No production changes were made.
The broader showcase allowlist now resolves prerequisite 2 above, but does not
resolve stylesheet ownership/registration or supply a base implementation.

**05:** The pinned hook documentation explicitly recommends secondary
edit/copy/remove row actions and card/media overlays (Thumbnail remove),
100–250ms hover dwell, immediate keyboard/touch reveal, caller-owned
`forceState` for drag/scroll/menu gates, and keeping essential actions visible.
There are no executable local assertions for these behaviors. After the base
port exists, tests must assert row/overlay visibility before/after dwell,
immediate focus/coarse-pointer visibility even under inactive state, active
menu persistence, suppressed hover during drag/scroll, and an always-visible
essential action. These are requirements for future tests, not claimed tests.

**06 has a pinned-source discrepancy requiring coordinator clarification.**
The hook docs have no UI preset API or named inline examples, but it is not
accurate to say the pinned tree has no associated templates. The complete
GitHub recursive tree response (`truncated: false`) identifies:

- `packages/cli/assets/templates/blocks/components/Hooks/useContainerRevealHookUsage.doc.mjs`
- `packages/cli/assets/templates/blocks/components/Hooks/useContainerRevealHookUsage.tsx`

The former declares `exampleFor: 'useContainerReveal'`, `isReady: true`, and
name `useContainerReveal — Reveal-on-hover Row Actions`; the latter implements
`UseContainerRevealHookUsage` with file-row edit/delete buttons. Also reviewed
`apps/storybook/stories/UseContainerReveal.stories.tsx`, which exports Reveal,
InvertedConceal, PreserveLayout, NestedIsolation, ManyRows, ToggleEnabled,
HoverIntentDelay, ForcedContainerState, and ForcedContentVisibility. These are
Storybook stories, not inline examples in the hook docs. Do not add an absence
assertion that contradicts these pinned sources. Clarify whether 06 means only
the hook documentation's inline catalog or requires the associated CLI template.

The pinned tree also contains candidate visual references at
`.github/visual-baseline/shots/core-hooks-usecontainerreveal--reveal__neutral-dark.png`
and the corresponding `neutral-light.png`. Their existence does not establish
a reproducible capture recipe or a comparison against this missing port.
Before appearance closure, provide/approve a reproducible capture recipe and
reference use, then implement a real image comparison; none exists here.

Verification: source/Git inspection only; no Cargo, Chrome, services, manual
device checks, or spoken-output checks. No focused tests were added because
there is no implementation to exercise, and source-absence tests would not
verify interaction or appearance. The existing executable `use_entry_animation`
Rust suite is declared only as a neighboring regression suite, not evidence
for 05 or 06, and was not run. This audit and the evidence JSON record blockers,
not a placeholder implementation or parent closure.
