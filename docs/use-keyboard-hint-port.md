# useKeyboardHint closure audit

Assignment: `useKeyboardHint-closure-01`. **BLOCKED — no implementation or closure claimed.**

## Recovery and current tree

Read `AGENTS.md`, `README.md`, and `docs/queue-recovery.md`. Reviewed the saved
`useKeyboardHint` record in
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb:.pi/agent-queues/agent-10.json`:
its result is `failed`, reason `worker exited with code 143`, with no saved
implementation tip. That commit's own diff concerns Stack Toast verification,
not this hook. Neither the saved tree nor the current tree contains
`use_keyboard_hint` implementation, showcase, tests, or port notes. Git history
for the assigned implementation/notes/test paths yielded no recoverable port.
The recovery notes do not identify a keyboard-hint recovery candidate.

## Pinned source reviewed

Fetched and read these files directly from `meta/astryx` revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/hooks/useKeyboardHint.tsx`
- `packages/core/src/hooks/useKeyboardHint.doc.mjs`
- `packages/core/src/hooks/useKeyboardHint.test.tsx`
- `packages/core/src/hooks/anchoredHint.tsx`
- `packages/core/src/Layer/useLayerDismissal.ts`
- `packages/cli/assets/templates/blocks/components/Hooks/useKeyboardHintHookUsage.tsx`

The source defines horizontal/default `[left, right]`, vertical `[up, down]`,
and both `[left, right, up, down]` Kbd sequences. `isEnabled` defaults true;
false suppresses showing without spending the instance. `dismissAfterMs`
defaults unset: the timer is created only for an explicit value. The public
documentation must retain the WCAG 1.4.13 warning that timed removal can hide
content before someone has read it.

Focus must be visible, contained by the composite, and arriving from outside.
An arrow in any direction dismisses a visible hint regardless of orientation;
Escape uses the shared layer dismissal stack; leaving the composite dismisses.
Dismissal spends the instance. Internal focus moves re-anchor, not dismiss.
Pointer entry and React-bubbled focus from portaled children do not spend it.
The named example is a five-star roving radio group using `useListFocus`.

## Exact prerequisite

There is no shared anchored-hint renderer or context-layer controller in this
port. `src/layer/use_layer.rs` currently contains only `LayerPlacement`.
`src/layer/mod.rs` exposes placement, provider, boundary, and private toast/press
support, not the pinned `useLayer` rendering/show/hide/ref API or
`useLayerDismissal` registration API. Searching `src/` for layer-stack,
registration, dismissal, and topmost-layer equivalents found no shared dismissal
stack. Existing truncation tooltip presentation is not that API.

The pinned hook uses `renderAnchoredHint` from the independently owned shared
`hooks/anchoredHint.tsx` (also used by reorderable List) and registers its visible
hint with the independently owned Layer dismissal stack. A hook-local renderer
or Escape listener would silently replace these ownership boundaries. The
project instructions require approval before that adaptation.

**Prerequisite:** coordinator approval and path access to port the shared
context-layer controller and document-scoped dismissal stack under
`src/layer/` (including its module declarations), and the shared anchored-hint
renderer under `src/hooks/anchored_hint.rs` (or its own directory), with shared
styles under `assets/styles/` and their bundle-order registration if needed.
Alternatively, supply these upstream-owned shared APIs before assigning the
hook implementation. These paths are outside this assignment's allowlist.
A mounted showcase would also require coordinator wiring in
`examples/showcase.rs`, which is outside the allowlist.

No hook-local substitute, diagnostic suppression, dependency addition, or
placeholder implementation was committed. All four assigned requirements remain
unverified. This audit is not evidence of behavioral or visual parity.

## Verification boundary

No Cargo command, Chrome instance, preview/background service, or browser runtime
suite was run. No manual-device, spoken-output, or screenshot comparison is
claimed. No Rust/browser suite currently exercises this absent hook.

