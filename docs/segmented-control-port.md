# Segmented Control: controlled radio group, layout, and pointer motion

See the [Segmented Control Item follow-up](segmented-control-item-port.md) for the item-specific templates and verification.

`src/segmented_control/` keeps the group, item, and context together. The caller owns the selection. The selected item is the tab stop; Left/Right and Home/End move focus and request selection, skipping disabled items and mirroring horizontal movement in RTL. Up/Down leave focus, selection, and the browser's default action alone. Items support visible or icon-only labels, and a caller click handler can cancel selection. The group supports Hug and Fill layouts and inherits the shared control size.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `SegmentedControl.tsx` (`47a0884d98d7a236387846024d223e4243bdfbe4`), `SegmentedControlItem.tsx` (`fe833a3850a8787ae422f43af838fc6b3db57c50`), and `SegmentedControlContext.ts` (`83c7f45a132cd27c0d3beda19b4f27949916617b`). The primary example retains the pinned Grid/List/Table arrangement. A separate RTL example adapts the item showcase to exercise an icon-only label, disabled skipping, and cancellation.

The keyboard follow-up matches FR2 of the pinned `SegmentedControl.spec.md`
(`02f99605efa824da75065e98e18735ff4575305f`) and the pinned component's
horizontal `useInternalListFocus` configuration.
`node tests/segmented_control_keyboard.mjs` exercises the shipped controller
with DOM stubs in LTR and RTL: vertical keys pass through, and horizontal keys
still skip a disabled segment and request selection without changing the tab
stop while the caller's value is unchanged. Browser integration was not rerun
for this follow-up.

At the original checkpoint, the focused Chrome suite verified radio naming, a single tab stop, keyboard selection in LTR and RTL, disabled skipping, and cancellation. That evidence predates the changes below.

## Implementation against the pinned source

- The group accepts the optional `disabled_message` and uses the shared tooltip controller. When the group is disabled, every radio references the same reason, and the selected radio remains the Tab stop. With an unmatched value, the fallback skips items disabled on their own when possible.
- Hug now uses an explicit intrinsic inline size capped by the container (including a stretching VStack); Fill uses a definite group width and zero-basis equal shares. A truncated label's full text still supplies its radio name. Size-specific height, small text and padding, and icon geometry follow the pinned item's styles.
- As in `useSegmentedSelectionMotion.ts`, the selection is painted on the radiogroup's pseudo-element, with a second pseudo-element for the reduced-motion crossfade. The DOM's controlled selection remains authoritative. Pointer capture tracks mouse, pen, and touch outside the track; release projects onto the horizontal span, including gaps and beyond the ends. Drag releases use the destination's existing cancelable click path. Escape, pointer cancellation, unavailable destinations, and a return to the current selection do not select a different value.
- The pressed overlay uses the shared pressed color token without dimming enabled content. Mixed primary/secondary ink and an inset selected boundary differ from the pinned palette to improve contrast over the translucent track. Forced colors retain native Highlight/HighlightText and do not animate the surface.
- The showcase contains all five pinned arrangements and **In a narrow card** from the pinned docs. The narrow card uses a 264px parent cap to visibly exercise ellipsis with local typography. The existing RTL/cancel example is retained.

## Checklist follow-up

- **Changed (05, 06, 08):** Reduced-motion release fades out the carried surface at its last visible position, without jumping back to the previously checked option. A return to the current selection does not restart its settling animation. The default ink mix has more contrast reserve over the translucent hover overlay: on the representative dark custom backdrop `#242126`, source-token math for Core hover improves from 4.38:1 to 4.75:1. The track stays translucent; arbitrary caller-supplied backgrounds and theme overrides still need an audit.
- **Verification only (01–04, 07, 09–14):** The controlled radio API, sizes/layouts, group-disabled reason, three content patterns, keyboard navigation, narrow Card, and all five named templates already existed and were retained. The pinned contract requires distinct item values; an unmatched controlled value selects nothing and uses the keyboard fallback rather than silently writing a different value. Added SSR assertions and expanded the browser script for the disabled tooltip, Card geometry and AX name, mouse/pen/touch, reduced motion, and composited contrast on representative backdrops.

## Closure assignment SegmentedControl-closure-09 (09–12)

