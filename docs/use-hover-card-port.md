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
