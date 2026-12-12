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

## HoverCard-closure-05 follow-up

Reviewed `AGENTS.md`, recovery notes, and the saved implementation at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (the component source is unchanged). Re-fetched `HoverCard.tsx` and `useHoverCard.tsx` from the pinned `476a3153417dbf75c565f7df05b0784e94ddd59e` raw GitHub URLs and byte-compared them with the reviewed reference files; also reviewed the pinned descriptor. All four assigned behaviors already exist; production code was not changed.

- **HoverCard:05:** Existing Rust `renders_caller_owned_visibility_and_preserves_uncontrolled_default` asserts enabled=true and default 300/200ms attributes; `renders_configured_policies_and_controlled_false_overrides_initial_open` asserts enabled=false. Extended browser `hover_card_closure` records `beforetoggle` timestamps after pointerenter/pointerleave and asserts at least 290/190ms elapsed (10ms clock tolerance), then verifies disabled hover and focus stay closed after 400ms. Existing eventual-open/close waits bound completion.
- **HoverCard:06:** Existing Rust tests assert uncontrolled default closed, initial open, controlled true/false, and controlled false overriding initial open. Existing browser `hover_card` asserts Escape emits exactly one close request, leaves the controlled surface open and inside focus unchanged, and caller Close hides it and restores trigger focus. Initial Jane Doe visibility and Escape dismissal verify uncontrolled initial open. No broader document-wide/topmost dismissal claim is made.
- **HoverCard:07:** Added Rust `scalar_and_mixed_triggers_ignore_holes_and_keep_rich_unnamed_content` for string, number, mixed text, absent branches, and null options. Browser `hover_card_closure` verifies inline SPAN, tabindex=0, exact rendered text, focus opening, and a ref-less child component's first DOM element opening while the second element does not.
- **HoverCard:08:** The new test and fixtures preserve nested strong/paragraph rich content, verify unnamed group/no aria-label and named dialog/exact label. Required `content: Element` remains enforced by component props; showcase copy and public API docs retain the supplementary-only guidance. The controlled close button remains only a focus-return test, not a recommended workflow.

Declared executable suites: Rust `hover_card` and `hover_card_closure`; browser `hover_card` and `hover_card_closure`. Locally ran standalone rustfmt on the two changed Rust files, Node syntax checking, evidence JSON parsing, and Git whitespace checking. Cargo, Chrome, and the coordinator's shared checks were not run. No manual device or spoken-output checks were performed. No appearance changes or visual parity claims: the existing pinned-capture/raster-comparison blocker below remains unchanged. Parent closure belongs to the coordinator.

### Showcase compilation repair

The integration checkpoint `fc71fa0f28d34e1f9fcf43f3cccb61132d215449` reported E0277 for a bare integer dynamic child (`{count}`). Changed the number-only showcase trigger and the identical focused Rust fixture to Dioxus text interpolation (`"{count}"`), retaining the integer source value and rendered `42` contract. Existing browser `hover_card_closure` asserts the number trigger's exact text, inline span, tabindex, and focus opening. No component implementation changed. Local repair checks: standalone rustfmt, Node syntax, evidence JSON parsing, and Git whitespace; Cargo and Chrome remain unrun per assignment instructions. Coordinator compilation and suite execution are still required.

### Touch-to-keyboard browser repair

Integration checkpoint `aec64ccf93098d6962bb4698d91d50cfe500233d` passed all six focused Rust tests and browser `hover_card`, then timed out opening `hover-closure-text` through focus. The preceding touch tests leave the controllers' touch-interaction latch set; turning off CDP touch emulation emits no DOM event to reset it. Browser `hover_card_closure` now dispatches Shift keydown/up after ending touch emulation, explicitly resuming keyboard modality before disabled-focus and scalar-trigger assertions. Shift has no default focus-navigation action. All opening, role, rich-content, and first-element assertions remain unchanged; no retries or production changes were added. Local checks: Node syntax, evidence JSON parsing, and Git whitespace. Cargo and Chrome were not run; coordinator browser verification is required.

### Integration repair

The coordinator reported all five focused Rust tests passing, then browser `hover_card` failing its `ltr: below/start` side assertion. That loop changed placement and immediately sampled geometry in the same JavaScript task. It now crosses a rendered frame (two `requestAnimationFrame` callbacks) before its single sample, allowing Chromium's anchor-position fallback state to update after each mutation. All 24 direction/placement/alignment cases and their side/2px alignment assertions remain intact; no assertion retries or production changes were added. This addresses the test's layout synchronization; a coordinator browser rerun is still required to confirm the failure is resolved. Local repair checks: Node syntax, JSON parsing, and Git whitespace only. Cargo and Chrome were not run.

Pinned appearance remains **BLOCKED**: reproducible captures of the actual upstream revision with viewport, DPR, theme, fonts, and interaction-state metadata, plus an executable raster comparison against the Rust output, are required. The geometry and computed-style assertions above are not visual parity evidence. Parent closure remains with the coordinator. See `docs/closure-evidence/HoverCard-closure-01.json`.


