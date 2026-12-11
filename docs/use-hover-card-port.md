# useHoverCard port

Source: `packages/core/src/HoverCard/useHoverCard.tsx` and `useHoverCard.doc.mjs` at Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`, plus the shared focus/touch policies and the `HoverCardHookUsage` template. This hook stays under HoverCard, its upstream owner.

## Implementation changes

- **08:** `show()` and `hide()` bypass intent delays and cancel pending hover work. Neither overrides a controlled `is_open`. `use_hover_card_with_events` accepts separate `on_show` and `on_hide` handlers for actual browser popover transitions (including initial open and caller-driven changes). The existing `on_open_change` still handles controlled dismissal requests; these are not visibility notifications.
- **09:** Bind the combined `r#ref()` (the existing `trigger_id`) or attach `position_ref()` and `interaction_ref()` to separate element IDs. For a caller-authored anchor, bind only `interaction_ref()` and apply `anchor_id` as a CSS `anchor-name`. The split binding inherits direction from the positioning element rather than the unrelated interaction element.
- **10–11:** Compose `described_by()` into the trigger's ID list. `render_hover_card_with_props` supplies typed placement/alignment overrides plus optional class and inline styling on the themed surface. It has no `positioning` opt-out. The original single-argument render method remains available.
- **12:** The showcase keeps the named direct-hook profile and now includes a split-anchor entity summary and a manually anchored link preview. These are supplementary; use Tooltip for simple text hints and Popover or Dialog for required actions.

## Verification only — checklist stays open

- **01–07 and existing portions of 10–12:** Placement/alignment, inherited RTL, delay defaults, focus/touch modes, enablement, initial and controlled visibility, dialog/group semantics, and card-entry intent handling already existed. The existing HoverCard suites cover presentation defaults, geometry, touch auto and controlled dismissal. The added hook SSR tests cover description ID composition, roles, split bindings, custom markup and render props. The added browser regression exercises split and manual anchor geometry, roving focus, focus transfer and delayed exit, immediate commands and cancellation, and notifications for uncontrolled and controlled transitions.
- Manual/visual checks remain open: profile/entity/link visuals against upstream, spoken description and reading order with assistive technology, real-device touch/pen, and placement across browser engines.

## Blocked parity outside this hook assignment

Document-wide topmost Escape still needs common dismissal coordination in `src/layer/mod.rs` and `src/layer/use_layer.rs`, with participation from `src/dialog/dialog.js`, `src/popover/popover.js`, and `src/popover/use_popover.js`. The existing scoped Escape and corrective-host limitations are documented in [Hover Card](hover-card-port.md). These do not block the listed hook API changes.

Local verification: rustfmt on changed Rust files, Node syntax checking, and Git whitespace checking. Rust compilation, SSR and browser tests, shared lint/checks and asset verification were left to the coordinator.

