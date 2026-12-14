# useTooltip prerequisites and native-input recovery

This is a partial recovery, not completion of Tooltip or useTooltip migration.
The original review reports and their failed outcomes remain unchanged.

## Source and ownership

The coordinator reconciled both `docs/prerequisite-reviews/Tooltip.json` and
`docs/prerequisite-reviews/useTooltip.json` against the current code.
Saved source comes from `9935e1c6`, `0ce48e17` and `9dd48cb2`.
The reviews identify upstream pin `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`packages/core/src/Tooltip/useTooltip.tsx`, as authority.
This is not a fresh independently executed upstream render.

Tooltip retains ownership of its handle, controller and component rendering.
The existing rendered-text and announcement hooks retain their own ownership.
No dependency, context, announcement service or ownership relocation was added.

## Compatible APIs and actual fixtures

- Per-hook allocation inside `use_hook` supplies distinct trigger, description and CSS anchor IDs.
  Sibling calls no longer collide. Mounted identity stays stable through rerenders.
- `TooltipHandle.described_by` matches the actual component surface ID.
  `anchor_id` identifies its CSS anchor. Existing caller description tokens remain composed.
- `render_tooltip(content)` remains supported.
  `render_tooltip_with_options(content, TooltipRenderOptions)` adds placement/alignment overrides.
  Custom positioning remains excluded by a compile-fail assertion.
- Disabled, toggle and controlled-hook fixtures are siblings outside the original recipe boundary.
  The original Hook Usage assertions still require exactly one surface.
  Existing inline and interaction recipes remain intact.
- Arbitrary Element content remains supported. Noninteractive help is author guidance, not sanitization.

The coordinator added module/root exports. Existing showcase registration remains in place.

### Identity limit

The allocator is process-local. It does not guarantee matching SSR/client identities,
identity across independent bundles, or concurrent server-request hydration.
SSR and rerender tests do not prove hydration. That guarantee remains open.

## Native input diagnosis and repair

The original shared browser suite reproduced the historical second-tap failure.
A fresh hit test showed the open hint, not the button, at the second tap's coordinates.
In Chrome 158, native positioning selected the anchor-centered slide fallback:

- Trigger: x=228.453125, y=789.46875, width=82.703125, height=21.
- Hint: x=179.03125, y=785.96875, width=181.5625, height=28.
- Computed position-area: `none`; both elements referenced the same native anchor.

Additional frames did not remove this overlap. Missing click delivery was therefore
not evidence of a toggle-controller defect.

The controller now uses the existing viewport-aware geometry fallback when native
positioning overlaps the trigger. Healthy native positioning remains unchanged.
The fallback observer is component-owned and disconnects during disposal.
The repaired test uses settled setup scrolling, fresh hit-tested coordinates and
no scrolling between taps. It retains every original touch-policy assertion.
It additionally requires exactly two trusted pointerdown/pointerup/click sequences.
No synthetic fallback click, retry, tolerance increase or process-budget change was added.

## Visible-hold announcements and controlled requests

The controller exposes a separate, deduplicated visible-hold DOM state.
A Tooltip-owned observer forwards that boolean to its component's existing
`use_announce_rendered_text` lifetime. The existing visibility callback wire stays boolean.
The shared announcer, its initial-render policy and other consumers remain unchanged.
No second live-region service is created.

Held text becomes active only when the surface is visible and enabled.
Hover previews and closed controlled requests stay silent.
Repeated show commands do not announce the same visible hold again.
Hide/reopen rearms it. Both observer/eval lifetimes have owner cleanup.

A new test exposed a pending-hold defect: repeating controlled closed props during
a callback-driven rerender erased an earlier show request. Synchronization now
changes visibility only when controlled visibility actually changes.
The exact thirteen-request sequence covers repeated commands, caller commits,
visible holds, closed pending holds and subsequent reopen.

Tests observe live-region writes and callback values. They do not establish actual
screen-reader delivery. Detailed unmount/disposal, cross-engine and speech evidence
remain separate requirements.

## Retained suites and local evidence

Both saved Rust suites and their assertions remain, with sibling/rerender coverage.
The two different saved hook closure-browser bodies are retained as separate files:

- `tests/use_tooltip_controller.browser.mjs`: production-controller geometry, exact timers,
  focus gates and completed-tap policies in an offline fixture.
- `tests/use_tooltip_binding.browser.mjs`: actual showcase binding, descriptions, placement,
  toggle behavior and dismissal state.
- `tests/use_tooltip_hold.browser.mjs`: actual showcase previews/holds, live-region dedupe,
  rearm, disabled silence and exact controlled requests.

`tests/use_tooltip_closure.browser.mjs` executes those bodies sequentially.
It does not replace one saved body with another under the same filename.

Local checks passed:

- Nine focused Rust targets: 38 tests, including 15 Tooltip/hook tests.
- All 77 private library tests and all 22 rustdoc tests, including the four new exclusions.
- Strict focused Clippy, no-default-feature library check, formatting and CSS bundle check.
- Shared Tooltip, inline, hook closure/hold, Dialog/header/alert and imperative lifecycle browsers.
- Announcement, useAnnounce/closure, Text/StatusDot tooltip and presentation browser regressions.

The presentation suite uses a source-derived reference, not an independently executed upstream renderer.
The full local Rust suite was not rerun. Full exact-head CI remains required before merge.

## Remaining gates

The full original standalone hook fixture/suite, the union of all three Tooltip closure
variants, deterministic hydration, complete lifecycle/physical-input coverage,
independent upstream appearance, actual Safari/VoiceOver speech and parent reviews remain open.
No source failure, interruption, original report, checklist box or parent hold was cleared.
The integration inventory is not advanced merely because these prerequisites pass.
