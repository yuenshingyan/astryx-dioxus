# ResizeHandle port

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Resizable/{Resizable.doc.mjs,ResizeHandle.tsx,resizeGesture.ts,separatorAttributes.ts,useResizable.ts,createResizable.ts,utils.ts}`. The pinned handle blob is `1217b48d909c2282eb36287730e56960080ac0f8`.

- `ResizeHandle` retains the controlled integer-pixel API. The additive `ResizeHandleWithOptions` uses the same separator and accepts an optional `ResizableRegion` from `use_resizable`, plus `position` and `pill_placement`. Match the handle and region axes. The source defaults to an always-visible pill despite the family prose; the port does too.
- Size the controlled element from `region.size()`. Pass its ID as `controls` for the ARIA relationship and collapse focus/inert behavior; an inline handle can find its adjacent sibling for focus/inert when no ID is supplied. Put an overlay inside a positioned panel with overflow clipping. For a collapsible overlay, point `controls` at separate content, not an ancestor that contains the separator. The caller must keep the overlay's containing element exposed for it to remain reachable when the content collapses.
- The handle captures the active pointer on the separator and shares pointer handling between grip and grab zone. Collapse reports the minimum as `aria-valuenow` and adds localized `aria-valuetext`; unbounded `aria-valuemax` uses the sizing basis (at least the announced value). `End` does not treat that stand-in as a configured bound. Keyboard resizing uses the two arrows on the handle's axis, preserving the existing Dioxus keyboard contract.
- The showcase includes all five family inline patterns and the source's horizontal divider example. The structured measurement types and single-region hook cover the handle and its examples, not the separately tracked full upstream hook or LayoutPanel controller. This port uses bounded nearest-point dragging, not upstream motion projection or rubber-band animation, and it does not register LayoutPanels or coordinate multiple handles holding the same collapsed pane.

## Remaining verification

The separate [Resizable basis correction](resizable-basis-measurement.md) now has
compiled native-observer and mounted sizing checks, plus the existing handle and
LayoutPanel browser regressions. The subsequent
[sizing validation recovery](resizable-sizing-validation.md) adds exact parsing,
role-specific fallbacks and the original percentage rounding, without completing
the full recovery below. The [selection lifecycle correction](resizable-selection-lifecycle.md)
separates temporary sizing paint from committed pixels, without closing the hook
or factory parent. The approved [additive single configuration](use-resizable-single-config.md)
adds persistence, caller-controlled collapse and callbacks while preserving the
legacy entry point. The [gesture-basis correction](resizable-gesture-basis.md)
now pins percentage resolution through pointer ownership and applies current
bounds on termination. The [keyboard lifecycle correction](resizable-keyboard-lifecycle.md)
now applies source step/move/end callback and persistence ordering, while keeping
the existing key-axis adaptation. These slices still do not close the complete
recovery below. Keep the checklist open for:

- **01–05:** both axes, inline and clipped overlay placement, RTL/reversal, disabled behavior, divider suppression, auto-hide, all pill sides including the collapse flip, custom grips, and translated naming with and without a region.
- **06–10:** resolved and collapsed ARIA, iframe-crossing capture from the visible grip and centered hit area, short and collapsed pane hit sizes, keyboard steps and snaps, bounds/Home/End, Enter/double-click restoration, collapse focus/inert, and capture release on cancellation, lost region, and unmount.
- **11–16:** run and compare the six showcase patterns, including changing the basis after mount for the one-time default and live bounds. Check the WASM showcase build and native library/SSR configuration before claiming migration fidelity.
