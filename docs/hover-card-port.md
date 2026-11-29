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
