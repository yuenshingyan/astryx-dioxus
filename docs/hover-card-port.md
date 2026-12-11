# Hover Card: supplementary previews

Compared with the Meta Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`: `HoverCard.tsx`, `useHoverCard.tsx`, `HoverCard.doc.mjs`, `utils/triggerFocus.ts`, `Layer/useTouchTrigger.ts`, and the five HoverCard template sources and descriptors. The port uses logical CSS anchors, the existing focus and completed-tap predicates, and HoverCard-owned presentation and visibility. It does not change the shared Layer or Popover controllers.

`HoverCard` and `ControlledHoverCard` keep their existing props, including public struct literals. `HoverCardWithOptions` adds alignment, focus/touch policies, enablement, and initial or controlled visibility. The `has_hover_indication` prop accepts an enum or a boolean. `use_hover_card` binds a caller-rendered trigger by DOM ID and renders the surface separately.

- Mouse hover waits 300 ms and departure waits 200 ms by default. `auto` focus tests the current trigger at focus arrival, including a member reached by roving tabindex. Touch waits for a completed tap. `auto` leaves working buttons, links, and other controls alone; `aria-disabled` controls can expose their reason. The next outside tap dismisses a tap-opened card.
- Initial open is uncontrolled unless `is_open` is supplied. Escape from the trigger or card requests closure without changing a controlled value. If the caller closes while focus is inside, the controller restores focus to the trigger. The original controlled component's outside-click request is retained.
- Text (including interpolated numbers and fragments with empty branches) gets a focusable inline span and the optional dashed underline. The wrapper for an element trigger uses `display: contents`; the first element is wired without forwarding a Rust ref. Content stays required and rich; an optional label gives it a named dialog instead of an unnamed group. Use a Popover or Dialog for required controls and workflows.
- Prefer block context. The client renderer extracts the surface from its inert marker and places it after the outermost incompatible ancestor in paragraph, heading, or link contexts, retaining the Dioxus root for events. Reading and tab order can differ. Chromium cannot use a trigger in SVG `foreignObject` as an anchor; position an HTML trigger over the SVG instead.

The showcase includes the initially open Jane Doe avatar card, the direct-hook Alex Morgan profile, the two-term paragraph definition, the Getting Started Guide link summary, and the profile with role and biography. The link uses a local fragment and the examples use existing local primitives and native HTML. The separate controlled example exercises caller-declined dismissal; its close control is for demonstrating focus return, not a recommended preview workflow.

## Implementation changes

- **HoverCard:01:** CSS placement and alignment now resolve against the card's own direction, not the viewport containing block. The card also resyncs direction when the open trigger's direction context changes.
- **HoverCard:03:** Auto tap now walks past neutral decoration to the actual working or disabled control. A `role="presentation"` descendant no longer masks the disabled state of an enclosing link or button.

## Verification only — checklist remains open

- **HoverCard:02, 04–08:** Focus policies, text/element triggers, indication, enablement/timing, caller-owned visibility, and rich content roles were already present. Added SSR assertions for defaults, policy values, text and empty branches, and the inert host; the existing browser test covers controlled Escape and focus return.
- **HoverCard:09–14:** Client corrective hosting, outside-tap dismissal, and the five named examples were already present. Browser coverage now checks RTL geometry, the named examples, paragraph correction, and the auto-tap disabled-reason regression. Live runs, including roving focus, pen behavior, reading order, and visual comparison against upstream, remain pending. Chromium's SVG `foreignObject` anchor limitation is documented, not worked around.

## Blocked parity

- **HoverCard:06:** Document-wide, topmost-only Escape beyond the trigger and card needs shared dismissal coordination in `src/layer/mod.rs`, `src/layer/use_layer.rs`, and participation from `src/dialog/dialog.js`, `src/popover/popover.js`, and `src/popover/use_popover.js`, outside this assignment. The existing scoped Escape contract remains in place.
- **HoverCard:09:** The corrective portal targets client rendering. The server HTML parser preserves the inert host, but the Dioxus 0.7 hydration walk in `dioxus-interpreter-js/src/js/core.js` does not traverse `template.content`. This implementation does not support fullstack hydration of that host.

Local checks: rustfmt on the changed Rust test, Node syntax checks, and Git whitespace. Rust build/test/lint checks, browser runs, and shared CSS bundle regeneration and verification were left to the coordinator.

## HoverCard-closure-01 follow-up

Reviewed the saved source and port notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, and the pinned upstream HoverCard component, hook, descriptor, focus predicate, and touch policy. The four assigned policies already exist; no production Rust, JavaScript, or CSS was changed.

- `hover_card_closure` (Rust) adds assertions for every rendered placement/alignment pair and the complete text/element × auto/true/false indication matrix. Existing `hover_card` asserts default policies and configured focus/touch values.
- `hover_card_closure` (browser) uses the new showcase policy fixtures to check descendant focus under auto/always/never, direct focus under never, and ArrowRight-driven tabindex promotion followed by descendant focus under auto. Completed touch taps check native click delivery, auto/tap/none visibility, aria-disabled reason disclosure, outside dismissal, and non-action text toggling. Computed decoration checks text-only indication under all three policies.
- Existing browser `hover_card` already compares side and edge/center geometry across all 24 placement/alignment/direction cases, including live trigger direction changes, and covers the neutral-decoration disabled-link regression.

These suites are declared for coordinator execution; Cargo and Chrome were not run here, as instructed. Local verification is limited to rustfmt, Node syntax, JSON parsing, and Git whitespace checks. No manual device or spoken-output checks were performed.

### Integration repair

The coordinator reported all five focused Rust tests passing, then browser `hover_card` failing its `ltr: below/start` side assertion. That loop changed placement and immediately sampled geometry in the same JavaScript task. It now crosses a rendered frame (two `requestAnimationFrame` callbacks) before its single sample, allowing Chromium's anchor-position fallback state to update after each mutation. All 24 direction/placement/alignment cases and their side/2px alignment assertions remain intact; no assertion retries or production changes were added. This addresses the test's layout synchronization; a coordinator browser rerun is still required to confirm the failure is resolved. Local repair checks: Node syntax, JSON parsing, and Git whitespace only. Cargo and Chrome were not run.

Pinned appearance remains **BLOCKED**: reproducible captures of the actual upstream revision with viewport, DPR, theme, fonts, and interaction-state metadata, plus an executable raster comparison against the Rust output, are required. The geometry and computed-style assertions above are not visual parity evidence. Parent closure remains with the coordinator. See `docs/closure-evidence/HoverCard-closure-01.json`.