`tests/kbd.rs` is an existing executable prerequisite suite, runnable by the
coordinator with `cargo test --locked --test kbd`. In particular,
`aliases_symbols_unknown_text_and_duplicate_occurrences_render_without_loss`
asserts all four arrow glyphs, and
`server_output_is_a_single_named_image_with_non_apple_modifier_text` asserts
Kbd image semantics and hidden glyphs. Neither assertion verifies hook
orientation, enablement, timers, focus gating, or one-shot dismissal. The evidence
file declares `kbd` solely as that existing prerequisite suite, not as a passing
hook suite. No new tests were added to assert behavior of an API that does not
exist. Once dependencies are available, DOM interaction tests are still needed
for requirements 02–04; pinned appearance needs reproducible reference captures
and an actual output comparison, not DOM-only checks.

Local checks: evidence JSON parsing and `git diff --check` only.

## Follow-up audit: useKeyboardHint-closure-05

**BLOCKED — requirements 05–08 remain unverified.** Re-read the instructions,
recovery notes, saved Git record, and pinned hook, documentation, anchored-hint
renderer, dismissal API, and five-star example for this assignment. The saved
record still has only exit 143, not a recoverable implementation. Current
`src/hooks/`, `src/utils/`, and hook test/showcase paths contain no implementation
or executable hook suite. No production changes or placeholder tests were made.

- **05:** upstream `onBlur` reanchors internal focus via `layer.ref`; Escape is
  routed by `useLayerDismissal`, not the hint key handler. The current Layer API
  still exposes only placement/provider/boundary support, not the shared
  context-layer controller or document-scoped dismissal stack. There is no
  port assertion for reanchoring, single-layer Escape dismissal, or retained focus.
- **06:** upstream `renderAnchoredHint` renders a fixed, passive, below/start
  surface through the context layer. The hook supplies Kbd arrows inside an
  `aria-hidden` span; documentation requires unconditional last-child placement.
  No port renderer, mounted fixture, reference capture, pixel comparison,
  layout-invariance assertion, or accessibility-tree comparison exists. Kbd's
  existing `aliases_symbols_unknown_text_and_duplicate_occurrences_render_without_loss`
  asserts all four arrow glyphs, and
  `server_output_is_a_single_named_image_with_non_apple_modifier_text` asserts
  hidden individual glyphs and no tabindex. Those are prerequisite assertions,
  **not** proof that the entire hint is hidden or visually faithful.
- **07:** upstream example attaches focus/blur and calls `hint.onKeyDown(e)`
  before `list.handleKeyDown(e)`. The hint key handler only dismisses on arrows;
  it does not prevent default or stop propagation. There is no port API to
  exercise handler order, event flags, or focus/blur attachment.
- **08:** pinned Toolbar, TabList, and SegmentedControl sources import and call
  `useKeyboardHint`. Current `src/toolbar/component.rs`,
  `src/tab_list/component.rs`, and `src/segmented_control/` do not integrate it.
  Existing roving navigation is not evidence of hint integration. Direct hook
  usage must remain limited to custom roving-tabindex composites, not native
  single controls.

Exact prerequisites remain the shared upstream-owned APIs under `src/layer/`
(context controller, dismissal stack/depth and module declarations) and
`src/hooks/anchored_hint.rs`, with shared styles and bundle-order registration
under `assets/styles/` as needed. Supply them or approve adaptation and access
before implementing this hook. Requirement 08 additionally needs coordinator
changes/path access to the three composite owners above, which this assignment
cannot edit. A mounted custom fixture requires `examples/showcase.rs` wiring.
Pinned appearance requires reproducible pinned-source reference captures and
an executable image-output comparison; no DOM-only parity claim is made.

Declared executable prerequisite suite: `kbd` (`cargo test --locked --test kbd`),
not run here and not a hook closure suite. No Cargo, Chrome, background service,
manual device check, or spoken-output check was run. Validation for this audit
is evidence JSON parsing and `git diff --check` only. Parent closure remains
with the coordinator.