## HoverCard-closure-09 follow-up

Reviewed `AGENTS.md`, recovery notes, the saved port notes and controller at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the pinned upstream component,
hook, descriptor, and `HoverCardHookUsage`, `HoverCardInlineTextHoverCard`, and
`HoverCardInteractiveContent` templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e` (downloaded from raw GitHub).
The saved controller is byte-identical to the current controller. Assigned
behaviors already exist; no production component or CSS changes were needed.

- **HoverCard:09:** Extended browser `hover_card` with real Dioxus showcase
  fixtures in block, paragraph, heading, link, and nested paragraph/link/strong
  contexts. Assertions compare the surface parent with its owning block, its
  preceding incompatible ancestor (or trigger for block context), and absence
  of any remaining incompatible ancestor. Focus opens and Escape closes each
  moved surface, verifying the retained controller connection. Existing completed
  CDP touch taps assert auto-disabled link disclosure and outside-tap dismissal;
  browser `hover_card_closure` also checks outside dismissal of a tap-opened
  disabled button. Block context remains preferred. SVG `foreignObject` remains
  an explicitly unsupported Chromium CSS-anchor context, not a parity claim or
  a request to make SVG anchors work. Client hosting only: the hydration caveat
  above remains unchanged.
- **HoverCard:10:** Extended browser `hover_card` checks the direct-hook Alex
  Morgan profile's exact name, role/biography text, below/center render props,
  initial `aria-controls` association, Escape clearing expanded/controls, and
  focus reopening with the same surface ID association.
- **HoverCard:11:** Extended browser `hover_card` asserts the exact intact
  glossary paragraph and both focus trap/modal dialog triggers: tabindex zero,
  dashed decoration, focus opening, above placement, matching title/summary,
  corrective parent, and Escape closing.
- **HoverCard:12:** Extended browser `hover_card` asserts exact link-preview
  title, summary and URL, and zero interactive descendants in the preview.
  Existing tap checks preserve the working link's own activation and only
  reveal the preview when aria-disabled. This is supplementary content, not a
  license to put required workflows inside HoverCard.

Declared executable suites: Rust `hover_card` and `hover_card_closure`; browser
`hover_card` and `hover_card_closure`. Local checks: standalone rustfmt of the
showcase file, Node syntax, evidence JSON parsing, and Git whitespace. Cargo,
Chrome, and shared suites were not run, per assignment; coordinator execution
is required. No manual device checks or spoken-output checks were performed.

Pinned appearance is **BLOCKED**: actual upstream captures at the pinned revision
with viewport, DPR, theme, fonts, and interaction-state metadata, and an executable
raster comparison against corresponding Rust captures are still required. These
DOM/behavior assertions do not demonstrate visual parity. No reference captures
were fabricated. Parent closure remains with the coordinator.

## HoverCard-closure-13 follow-up

Reviewed `AGENTS.md`, recovery notes, and the saved showcase, component and port
notes at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. Re-fetched the pinned
HoverCard component, hook, descriptor, and both assigned template sources and
descriptors from `meta/astryx` revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The assigned content and initial-open
behavior already exist; no production or showcase changes were made.

- **HoverCard:13:** Browser `hover_card` now asserts the Profile Preview button's
  exact `@janedoe` label, initially closed state, pointer opening, below placement,
  one avatar, exact Jane Doe name, Design Systems Engineer role, full biography,
  and March 2024 text. Pointer departure closes it; focus reopens it and Escape
  closes it. Previously the profile assertion only matched a biography prefix.
- **HoverCard:14:** Browser `hover_card` already waits for the Showcase to be open
  before focus/hover, then exercises Escape and pointer reopening/retention/exit.
  Added assertions for BUTTON, exact trigger label, above placement, one avatar,
  Jane Doe heading, Software Engineer role, and complete biography. Existing
  direct-hook assertions exercise initial open, Alex Morgan content, below/center
  overrides, Escape and focus reopening, and matching ARIA ID association.

Source comparison is not appearance verification. The pinned Profile Preview
TSX uses an `@janedoe` heading and calendar icon, while its descriptor requests
name/role/bio; the current port provides Jane Doe and a role but no calendar icon.
The Showcase descriptor requests initial open although its TSX omits that prop;
this port implements the descriptor's initially open preview. These are recorded
reference differences, not claims of faithful visual parity.

Pinned appearance remains **BLOCKED**: provide reproducible actual upstream
captures for both recipes at the pinned revision, recording viewport, DPR, theme,
fonts and interaction state, and an executable raster comparison against matching
Rust captures. No reference screenshots or substitute DOM-based parity claims
were created. Parent closure remains with the coordinator.

Declared existing executable suites: Rust `hover_card`, `hover_card_closure`;
browser `hover_card`, `hover_card_closure`. Local checks: Node syntax, evidence
JSON parsing, Git whitespace. Cargo, Chrome and shared suites were not run, per
assignment; coordinator execution is required. No manual device or spoken-output
checks were performed.
