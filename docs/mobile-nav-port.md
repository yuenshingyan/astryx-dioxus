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

## Closure assignment MobileNav-closure-05 (requirements 05–08)

Read `AGENTS.md`, both component notes, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only;
no MobileNav work to recover). Re-read pinned `MobileNav.tsx`,
`MobileNavToggle.tsx`, `AppShellMobileContext.tsx`, `Layer/holdEntranceInput.ts`,
and `MobileNavBasicMobileNav.tsx` plus its metadata at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production code implements
the assigned behavior; production, examples, and styles were not changed.

- **05:** Existing `mobile_nav` browser checks Escape, close-button and physical
  backdrop dismissal, each followed by native closure and focus on the opener.
  Extended `mobile_nav_controller` asserts backdrop requests exactly once, does
  not close until caller state changes, and restores focus only after close.
  A press originating inside content does not dismiss. Existing cancel cases
  also assert caller-declined requests, native restoration, reopen, detached
  opener and teardown behavior.
- **06:** Extended `mobile_nav_controller` executes the production JS with a fake
  animation promise and clock. For completion, cancellation and the 550ms cap it
  asserts pointer down/move/click suppression, continued suppression of the same
  drag and its release after settling, then a live new backdrop press. Close and
  teardown also remove the hold and timer. Fine-primary-pointer and no-animation
  controls install no hold. A detail-zero activation is not prevented; cancel
  remains active. These are event-contract tests, not spoken-output evidence.
  Existing `mobile_nav` browser uses real emulated touch/drag, keyboard Enter,
  pointer-independent `.click()`, and reduced motion with actual hit testing.
- **07:** Existing `shell_owns_expanded_state_and_control_reference` and
  `mobile_context_supplies_open_state_and_drawer_id_when_omitted` cover context
  state/IDs. Source review confirms the toggle accepts no `is_open` or
  `on_open_change` prop. Existing `mobile_nav` browser exercises actual AppShell
  at 767/768px; added assertions require a non-dialog desktop SideNav and retain
  that same node on resize to 1024px. Existing toggle closure runtime tests cover
  context callback ordering and gating.
- **08:** Extended `mobile_nav` browser asserts the Basic Drawer menu button's
  native tag, accessible label, linked dialog, popup semantics, menu path and
  expanded-state changes; exact Main/Settings titles, all five ordered link
  labels, local-link adaptations and selected Dashboard. Existing heading
  assertion checks `MobileNav — Basic Drawer`. This verifies the recipe, not
  pinned appearance.

Local checks passed: `node tests/mobile_nav_controller.mjs`, `node --check` for
both changed JS suites, and `git diff --check`. Cargo and Chrome were deliberately
not run; Rust `mobile_nav`, `mobile_nav_toggle`, `mobile_nav_toggle_closure` and
browser `mobile_nav` execution remain coordinator-owned. No background service,
manual device or spoken-output checks were performed.

Pinned Basic Drawer appearance remains **BLOCKED**: supply reproducible upstream
reference captures at the pinned revision (viewport, theme, direction, open/closed
state, fonts and capture provenance), plus a runnable pixel-output comparison
fixture. No reference captures were available here, and no DOM assertion or
placeholder non-comparing visual test is presented as visual parity evidence.

## Closure assignment MobileNav-closure-09 (requirements 09–11)

Reviewed project instructions, both port notes, recovery notes and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only).
Fetched and read pinned `MobileNav.tsx` and all three assigned standalone template
sources plus `.doc.mjs` metadata at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production code and examples implement the assigned behavior; neither
production nor styles nor examples changed.

- **09:** Existing `mobile_nav` browser checks compare animated initial/finished
  coordinates for a right-side entrance in LTR and settled right/left edges in
  LTR/RTL. Added checks require explicit end placement, `Open from Right`, the
  `Settings` heading, exact General/Team section recipe and two item icons.
- **10:** Extended the same executable browser suite with `assertMenuTrigger`
  assertions for native button, accessible label, dialog reference, ghost and
  icon-only state, and exact menu path. `assertRecipe` compares Navigation title,
  both ordered sections and all five item labels, zero item icons, and the local
  link adaptation. Selected Dashboard and expanded state are asserted too.
- **11:** `assertRecipe` compares absent title, Main section, Dashboard/Projects
  and two item icons. Explicit checks require no h2 and a header containing only
  the close button, while dialog and nav retain their Navigation names. Existing
  Escape and focus restoration checks remain. Existing Rust `mobile_nav` test
  `mobile_context_supplies_open_state_and_drawer_id_when_omitted` also checks no
  h2 and fallback names.

Local checks: `node --check tests/mobile_nav.browser.mjs`, JSON parsing of the
closure evidence, and `git diff --check`. Cargo, Chrome, background services,
manual device checks and spoken-output checks were not run. Coordinator must
execute declared Rust `mobile_nav` and browser `mobile_nav` suites.

Pinned appearance for all three examples remains **BLOCKED**: supply reproducible
upstream reference captures at the pinned revision (viewport, theme, direction,
open/closed state, fonts and provenance), plus a runnable pixel-output comparison
fixture. No reference captures are available here; DOM, icon and geometry checks
are not visual parity evidence. No placeholder capture or non-comparing visual
test was added. Parent closure remains coordinator-owned.

## Open verification and limits

- Rust/SSR and browser suites were not run in the assignment worktree. The checklist remains open. Device/browser verification (especially iOS touch and focus behavior), manual assistive technology, and visual comparison with the published examples remain open.
- No in-scope implementation blocker. The port does not claim upstream shared layer dismissal ordering, Tab wrapping, scroll lock, or a deferred native close/exit slide. The entry shield is local to this native dialog rather than a shared top-layer input runtime.
