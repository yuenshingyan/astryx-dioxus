# MobileNav checkpoint

Source: [Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/MobileNav/` (component, family docs, toggle and touch tests), `Layer/holdEntranceInput.ts` and `Layer/inputHold.ts`, and the four `packages/cli/assets/templates/blocks/components/MobileNav/` templates.

## Implemented

- **01–02:** `Auto` resolves before native `showModal()` using the focused trigger, with a matching `aria-controls` fallback and inline-end as the no-trigger default. Placement is logical in RTL. Width is a caller-supplied pixel value (default 320), capped at 85vw so the backdrop remains reachable on narrow screens.
- **04:** `header_text` is the plain-heading adapter; it also names the dialog and navigation landmark unless `label` is supplied. The existing `header: Element` path overrides the plain heading and can contain arbitrary content. Omitting both leaves only the named close button. Drawer children remain required and unrestricted.
- **06:** The drawer slides in using the theme's duration and easing. On a coarse primary pointer a transparent shield blocks tap and drag hit testing while the entry animates. A press started on the shield cannot activate content after the slide ends. Keyboard and pointer-independent activation stay available. Animation completion, cancellation, the 550 ms safety cap, close, or teardown releases the hold. With reduced motion there is no slide or hold.
- **08–11:** `examples/showcase/mobile_nav.rs` contains Basic Drawer, End Side Drawer, MobileNav, and Without Title previews. The sectioned examples use local links.

## Verification only (existing behavior)

- **03, 05, 07:** Explicit standalone control and AppShell context state, backdrop/Escape/close requests, focus restoration after the native dialog closes, and AppShell's context-only toggle with a persistent desktop SideNav were already implemented. The new browser cases exercise the production AppShell at 767px and 768px as well as standalone drawers.
- `tests/mobile_nav.rs` covers names, heading vs. custom/omitted headers, arbitrary children and width, and controlled vs. contextual state. `tests/mobile_nav.browser.mjs` covers names in the accessibility tree, resolved edges and slide direction, the width cap, examples, dismissal and focus return, coarse touch and drag, keyboard and pointer-independent clicks, reduced motion, and the AppShell breakpoint. The existing Node controller test covers controlled cancel, focus restoration, reopen and teardown.

## Closure assignment MobileNav-closure-01 (requirements 01–04)

Reviewed `AGENTS.md`, both mobile-nav port notes, `docs/queue-recovery.md`, and
saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a Stack Toast verifier
repair, not a MobileNav patch). Fetched and read `MobileNav.tsx` and
`AppShellMobileContext.tsx` at the pinned revision above. Existing production
behavior implements these requirements; no production code or styles changed.

- **01:** Extended executable `mobile_nav_controller` with LTR/RTL × focused/
  aria-controls fallback × left/midpoint/right trigger cases. It asserts the
  resolved side **at showModal**, midpoint/no-trigger inline-end fallback,
  focused-trigger recomputation on reopen, and explicit-side bypass. Extended
  executable `mobile_nav` browser suite with physical-edge comparisons for both
  explicit sides in both directions. Existing cases cover auto placement.
- **02:** Existing `plain_title_names_dialog_and_navigation_by_default` asserts
  320px; `custom_header_overrides_text_without_overriding_explicit_label` asserts
  537px. New `explicit_start_custom_logo_search_and_section_children_are_preserved`
  asserts 413px. The browser matrix compares measured panel width with
  `min(requestedWidth, 0.85 * viewportWidth)` for 217/413/537px at 1000/360px.
  These are geometry comparisons, not visual parity evidence.
- **03:** New `explicit_standalone_open_state_does_not_require_app_shell` asserts
  both explicit open states without a provider. Existing
  `mobile_context_supplies_open_state_and_drawer_id_when_omitted` asserts context
  state/ID and explicit-state precedence. Existing browser cases open/close the
  actual AppShell drawer and standalone controlled examples; Node assertions
  verify a cancel request cannot close until the caller changes state.
- **04:** New `explicit_start_custom_logo_search_and_section_children_are_preserved`
  checks logo/search custom header, suppression of header text, SideNavSection/
  SideNavItem link content, and arbitrary article children. Existing tests assert
  plain h2 naming, custom-header precedence, omitted h2 and fallback names; the
  browser suite checks sectioned and omitted-title examples.

Local checks passed: `node tests/mobile_nav_controller.mjs`, `node --check` for
`mobile_nav.browser.mjs` and `mobile_nav_controller.mjs`, direct
`rustfmt --edition 2024 tests/mobile_nav.rs`, and `git diff --check`.
Cargo, Chrome, background services, manual devices, and spoken-output checks were
not run. Coordinator must execute Rust `mobile_nav` and browser `mobile_nav`.

Pinned appearance remains **BLOCKED**: reproducible upstream MobileNav reference
captures at the pinned revision (with viewport, theme, direction, state, and
capture provenance) and a runnable output pixel-comparison fixture are missing.
Supply those prerequisites before claiming pinned visual parity. No DOM or width
assertion is offered as proof of appearance, and no placeholder capture was added.

## Open verification and limits

- Rust/SSR and browser suites were not run in the assignment worktree. The checklist remains open. Device/browser verification (especially iOS touch and focus behavior), manual assistive technology, and visual comparison with the published examples remain open.
- No in-scope implementation blocker. The port does not claim upstream shared layer dismissal ordering, Tab wrapping, scroll lock, or a deferred native close/exit slide. The entry shield is local to this native dialog rather than a shared top-layer input runtime.
