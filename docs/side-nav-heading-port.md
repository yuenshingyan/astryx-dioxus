# SideNavHeading checkpoint

`src/side_nav/side_nav_heading.rs` preserves the expanded static heading, whole-heading link, and independent links. The checklist remains open.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `SideNavHeading.tsx`, `SideNavHeading.doc.mjs`, `SideNavHeading.spec.md`, `NavHeadingMenu.tsx`, and `SideNavHeadingShowcase`.

At the initial checkpoint, all five standard Rust checks passed, as did the Link and showcase navigation regressions. Chrome verified the then-current linked rows and separate trailing focus (DOM/focus), a link name (AX), and minimum height (geometry). Those results do not establish paint, raster parity, or spoken output.

The focused SSR follow-up verifies the expanded header composition, the source's identity title (not a document-outline heading), independent native destinations, the named icon link, renderer precedence and blocked destinations, and a sibling trailing action. Empty destinations no longer create a link or split a whole-row link; nonempty values still go to the shared destination policy. The leading artwork slot is for noninteractive content.

## Implemented for SideNavHeading:02, :03, and :05

- The optional `menu` slot accepts rows, not a second menu wrapper. The heading uses the shared non-dialog Popover and one named NavHeadingMenu. The native chevron button also covers the passive row area; linked text, the linked icon, and end content remain separate pointer and keyboard targets. The popup opens below the row, with a close button outside the menu. Click or Enter focuses the menu container; Arrow Down enters its rows. Escape and outside dismissal are handled by Popover.
- End content sits between the text and chevron and uses the SideNav rail's `data-collapsed="true"` marker to hide. The menu examples demonstrate a badge and a compact action.
- The named “Side Nav Heading” showcase uses two real `SideNav` header slots, the pinned 20px SVG path, and HStack's six-step gap. The second heading adds Acme Corp and Production, in the pinned order.

## Verification only

- `tests/side_nav_heading.rs` adds checks for one named menu, no dialog or modal semantics, menu/links and end-slot order, and an empty menu's whole-link fallback.
- `tests/side_nav_heading.browser.mjs` retains the non-menu AX and keyboard checks and adds the named template composition, native pointer hits on passive text, links and the end action, keyboard menu entry and Escape/focus return, and end-slot geometry and tab order under the collapse marker. It sets that marker on the DOM fixture because this base has only expanded SideNav. Run the actual collapse/expand interaction after integrating the saved SideNav rail implementation.
- The coordinator's integration check passed all seven focused SideNavHeading SSR tests, but the browser run timed out after the menu-only popup's close click. The follow-up samples pointer coordinates after layout, checks the actual hit target, and keeps the viewport fixed between opening and clicking Close or clicking outside. It also checks the closed trigger's `aria-expanded` state. The repaired test has not been run; the coordinator owns browser and Rust runs and regeneration of `assets/astryx.css`.
- Source-comparative layout, RTL, focus and paint, raster parity, touch behavior, and manual screen-reader speech remain open.

## Blocked parity

- Shared hover preview/delay and hand-off require work in `src/hooks/use_menu_hover.js`; the existing runtime is coupled to a single trigger and shows no shared hand-off or focus transfer. Menu-item slide/press and host dismissal require work in `src/nav_menu/nav_heading_menu.js` and `src/nav_menu/nav_heading_menu.rs`. Neither runtime was duplicated here.
- The shared focus policy in `src/popover/popover.js` needs a first-menu-item targeting contract; this port focuses the named menu container. The pinned overlapping popup treatment, translated menu messages, and collapsed icon-only menu remain unverified or unported. The CSS hiding contract uses the marker already present in saved SideNav work, not a new collapse implementation.