## useHoverCard-closure-01 follow-up

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, both HoverCard port notes, and
saved hook/controller sources at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`.
The saved Rust hook and JavaScript controller are byte-identical to the current
implementation. Re-fetched and reviewed `useHoverCard.tsx` and its descriptor
from `meta/astryx` revision `476a3153417dbf75c565f7df05b0784e94ddd59e`.
All four assigned behaviors already exist; no production implementation or CSS
changes were made.

- **01–02:** Rust `use_hover_card_closure` asserts above/center defaults and
  all 12 placement/alignment pairs using hook options without render overrides.
  Browser `use_hover_card_closure` compares actual direct-hook card/anchor
  bounding rectangles for all 24 placement/alignment/direction cases: correct
  side, start/end edge or center within 2px. Direction comes from an enclosing
  element, not a `dir` attribute on the trigger. Two animation frames separate
  each policy mutation from its geometry sample, following the existing
  HoverCard browser regression's layout synchronization.
- **03:** Rust asserts 300/200 defaults and 650/400 custom delays. A direct-hook
  showcase probe supplies both settings. Browser tests assert early closed/open
  retention and record `beforetoggle` timestamps relative to pointer entry/exit;
  transitions must wait at least the configured delay minus 10ms clock tolerance.
  Existing eventual-state waits also bound completion.
- **04:** Rust asserts auto/always/never options. Browser checks direct focus on
  a tabindex=-1 trigger, descendant focus rejected by auto at tabindex=-1,
  ArrowRight promotion to tabindex=0 enabling descendant focus, live demotion
  disabling it, always opening for direct/descendant focus, and never opening
  for either. Existing `use_hover_card` browser coverage additionally verifies
  focus opening on a native link and focus transfer into the card.

Declared suites: Rust `use_hover_card`, `use_hover_card_closure`; browser
`use_hover_card`, `use_hover_card_closure`. Locally ran standalone rustfmt,
Node syntax checking, JSON parsing, and Git whitespace checking. Cargo, Chrome,
and shared checks were not run, as instructed; coordinator execution is required.
No manual device checks or spoken-output checks were performed. Parent closure
remains with the coordinator.

## useHoverCard-closure-05 follow-up

Reviewed `AGENTS.md`, both port notes, recovery notes, the saved hook/controller
at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and freshly downloaded upstream
`useHoverCard.tsx` and descriptor at the pinned revision. The saved and current
hook/controller have no diff. Requirements 05–08 already exist; no production
implementation or CSS was changed.

- **05:** Extended the direct-hook policy probe with caller-controlled touch
  options. Browser `use_hover_card_closure` completes CDP taps, checks native click
  delivery, auto action suppression, auto non-action and aria-disabled disclosure,
  tap action disclosure, and none suppression even for aria-disabled controls.
- **06:** The probe now toggles enablement. The same browser suite asserts hover
  and focus stay closed for 750ms while disabled and focus opens after re-enabling.
  Existing default/custom-delay tests exercise enabled hover and focus.
- **07:** Rust `hook_controlled_visibility_overrides_initial_visibility` checks
  all six controlled/initial combinations and controlled-marker presence. Browser
  `use_hover_card` already exercises uncontrolled focus/exit and force-hidden
  rejection of show/focus/hover. Extended its force-open test to assert hover
  departure cannot close the surface or duplicate visibility notifications.
- **08:** Existing `use_hover_card` checks exact shown/hidden counts for repeated
  commands, focus transitions and controlled updates, and pending-show cancellation.
  Added direct-hook `beforetoggle` timing comparisons: commands must complete in
  less than 350ms despite configured 650/400ms intent delays.

Declared executable suites: Rust `use_hover_card`, `use_hover_card_closure`;
 browser `use_hover_card`, `use_hover_card_closure`, and existing `hover_card`
(initial-open direct hook). Local checks: standalone rustfmt, both changed Node
suite syntax checks, evidence JSON parsing, and Git whitespace. Cargo, Chrome,
Rust/browser suite execution and shared checks were not run, as instructed;
coordinator execution remains required. No manual device or spoken-output checks.
Parent closure belongs to the coordinator. Evidence is recorded in
`docs/closure-evidence/useHoverCard-closure-05.json`.

### Integration repair: preserve the CSS anchor

Checkpoint `25b01c08f703eeea5b430fdfd8bed3fde4e4384d` passed the focused
Rust suites and browser `hover_card`/`use_hover_card`, then failed
`use_hover_card_closure` at `ltr above/start: 0 not within 2px of 500`.
The non-action touch fixture replaced the trigger's entire `style.cssText`,
erasing the controller-owned `anchor-name` before the geometry comparisons.
It now assigns only width/height, preserving unrelated inline properties.
The suite records the original anchor name and asserts it remains unchanged
after the touch fixtures. All 24 geometry comparisons remain intact; no
production changes, retries, or relaxed tolerances were introduced.
Local repair checks: Node syntax, evidence JSON parsing, and Git whitespace.
Cargo and Chrome were not run; coordinator browser verification is required.

These behavioral/geometry assertions do not prove pinned appearance. Pinned
appearance remains **BLOCKED** pending reproducible actual upstream captures
at the pinned revision with viewport, DPR, theme, font and interaction-state
metadata, plus an executable raster comparison against corresponding Rust
captures. No visual parity is claimed by this behavioral assignment.

## useHoverCard-closure-09 follow-up

Reviewed `AGENTS.md`, recovery notes, both port notes, and the saved hook/controller
at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. `git diff` against that saved result
shows no changes under `src/hover_card/`. Downloaded and read upstream
`useHoverCard.tsx` and `useHoverCard.doc.mjs` from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. All four assigned behaviors already
exist; no production or CSS changes were made.

- **09:** Existing split-ref and manual-anchor browser rectangle comparisons
  remain intact. Added a combined profile binding assertion comparing its
  trigger's `anchor-name` with the surface's `position-anchor`; native focus
  reveals that same surface. Existing split positioning-only hover stays closed.
- **10:** Rust now explicitly rejects `aria-label` on the unnamed group. Browser
  assertions check named profile dialog and unnamed entity/link groups, exact
  labels or label absence, and existing composed description ID lists.
- **11:** Rust `render_props_keep_the_owned_anchor_and_render_rich_children`
  constructs the complete typed render props (no positioning opt-out), checks
  below/end overrides, class and rich article children, and asserts the owned
  anchor declaration follows a conflicting caller declaration. Existing browser
  comparisons verify actual split and manual placement/alignment geometry.
- **12:** Browser `use_hover_card` now checks exact profile, entity and link rich
  content, absence of workflow controls in the link preview, and pointer transfer
  into the card and back to the trigger retaining visibility beyond hide delay
  without duplicate shown events. Existing focus transfer and delayed departure
  assertions remain. Simple text hints belong in Tooltip/useTooltip; these
  previews remain supplementary rather than required workflows.

Declared executable suites: Rust `use_hover_card`, `use_hover_card_closure`;
browser `use_hover_card`, `use_hover_card_closure`. Local checks: standalone
rustfmt of the changed Rust test, Node syntax, evidence JSON parsing and Git
whitespace. Cargo, Chrome and shared suites were not run, per assignment;
coordinator execution is required. No manual device or spoken-output checks.
Parent closure stays with the coordinator. Evidence is in
`docs/closure-evidence/useHoverCard-closure-09.json`.

Pinned appearance remains **BLOCKED** on actual upstream reference captures
with viewport, DPR, theme, fonts and interaction-state metadata and an executable
raster comparison against matching Rust captures. No DOM or geometry assertion
is offered as visual parity evidence.
