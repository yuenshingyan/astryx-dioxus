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

## Still open

- Coordinator run of the focused SSR and browser regressions. Dedicated live verification of caller click order and the mounted ref remains open.
- Published visual comparison (including hover/focus, light/dark, and LTR/RTL) and manual screen-reader verification remain open.

## Blocked

- No implementation blocker.
