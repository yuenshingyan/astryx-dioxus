# SideNavItem port status

## Current recovery — acceptance incomplete

The source-owned collapsed-rail flyout is now implemented inline with
`SideNavItem`, matching the pinned file's ownership rather than introducing a
separate submenu module. It reuses the existing Popover and hover controller,
resets rail collapse and nesting depth for its children, dismisses on selection,
and disconnects owned listeners when the rail expands. The approved shared
change opts this consumer into `clickGuardMs: 0`; all other consumers retain the
existing 500ms/keyboard confirmation behavior.

The existing disclosure enum is now re-exported for configured callers. Inline
children use the pinned grid-track/overflow transition and reduced-motion rules,
remain mounted and become inert while closed. The tests retain focus-order and
hidden-descendant guarantees, asserting `aria-hidden` and settled zero geometry
instead of the previous immediate HTML `hidden` implementation. Default item
size is medium independently of the row-control size context. Both named nav
fragments now follow the original JSX; the metadata's additional nested state
remains visible as a separate nested gallery instead of altering the original
Showcase fragment.

Focused SSR and compiled native interaction checks pass, including configured
uncontrolled notifications, controlled requests, action sizes/order, LTR/RTL
nesting, actual hover-click dismissal, keyboard focus return and old-node
listener cleanup. Deterministic hover checks retain150/200ms and default500ms
boundaries while covering the opt-in0 path and disposal. The existing
TopNavMegaMenu native regression also passes.

The initial zero-RGBA appearance assertion failed on two selected-row corner
pixels, including when comparing the independent source with itself, without
any Rust markup. Complete selected-row computed styles match. Failed frames,
caller-isolation/compositor controls and the strict source-self failure remain
preserved and are not relabeled as successful. The complete pinned reset was
added to the lowering when its omission was found; both raw template inputs
remain unchanged.

The user explicitly approved a bounded raster allowance: at most two pixels on
the selected row's rounded edge, at most seven levels per RGB channel, and
identical alpha. Every other pixel remains exact. Negative controls reject a
third corner pixel, an eighth RGB level, any alpha change and differences away
from the rounded edge. No mask, artwork hiding or capture-budget increase is
used. All twelve complete Basic/Showcase light/dark rest/hover/focus frames now
pass this amended gate. Retaining the complete frame DOM across states removes
remount-driven raster changes; actual input captures use stable, hit-testable
controls after native animations settle. No assertions or cases were removed.

All eight canonical details stay open until exact-head publication and its
required hashed acceptance receipt; the integrated inventory remains223/261.
Focused native/Rust checks pass, including the existing navigation regressions.
Full CI/publication is pending. This is bounded offline-source appearance proof,
not independent original React execution. Cross-engine, physical device/AT
speech, hydration and full SideNav/Layer family gates remain unverified. No
inventory credit is claimed before acceptance.

## Historical checkpoint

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
