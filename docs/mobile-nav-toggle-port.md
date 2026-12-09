# MobileNavToggle checkpoint

Reviewed Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `MobileNavToggle.tsx`, the AppShell mobile context, the toggle tests and browser audit, the shared icon defaults, and both catalog templates and their metadata. The checklist remains open.

## Implemented

- **01–02:** The fixed ghost icon-only Button now uses the shared `menu` icon, with custom children taking its place. An omitted label resolves `@astryx.mobileNav.toggle.open` through the existing internationalization provider, falling back to `Open navigation`. An explicit label is not translated; an explicitly empty label still permits a host `aria-label`.
- **06–07:** `MobileNavToggleBasic` (**MobileNavToggle — Basic**) places the `viewColumns` icon and `Open menu` label in a custom title row. `MobileNavToggleShowcase` (**MobileNavToggle**) uses the default hamburger. Both use the AppShell mobile context with a real `MobileNav` dialog, as in the pinned standalone templates. The showcase metadata's `MobileNav`/`Button`/`SideNav` list describes the pattern, not additional toggle props.

## Verification only — existing behavior retained

- **03:** AppShell owns open state and the drawer ID; neither open state nor its change handler is a toggle prop. The native Button reflects `aria-expanded` and `aria-controls`. The context callback runs before the caller click handler.
- **04:** The toggle uses the existing mobile/availability context gates. AppShell disables the automatic navigation context when nav is disabled, absent, or replaced by a caller-owned drawer.
- **05:** Global attributes, `class`, `style`, and the Dioxus `onmounted` ref equivalent are forwarded to Button. Native CSS is used in place of upstream StyleX.
- `tests/mobile_nav_toggle.rs` covers provider gating, shell-owned ARIA, label translation and override precedence, the shared icon lookup, custom content, and host attributes. `tests/mobile_nav_toggle.browser.mjs` exercises both named drawers: glyphs and accessible names, keyboard opening, modal focus, Escape, and focus restoration. Existing `tests/mobile_nav.browser.mjs` covers the real AppShell breakpoint transition. Rust and browser tests were not run in this worktree.

## Closure assignment MobileNavToggle-closure-01 (requirements 01–04)

Re-read the pinned `MobileNavToggle.tsx` and `AppShellMobileContext.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, the current implementation, and
`docs/queue-recovery.md`. The supplied saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` only repairs the Stack Toast
verification target; it contains no MobileNavToggle patch to recover.
Production behavior already exists and was not changed.

- Existing `mobile_nav_toggle` SSR assertions cover ghost/icon-only rendering,
  registered default menu glyph vs. replacement children, translated omitted label,
  explicit label precedence, context gating, and component-owned ARIA attributes.
  The component signature has no style/size variant, `is_open`, or
  `on_open_change` prop (source review, not a compile-fail assertion).
- New `click_toggles_context_before_calling_the_caller_and_updates_owned_aria`
  dispatches two native click events through the Dioxus runtime. It asserts the
  exact callback trace `toggle, caller sees open, toggle, caller sees closed`,
  corresponding `aria-expanded` values, the managed drawer ID, and rejection of
  caller-supplied ARIA state/reference values.
- New `app_shell_gates_explicit_toggle_for_desktop_absent_disabled_and_custom_navigation`
  renders a real AppShell with an explicitly placed toggle, asserting its absence
  on desktop, with no nav, with disabled nav, and with a caller-owned replacement.
  A mobile-enabled positive control proves `has_toggle: false` only hides the
  automatic placement, not an explicit toggle.
- Existing executable browser suites `mobile_nav_toggle` and `mobile_nav` cover
  keyboard activation/AX names and the real 767px-to-768px AppShell transition.
  These are behavioral checks, not screenshot comparisons.

Local checks: direct `rustfmt --edition 2024` on the new test, `node --check` on
both declared browser suites, and `git diff --check`. No Cargo, Chrome, background
service, device check, or spoken-output verification was run. Coordinator must
execute `mobile_nav_toggle_closure`, `mobile_nav_toggle`, and the browser suites.

Pinned appearance comparison remains BLOCKED: reproducible upstream reference
captures and a runnable pixel-comparison fixture are not available for this
assignment. Supply those artifacts (including capture viewport/theme/state and
pinned provenance) before claiming visual parity. No DOM assertion here is offered
as visual evidence.

## Integration repair

The coordinator's focused run passed all six `mobile_nav_toggle` tests and the
AppShell gating closure test, but the click-order test panicked before dispatch:
SSR had not installed Dioxus's platform-event converter. The test now installs a
click-only converter and supplies a typed mouse payload. Unexpected event kinds
fail explicitly; no optional serialization feature, dependency, or production
change is needed. The callback-order and owned-ARIA assertions are unchanged.
This repair was checked with direct rustfmt and `git diff --check`; Cargo and
Chrome were not run, as requested. Runtime confirmation remains coordinator-owned.

## Closure assignment MobileNavToggle-closure-05 (requirements 05–07)

Reviewed `AGENTS.md`, both mobile-nav port notes, recovery notes, and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only the Stack Toast verifier repair).
Fetched and read the toggle, AppShell mobile context, and both standalone template
sources/metadata at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production code and showcase examples already implement these requirements;
neither was changed.

- **05:** Existing `custom_content_and_host_attributes_reach_the_ghost_button`
  checks class, inline style, ID, description and analytics attributes on the
  native button, with replacement children and no fallback SVG. New
  `mounted_ref_and_host_props_reach_the_same_native_button` asserts the mounted
  and click listeners share one element ID, dispatches a typed mount notification,
  checks the caller callback runs exactly once, and checks ID/class/style/title/
  data attributes on the sole native button. This verifies Dioxus's `onmounted`
  ref adapter dispatch, not actual browser element methods or React ref semantics.
- **06:** Existing executable `mobile_nav_toggle` browser suite checks the exact
  Basic heading, custom SVG, accessible name `Open menu`, Enter opening the linked
  modal through context, Home/Settings links, Escape closing, and focus return.
  Added assertions require the exact `viewColumns` path, host label and adjacent
  `Page title` in a one-button custom row.
- **07:** The same suite separately checks the standalone pattern's exact heading,
  default menu path, `Open navigation` AX name, context-driven opening/closing and
  focus restoration. Added row/label assertions apply to it too. Upstream metadata
  lists `MobileNav`, `Button`, `SideNav`; this is pattern metadata, not additional
  MobileNavToggle API and not an assertion of visual equivalence.

Local checks: direct rustfmt on the changed Rust test, `node --check` on the browser
suite, and `git diff --check`. No Cargo, Chrome, service, manual device check or
spoken-output check was run. Coordinator must execute `mobile_nav_toggle_closure`,
`mobile_nav_toggle` Rust and `mobile_nav_toggle` browser suites.

Pinned appearance remains **BLOCKED**: provide reproducible upstream reference
captures for both named examples at the pinned revision, with viewport/theme/state
and capture provenance, plus a runnable output pixel-comparison fixture. No such
reference artifacts are available here; DOM/glyph/AX assertions do not prove visual
parity. No placeholder screenshot or non-comparing visual test was added.

## Still open

- Coordinator run of the focused SSR and browser regressions, including the new caller-order test. Dedicated browser verification of caller click order and native mounted-ref methods remains open; the closure-05 runtime test covers forwarded mount notification dispatch.
- Published visual comparison (including hover/focus, light/dark, and LTR/RTL) and manual screen-reader verification remain open.

## Blocked

- No implementation blocker.
