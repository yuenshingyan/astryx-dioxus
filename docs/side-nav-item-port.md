# SideNavItem checkpoint

## SideNavItem-closure-01 verification follow-up

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the commit itself only adjusts Stack Toast verification), `docs/queue-recovery.md`,
and the pinned `SideNavItem.tsx` and `SideNavItem.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The saved SideNavItem checkpoint
below is still applicable. No production behavior was changed in this follow-up.

Added `tests/side_nav_item_closure.rs` assertions for omitted enabled/unselected/md
state, every explicit size with provider inheritance, filled-icon selection and
outline fallback, and initially expanded boolean disclosure with matching
`aria-controls`/group ID and mounted, non-hidden, non-inert children. The existing
`side_nav_item.browser` suite now compares both nesting increments and the label
offset against the resolved `--spacing-6` token in LTR and RTL, rather than merely
checking equal positive increments. These are geometry assertions, not visual
parity evidence.

Local checks: standalone rustfmt on the new Rust suite, `node --check` on the
browser suite, and `git diff --check`. Cargo and Chrome were not run, as requested;
all runtime assertions remain for coordinator execution. The evidence manifest
is `docs/closure-evidence/SideNavItem-closure-01.json`.

**BLOCKED:** Requirement 03's configured uncontrolled API still needs the
coordinator's public `SideNavItemCollapsible` re-export through `src/side_nav/mod.rs`
and `src/lib.rs`, then a configured-default/notification integration test.
Requirement 04's flyout still needs the submenu owner's compiling module before
integration. Pinned appearance remains unverified: reproducible reference captures
of the pinned upstream states and an executable output-comparison test are needed;
DOM/geometry checks do not satisfy that prerequisite. No manual device or spoken
output checks are claimed. Parent closure remains with the coordinator.

Sources: [`SideNavItem.tsx`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/SideNav/SideNavItem.tsx), `SideNavItem.doc.mjs`, `SideNav.test.tsx`, `NavItem/navItemStyles.stylex.ts`, and the `SideNavItemBasic` and `SideNavItemShowcase` templates and metadata at the same revision. Saved navigation work in `d66b5ada` supplied the depth context, inline disclosure, and row-action pattern. The earlier `4647898d` submenu was reviewed but not imported.

## Verification only

- **01–02:** Retained existing small/medium/large and shared size resolution, default enabled and unselected state, outline/selected icons, current-page markup, native and provider/custom links, and click callbacks. `render_link` is the Rust equivalent of `as`; disabled destinations still render focusable, inert-to-activation buttons.

## Implemented, awaiting focused verification

- **03–04 (expanded rail):** Omitted/false `collapsible` keeps nested items visible with no toggle, following the pinned API docs and checklist. The pinned React implementation also toggles on omission; this port deliberately follows the documented default. `true` starts expanded and manages state internally. `SideNavItemCollapsible` models configured uncontrolled (`default_is_collapsed`, optional callback) and controlled (`is_collapsed` and change request) modes. The existing public `SideNavControlledCollapsible` binding converts to the latter. Groups stay mounted while inline disclosure is closed, but are hidden and inert. Rows fill the rail, with one logical `--spacing-6` content-indent step per level. This checkpoint uses immediate show/hide, not the source's grid-track transition.
- **05–06:** `end_content` stays inside the primary control and must be passive. `actions` appear after any separate toggle and before the children, keep their own names and behavior, and inherit the toggle's small control size unless explicitly sized. Actions are not rendered on a collapsed rail. A primary with a link or click callback and a separate toggle can activate either independently.
- **07–08:** The showcase includes “SideNavItem — Basic” and “Side Nav Item” (template name `SideNavItem`), with pinned template icons and local fragment links. The showcase template JSX is flat; the nested Recent link covers the nested state promised by its metadata. A separate fixture demonstrates disclosure and actions.

`tests/side_nav_item.rs` covers selected and outline icons, renderer precedence, default states and sizes, non-disclosable children, and a linked parent with a separate toggle and independently named action before the inert group. `tests/side_nav_item.browser.mjs` covers the named examples, accessibility-tree names, actual keyboard activation and Tab order, independent controlled requests, uncontrolled toggles, rail action visibility and state retention, action size overrides, and two levels of full-width LTR/RTL geometry. Focused Rust and browser tests were not run; the coordinator also regenerates `assets/astryx.css`. Formatting, browser-script syntax, and diff whitespace checks were run locally.

## Blocked and manual follow-up

- **04 (collapsed-rail flyout):** Waiting for the owner's compiling `src/side_nav/side_nav_submenu.rs`; no submenu import or substitute implementation. The existing icon-only primary remains, but nested children are not reachable via a collapsed-rail flyout yet.
- The coordinator needs to re-export `SideNavItemCollapsible` through `src/side_nav/mod.rs` and **`src/lib.rs`** (outside this assignment). Until then, external callers can use the boolean or controlled-binding conversions but cannot name the configured uncontrolled variant. Add an integration case for `default_is_collapsed: true` and its notification after that export.
- Manual screen-reader disclosure and current-page announcements, visual comparison with both upstream examples (including focus rings and forced colors), and touch/pen checks remain open. Flyout focus, placement and dismissal also remain open until the submenu is integrated. The checklist stays open.
