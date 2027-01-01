# Bottom Sheet

`src/bottom_sheet/` owns the native dialog host, scrollable panel, pointer and touch detents, and per-document registry. The controlled `is_open` / `on_open_change` and deprecated `sheet_id` paths remain available. Server markup does not present a native dialog. `final_focus_ref` identifies a DOM ID resolved at close time. `has_scrim: false` uses a manual popover where supported and otherwise `show()`.

## Pinned source comparison

Reference: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/BottomSheet), especially the English doc, `BottomSheet.tsx`, `BottomSheetPanel.tsx`, `bottomSheetStack.ts`, `snapOffsets.ts`, and `useSheetGestures.ts`. The port keeps the 62/92-dvh budgets, theme spacing and surface tokens, 48px stop deduplication, quarter-height peek threshold, and bottom-owned scrim. It does not change Dialog, AlertDialog, Popover, or switcher ownership.

## Implementation follow-up

- **02–05:** The handle permits pinch zoom. Touch pulls can hand off from the scroll body at an edge or after native scrolling reaches it, without taking over a horizontal swipe or a nested scroller that can still scroll. Expanding from a working detent keeps the panel attached to the bottom. Extra stops use the pinned parser's decimal fractions, `%` and `px` grammar. A viewport-sized host gives CSS percentage budgets a definite basis. The floating grab band remains outside the padding a Section can escape.
- **06–09:** The modal registry locks both the root and body. Nested scrollers and composites retain their body Tab stop. Autofocus skips disabled, hidden, inert and nested-layer targets. The tall panel reserves visual keyboard clearance inside the observed content so its last field can scroll into view.
- **08, 10–13:** The registry restores focus after a native modal close, rather than replaying intermediate native openers when closing a stack. Newly eligible nested sheets no longer wait behind a requested ancestor's native closed display rule. Captured update order precedes tree order across separately observed mutations. A no-scrim sheet only handles close requests owned by its focus, not by a nested popover.

## Named examples (15–34)

The functional adaptations live in `examples/showcase/bottom_sheet.rs`; they are not replicas of the upstream artwork or text. Several inline examples and complete templates share the same demo:

| Checklist rows | Showcase |
| --- | --- |
| 15, 31 | Filters: **Open sheet** |
| 16–18, 32 | Nearby places, half-height demo, Ferry Building directions |
| 19–20 | Share actions and scrolling release notes |
| 21, 33–34 | Guarded standalone Review/Confirm and three-height Set up notifications flows |
| 22–24 | Order drill-in with close-all and deep link; nested Saved places detail |
| 25, 29 | Tall comment form and scrolling Edit profile form |
| 26, 30 | Place details with a live page counter |
| 27 | Protected comment/profile forms |
| 28 | Hug / capped / tall height comparison |

## Verification only (not run in this assignment)

- **01–08:** SSR/hydration, controlled refusal, final-focus ID, platform close, required-sheet safeguards, theme/bleed and short viewport geometry, native containment, below-Popover fallback and Tab behavior across engines. Added SSR assertions and browser scenarios for selected cases.
- **10–14:** Native top-layer order, one dimmer, covered state retention, hidden ancestors, iframe isolation, blocked no-scrim presentation and Dialog/AlertDialog/Popover interop. The prepared browser scenarios cover deep link, close-all, a nested host reopening, and standalone replacement/autofocus. Older checkpoint results do not verify this host.
- **15–34:** Browser walkthrough and matched visual and assistive-technology comparison against the pinned examples.

## Rust-only runtime follow-up

Touch drag dismissal now plays `springs.sheetDismissSwipe` from the release velocity at the scoped theme tempo. Its scrim uses the resolved spring's settle duration, easing and compositor start clock. Reopening or dropping the sheet cancels owned motion and clears owned scrim timing. The bounded `bottom_sheet_release.browser.mjs` suite covers the release, synchronized scrim, endpoint hold, tempo changes, reduced motion and cleanup; the existing BottomSheet, closure and switcher browser assertions also passed. This does not close the remaining detent-settling, ordinary-exit, device, appearance or accessibility gates.

## Remaining gaps and blocked verification

- **02–04, 09:** The handoff does not reproduce the upstream inertial settling, routine exit motion, or device-specific delayed keyboard report compensation. Real iOS/Android hardware is needed to verify viewport transitions and touch handoff; a CDP mouse detent test is not a substitute. The short-viewport cutoff is still the local 420px rule.
- **12:** Replacement classification still requires two controlled flips observed in the same DOM mutation batch. An incoming step first mounted later, or a Dioxus render split into separate DOM batches, can use ordinary push/pop. The named flows keep their steps mounted.
- **06, 14:** Other layers are detected through native state rather than instrumented; unusual external top-layer timing and the old-engine fallback are unverified.
- The coordinator must regenerate `assets/astryx.css` and run the shared Rust/browser checks; those were deliberately not run by agent-09. The checklist remains open.

Local checks: Rust formatting for changed Rust files, Node syntax for the composed controller and both browser test scripts, a mock-DOM gesture smoke test (working and peek detents, expansion geometry, touch-edge handoff), and `git diff --check`.

## Closure assignment 33–34: behavioral coverage prepared

Reviewed the saved Git checkpoint `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(it changes the Stack Toast verification target, not Bottom Sheet) and
`docs/queue-recovery.md`. The current ReviewFlow and NotificationFlow already
implement standalone replacement; no production changes were needed.

Re-read both named `.doc.mjs` files and their TSX templates at the pinned commit.
The review template specifies two standalone hug sheets, guarded close callbacks,
Continue/Back and form purpose on review. The multi-step doc calls for different
heights; its TSX actually passes the same `height` to all three steps and exports
`height="hug"`. The existing Rust adaptation deliberately demonstrates hug,
capped and tall, as requested by row 34. Its select/checkbox content is not a
faithful rendering of the upstream RadioList/CheckboxList composition.

`node tests/bottom_sheet_closure.browser.mjs` uses the coordinator's existing
showcase/CDP server (`SHOWCASE_URL`, `CDP_URL`). It checks both replacement
directions, only one requested/open standalone host after exit settlement, one
dimmer, focus ownership/return, confirmation autofocus, Cancel/Save/Finish/Escape,
three increasing panel heights with 62/92-dvh geometry, and retained frequency
and channel choices. `bottom_sheet_switcher` retains the in-flight exit/inert
assertions. The existing Rust suite is `bottom_sheet`.

Only Node syntax and diff whitespace checks were run for this closure assignment.
Cargo, Chrome and all runtime suites are deferred to the coordinator. These are
behavioral tests, not appearance comparisons. **BLOCKED for pinned appearance:**
requires reproducible captures of both pinned React templates (each step, fixed
viewport/theme/fonts/browser) and matching Rust captures with an executable pixel
comparison. No such reference captures exist in this assignment, and starting
Chrome is prohibited. No manual-device or spoken-output verification is claimed.
Parent closure remains with the coordinator.

### Integration readiness repair

The coordinator's integration run at `ca352c4c` passed the two `bottom_sheet`
Rust tests, then stopped at the closure browser suite's initial readiness poll:
`bottom-sheet-examples` was still absent, so `querySelector` threw before any
flow interaction. The poll now short-circuits on a missing section and still
requires both flows' terminal hosts before starting. Production code is unchanged.
A Node mock of the actual readiness expression verifies missing section → false,
partial mount → false, and both hosts → ready. Node syntax and diff whitespace
checks pass. Browser runtime and Cargo were not rerun here, per assignment;
the coordinator must rerun the declared suites. The pinned appearance blocker
above remains unchanged.
