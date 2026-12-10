# ResizeHandle port

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Resizable/{Resizable.doc.mjs,ResizeHandle.tsx,resizeGesture.ts,separatorAttributes.ts,useResizable.ts,createResizable.ts,utils.ts}`. The pinned handle blob is `1217b48d909c2282eb36287730e56960080ac0f8`.

- `ResizeHandle` retains the controlled integer-pixel API. The additive `ResizeHandleWithOptions` uses the same separator and accepts an optional `ResizableRegion` from `use_resizable`, plus `position` and `pill_placement`. Match the handle and region axes. The source defaults to an always-visible pill despite the family prose; the port does too.
- Size the controlled element from `region.size()`. Pass its ID as `controls` for the ARIA relationship and collapse focus/inert behavior; an inline handle can find its adjacent sibling for focus/inert when no ID is supplied. Put an overlay inside a positioned panel with overflow clipping. For a collapsible overlay, point `controls` at separate content, not an ancestor that contains the separator. The caller must keep the overlay's containing element exposed for it to remain reachable when the content collapses.
- The handle captures the active pointer on the separator and shares pointer handling between grip and grab zone. Collapse reports the minimum as `aria-valuenow` and adds localized `aria-valuetext`; unbounded `aria-valuemax` uses the sizing basis (at least the announced value). `End` does not treat that stand-in as a configured bound. Keyboard resizing uses the two arrows on the handle's axis, preserving the existing Dioxus keyboard contract.
- The showcase includes all five family inline patterns and the source's horizontal divider example. The structured measurement types and single-region hook cover the handle and its examples, not the separately tracked full upstream hook or LayoutPanel controller. This port uses bounded nearest-point dragging, not upstream motion projection or rubber-band animation, and it does not register LayoutPanels or coordinate multiple handles holding the same collapsed pane.

## ResizeHandle-closure-01 contribution

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`; the saved handle already implements requirements
01–04. Re-fetched the pinned `ResizeHandle.tsx` and confirmed its Git blob is
`1217b48d909c2282eb36287730e56960080ac0f8`; also read the pinned
`Resizable.doc.mjs`. The source interface documents `position` beyond the family
prop table. Its implementation and table default `isAlwaysVisible` to true;
the conflicting invisible-at-rest family prose is not the concrete default.
No production code or stylesheet changes were needed.

Added an executable showcase matrix for both axes: defaults, explicit start/end/
center pills, reversal, disabled, divider, clipped overlay with divider requested,
and hover/focus-only grip. Each case owns an independent collapsible region.
`resize_handle_closure` asserts concrete defaults, axis mismatch disabling and grab
removal, both separator orientations, initial auto/explicit pill sides, and flag
independence including overlay divider suppression. `resize_handle_closure.browser`
compares actual bounding rectangles for zero/one-pixel inline lines, absolute
16px overlays contained by clipping frames, centered grab zones and pill-only
movement. It asserts normal/reversed/disabled key behavior, auto collapse flips
on both panel sides, unchanged explicit placement, visible defaults, and hidden /
hover / focused grip states. The existing `resize_handle.browser` suite remains
declared for coordinator execution.

Local checks: standalone rustfmt on the changed Rust files, Node syntax check of
the new browser suite, and `git diff --check`. Cargo, Chrome, browser execution,
and the full shared suite were intentionally not run (assignment restriction).
These are authored assertions, not passing runtime evidence.

**BLOCKED — pinned appearance:** no reproducible pinned upstream reference
captures or pixel comparison baseline were supplied/found for this matrix.
The coordinator must supply captures at the pinned revision with recorded theme,
tokens, viewport, scale and state, then execute an actual reference/output image
comparison. Geometry/DOM assertions do not close visual parity. No device or
spoken-output verification is claimed. Parent closure remains with the coordinator.

## Integration repair

The coordinator reported E0382 in the option matrix: the component prop closures
moved `pane_id` and `id` while sibling attributes still borrowed them. Both props
now receive clones, matching the existing `SizeExample` ownership pattern. This
changes only showcase string ownership, not handle behavior. Standalone rustfmt,
Node syntax checking, evidence JSON parsing, and `git diff --check` passed after
the repair. Cargo and Chrome were not run; compilation remains for the coordinator.
The pinned-appearance blocker above is unchanged.

## ResizeHandle-closure-13 contribution

Reviewed the saved showcase and browser suite at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and the recovery notes before
editing. Re-fetched the pinned `Resizable.doc.mjs`, `ResizeHandle.tsx`,
`useResizable.doc.mjs`, and `ResizableShowcase.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; the handle blob again matches
`1217b48d909c2282eb36287730e56960080ac0f8`.

Requirements 13–16 already have showcase implementations, so no production or
style changes were made. The invoice is a hook-sized Card in a horizontal Stack,
with label and 240–480px bounds. Floor and ceiling examples use the documented
40%/333px floor and 10%/400px ceiling. The preview provides a horizontal region
and divider; it is not the upstream showcase's full LayoutPanel shell.

Extended `resize_handle_closure` with
`documented_invoice_and_live_bound_patterns_expose_named_regions` and
`horizontal_source_pattern_connects_bounded_region_and_divider`. These assert
named controlled regions, initial invoice size/bounds, horizontal separator
orientation and divider publication. Extended `resize_handle.browser` to assert
Card/Stack structure and rendered widths after Home/End/ArrowLeft; remeasure
percentage bases on both sides of each pixel limit; compare live ARIA bounds
and actual pane widths; and verify relaxed bounds preserve the current selection
rather than resetting defaults. It also checks the horizontal divider's actual
one-pixel width and controlled-pane adjacency. The existing private sizing tests
already assert floor/ceiling resolution and live bound clamping.

Local checks: standalone rustfmt on the edited Rust suite, Node syntax check,
evidence JSON parsing, and `git diff --check`. Cargo, Chrome, runtime suites and
shared checks were not run, per assignment; all new runtime assertions are
unexecuted and declared for the coordinator. No manual device or spoken-output
checks are claimed. Parent closure remains with the coordinator.

**BLOCKED — pinned appearance for 13–16:** reproducible upstream captures for
these patterns at the pinned revision, with theme/tokens, viewport, scale and
state recorded, are not supplied. Supply those references and execute a real
reference/output image comparison before claiming appearance closure. The
geometry assertions above do not establish visual parity.

## ResizeHandle-closure-13 evidence repair

Corrected the evidence browser suite identifier from `resize_handle.browser` to
`resize_handle`; the verifier appends `.browser.mjs` itself. No production or test
behavior changed. `python3 scripts/verify_queue_contribution.py
--require-closure-evidence --list` selects Rust `resize_handle_closure` and browser
`resize_handle` successfully. Node syntax checking and `git diff --check` also
passed. Cargo, Chrome, and runtime suites were not run. The pinned-appearance
reference/comparison blocker above remains unchanged.

## Remaining verification

No new browser or build checks were run. Keep the checklist open for:

- **01–05:** both axes, inline and clipped overlay placement, RTL/reversal, disabled behavior, divider suppression, auto-hide, all pill sides including the collapse flip, custom grips, and translated naming with and without a region.
- **06–10:** resolved and collapsed ARIA, iframe-crossing capture from the visible grip and centered hit area, short and collapsed pane hit sizes, keyboard steps and snaps, bounds/Home/End, Enter/double-click restoration, collapse focus/inert, and capture release on cancellation, lost region, and unmount.
- **11–16:** run and compare the six showcase patterns, including changing the basis after mount for the one-time default and live bounds. Check the WASM showcase build and native library/SSR configuration before claiming migration fidelity.
