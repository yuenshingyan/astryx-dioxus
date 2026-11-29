# Hover Card: supplementary previews

Compared with the Meta Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`: `HoverCard.tsx`, `useHoverCard.tsx`, `HoverCard.doc.mjs`, `utils/triggerFocus.ts`, `Layer/useTouchTrigger.ts`, and the five HoverCard template sources and descriptors. The port uses logical CSS anchors, the existing focus and completed-tap predicates, and HoverCard-owned presentation and visibility. It does not change the shared Layer or Popover controllers.

`HoverCard` and `ControlledHoverCard` keep their existing props, including public struct literals. `HoverCardWithOptions` adds alignment, focus/touch policies, enablement, and initial or controlled visibility. The `has_hover_indication` prop accepts an enum or a boolean. `use_hover_card` binds a caller-rendered trigger by DOM ID and renders the surface separately.

- Mouse hover waits 300 ms and departure waits 200 ms by default. `auto` focus tests the current trigger at focus arrival, including a member reached by roving tabindex. Touch waits for a completed tap. `auto` leaves working buttons, links, and other controls alone; `aria-disabled` controls can expose their reason. The next outside tap dismisses a tap-opened card.
- Initial open is uncontrolled unless `is_open` is supplied. Escape from the trigger or card requests closure without changing a controlled value. If the caller closes while focus is inside, the controller restores focus to the trigger. The original controlled component's outside-click request is retained.
- Text (including interpolated numbers and fragments with empty branches) gets a focusable inline span and the optional dashed underline. The wrapper for an element trigger uses `display: contents`; the first element is wired without forwarding a Rust ref. Content stays required and rich; an optional label gives it a named dialog instead of an unnamed group. Use a Popover or Dialog for required controls and workflows.
- Prefer block context. The client renderer extracts the surface from its inert marker and places it after the outermost incompatible ancestor in paragraph, heading, or link contexts, retaining the Dioxus root for events. Reading and tab order can differ. Chromium cannot use a trigger in SVG `foreignObject` as an anchor; position an HTML trigger over the SVG instead.

The showcase includes the initially open Jane Doe avatar card, the direct-hook Alex Morgan profile, the two-term paragraph definition, the Getting Started Guide link summary, and the profile with role and biography. The link uses a local fragment and the examples use existing local primitives and native HTML. The separate controlled example exercises caller-declined dismissal; its close control is for demonstrating focus return, not a recommended preview workflow.

## Remaining verification and boundaries

- **HoverCard:01–07, 09–14:** Rust compilation, the existing browser regression suite, live focus/roving and timed hover checks, touch and pen checks (including disabled reasons and outside tap), RTL placement/alignment, inline portal DOM/reading order, and visual comparison of the named templates were not run. **HoverCard:08** already had the required content and role behavior; the existing SSR check was not rerun.
- **HoverCard:06:** Upstream also routes document-wide Escape to the topmost open layer when neither the trigger nor its content holds focus. Exact parity requires shared Layer dismissal ownership; the port retains the existing scoped Escape contract.
- **HoverCard:09:** Corrective portal rendering targets the client renderer. Although the parser can preserve the inert template in SSR markup, Dioxus 0.7's hydration walk does not traverse `template.content` to bind the card's nodes. Fullstack hydration of this host is not supported by this implementation.

Local checks: rustfmt on changed Rust sources, CSS bundle regeneration/check, JavaScript controller syntax, and Git whitespace. No Cargo builds or browser sessions were run.