Reviewed `AGENTS.md`, both port notes, `docs/queue-recovery.md`, and saved
Git tree `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before adding tests. That
commit itself changes Stack Toast verification; its group implementation,
showcase, and group SSR test match the starting files here. Read the pinned
upstream group/item implementations, the three assigned TSX templates, and
`InNarrowCard` / `WorkspaceCard` in the Storybook source at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The requested behavior already
exists; no production code, examples, or CSS changed.

- **09:** Existing `segmented_control` browser assertions already compare Hug
  width against the Card's VStack at 264px and 480px. New independent suite
  `segmented_control_closure` compares wide → narrow → wide geometry, requires
  contained segments and no horizontal track overflow, checks actual clipped
  labels use hidden overflow plus ellipsis, and queries each radio's own AX
  node for its full Overview/Activity/Members/Billing name.
- **10:** New Rust test
  `assigned_templates_preserve_pinned_options_selection_and_names` checks the
  actual Disabled Item template's ordered Hourly/Daily/Weekly options, initial
  Hourly selection/sole Tab stop, and Weekly-only disabled state. The new browser
  suite selects both enabled options, checks Weekly cannot replace either,
  and checks End and wrapped ArrowRight skip Weekly.
- **11:** The same Rust test checks Fill's actual Daily/Weekly/Monthly content,
  `data-fill`, and Weekly initial selection. The new browser suite compares all
  three segment widths and track/container widths at 400px and 240px, and cycles
  selection through every option at both sizes.
- **12:** The same Rust test checks the actual icon-only template's Grid/List
  names, SVGs, decorative icon wrappers, absent visible label spans, and initial
  Grid selection. The new browser suite checks small size, each radio's own
  computed AX name, absent label spans, hidden icon wrappers, controlled clicks,
  and ArrowRight selection. These are computed accessibility assertions, not
  spoken-output or manual device evidence.

Local checks passed: direct `rustfmt --edition 2024 tests/segmented_control.rs`,
`node --check` on both the existing group and new closure browser scripts,
`node tests/segmented_control_keyboard.mjs`, evidence JSON parsing, and
`git diff --check`. Cargo and Chrome were not run, as instructed. Coordinator
execution is required for Rust `segmented_control`, existing browser
`segmented_control`, and new browser `segmented_control_closure`.

**BLOCKED — pinned appearance:** No reproducible pinned reference captures for
these assigned arrangements are present in the existing segmented-control test
fixtures or saved contribution. The DOM, geometry, and AX assertions above do
not prove visual parity and no image comparison is claimed. Prerequisite:
reference captures from upstream commit `476a3153417dbf75c565f7df05b0784e94ddd59e`
with recorded theme, font, viewport, device scale and selected/disabled states,
plus matching port captures and an executable raster comparison. Browser
execution/capture must be performed by the coordinator under this assignment's
no-Chrome restriction. Parent closure remains with the coordinator.

## Integration repair (checkpoint `4a5834c0`)

The coordinator log reports all four `segmented_control` Rust tests passing,
then the shared browser suite failing at `programmatic selection slides on a
coarse pointer`. The closure browser suite had not run. The motion controller
resets its surface on a pointer-media `change` event; seeing `matches === true`
does not establish that the queued event/reset has finished. The test previously
clicked Reset immediately after that check, allowing the media reset to erase
the transition under assertion.

The shared browser test now scrolls Board views into place and crosses two
animation frames after enabling touch emulation, before requesting selection.
It requires an initialized lens and the prior Timeline selection before Reset.
The Board checked-state and coarse programmatic/keyboard transition assertions
are retained. No production code or CSS changed. This repairs an input/setup
race identified by inspection; the actual browser result requires the
coordinator's rerun, not an inferred pass.

Repair checks passed locally: browser script syntax, executable Node keyboard
controller suite, an offline execution of the changed coarse-pointer setup
with a queued media reset, evidence JSON parsing, and diff whitespace. Cargo
and Chrome were not run. Both declared browser suites still require coordinator
execution, and the pinned-reference prerequisite above remains blocked.

## Closure assignment SegmentedControl-closure-13 (13–14)

Read `AGENTS.md`, both port notes, `docs/queue-recovery.md`, and the saved tree
at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That commit changes Stack Toast
verification; its segmented-control production and showcase files match this
worktree. Retrieved and read `SegmentedControl.tsx`, `SegmentedControlShowcase.tsx`,
and `SegmentedControlWithIcons.tsx` from upstream commit
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The two examples already exist;
no production, example, or CSS changes were needed.

- **13:** New Rust assertion test
  `standard_and_with_icons_templates_preserve_pinned_content_and_initial_selection`
  checks the actual standard template's ordered Grid/List/Table values and visible
  labels, View mode group name, default md/Hug configuration, absent icons and
  disabled attributes, and Grid as the only initially checked radio and Tab stop.
- **14:** The same test checks the actual With Icons template's identical options
  and selection, one SVG per option, decorative icon hiding, and icon-before-label
  order. Extended browser suite `segmented_control_closure` scopes both templates
  by heading (their group labels are identical), checks each radio's computed AX
  name and visible label, and checks decorative icon order. It cycles every option
  via clicks and tests ArrowRight, End, wrapping, ArrowLeft, and Home, requiring
  exactly one checked radio and matching Tab stop, keyboard focus on the selected
  radio, and the other template's unchanged Grid selection after each operation.

Passed locally: direct `rustfmt --edition 2024 tests/segmented_control.rs`,
`node --check tests/segmented_control_closure.browser.mjs`, executable
`node tests/segmented_control_keyboard.mjs`, evidence JSON validation, and
`git diff --check`. Cargo, Chrome, and the shared suite were not run, per the
assignment. The coordinator must execute Rust `segmented_control` and browser
`segmented_control_closure` (the existing browser `segmented_control` remains
applicable). No manual device checks or spoken output are claimed.

**BLOCKED — pinned appearance for 13–14:** No reproducible upstream reference
captures for these two templates exist in the saved contribution or current
segmented-control fixtures. Required prerequisite: coordinator-provided captures
from the pinned upstream commit, recording theme, font, viewport, device scale,
and selection states, corresponding port captures, and an executable raster
comparison. This assignment forbids starting Chrome. DOM/AX assertions are not
visual comparisons; no pinned appearance parity or completed parent closure is
claimed.

## Evidence manifest repair (checkpoint `ab77f164`)

Removed `segmented_control_keyboard` from assignment 13's browser suite list:
`tests/segmented_control_keyboard.mjs` is a standalone Node controller test,
not a tracked `.browser.mjs` suite accepted by the contribution verifier.
The executable Rust `segmented_control` and browser `segmented_control_closure`
and `segmented_control` declarations remain unchanged. No test assertions or
production files changed. Validated the staged report with
`python3 scripts/verify_queue_contribution.py --require-closure-evidence --list`
and ran the standalone Node keyboard test and diff whitespace check. Cargo,
Chrome, and integration suites were not run; pinned appearance remains blocked
on the reference captures and raster comparison described above.

## Rust-only fine-pointer timing follow-up

The fine-pointer lens now reads the committed destination item's first computed transition duration and easing, as `settleLens` does at the pin. The item keeps timing longhands with its property disabled: the existing port paints selection on the root and keeps ink and hover paint immediate. Coarse-pointer and reduced-motion settling retain their existing paths. Browser-native CSS handles the easing; no Bézier-only conversion is substituted for `linear()` or `steps()`.

`segmented_control_theme_timing.browser.mjs` passed calculated and multi-value durations, Bézier, `linear()` and `steps()` easing, zero duration, and preference cleanup against compiled Rust. The existing `segmented_control` and `segmented_control_closure` browser assertions passed unchanged. An initial regression from adding item-color transitions is retained in `segmented_control-first-timing-1.log`; those unrequested transitions were removed, not hidden by changing assertions. This does not complete the missing coarse spring, velocity, device or pinned-appearance gates below.

## Rust-only reduced-selection compositor follow-up

The reduced-selection path now uses the pinned `motion/uikit/segmented.ts` selection role and two shared motion engines. The incoming `::before` lens is an actual `CrossfadeRole::Entrance`; the departing `::after` retains its visible position and opacity until it fades out. A shared completion state releases both engines, including their parking effects and promotion properties, after both layers land. Weak completion references and an idempotent released state prevent retired callbacks from changing a replacement's marker. Replacing a selection or unmounting releases the same owned resources. Fine-pointer reduced changes are instant; coarse pointers and a finger's release use the shared 200ms clock, including the existing private reduction mark. No new Theme setting is introduced.

The settled observer now checks captured native effects and subtree animations, rather than assuming the root's default `getAnimations()` includes its pseudo-elements. The original refusal and timing assertions are retained; settled parking-effect and marker assertions are stronger. The initial `7 != 5` refusal failure and diagnostic snapshots remain in evidence. A combined build/browser command exhausted its outer execution budget; a separate complete run passed all five profiles without changing test deadlines or retrying failed cases automatically.

The normal fine-pointer destination timing and all existing drag/lift thresholds are unchanged. The new caller-ownership showcase recipe covers refusal, programmatic replacement, and removal. `segmented_control_reduced_fade.browser.mjs` passes fine/coarse, LTR/RTL, fine-primary-pointer touch release, private-mark policy, held-task synchronization, refusal, replacement, and unmount checks against compiled Rust. It checks real native opacity effects, their endpoints and shared clock, and the absence of native holds after settling. The existing group, closure, and theme-timing browser suites pass unchanged. Focused group/item Rust tests, native showcase Clippy, the WASM check, formatting, stylesheet, and Rust-runtime checks pass. Strict WASM lint remains blocked by retained unused-API errors outside this change; no inventory entry or full motion parity is closed.

## Blocked verification and remaining differences

The Node keyboard test, a DOM-stub smoke check for reduced-motion release and Escape, browser-script syntax, targeted Rust formatting, and diff whitespace checks ran locally. The new SSR tests, browser interactions and computed contrast, screen-reader checks, and shared check suite were not run in the assigned worktree. Browser verification needs the coordinator's showcase build and regenerated `assets/astryx.css`. The browser script includes the showcase’s external Board reset to check motion after a caller-driven value change.

Strict upstream coarse motion (UIKit selection/lift and drag-release velocity retention) remains distinct from the requested slide and lift behavior. Outside the reduced-selection compositor path above, the port still uses theme duration/easing for settling and direct tracking of the carried surface. Expanded touch hit bands and keyboard hints are outside this follow-up. The shared checklist remains open.
