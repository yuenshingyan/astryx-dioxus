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
- The earlier integration check passed seven SSR tests, but its browser run timed out after the menu-only popup's close click. The saved repair samples actual hit targets after layout and keeps the viewport fixed when clicking Close or outside the open popup.
- Closure 02 uses the integrated SideNav collapse state: the browser test clicks the built-in collapse/expand buttons for both showcase fixtures instead of injecting a marker. It asserts that the badge and action sit between the text and chevron when expanded, lose their layout boxes when collapsed, and return on expansion. The hidden action cannot receive focus. The SSR test `initially_collapsed_whole_link_excludes_the_end_action` covers the non-menu path and checks that the named icon link remains while the end action is absent.
- The browser boundary checks assert no nested controls in the mixed heading, passive text hits opening the menu, the badge staying outside the hit area, and icon/title/suite links navigating without opening the menu. The end action increments its own counter with a pointer click and with Enter without navigating or opening the menu. The suite also checks the named menu and sibling Close control, Arrow Down entry, and Escape focus return. Rust and browser execution are pending coordinator verification; the slot geometry assertions are not pinned appearance comparisons.
- RTL, focus paint, touch behavior, and manual screen-reader speech remain open. The separate resting-state comparison below does not address those behaviors.

## SideNavHeading:05 — named showcase captures

The `f8e2af30` tree already contains the named recipe and its browser DOM assertion (the tip itself changes Stack Toast verification). The recovery notes contain no saved SideNavHeading capture. No component, showcase, or stylesheet changes were needed for the recipe.

`tests/fixtures/side-nav-heading-closure/showcase-reference.html` replays the two expanded header branches from the pinned `SideNavHeadingShowcase.tsx`, `SideNav.tsx`, `SideNavHeading.tsx`, and the HStack/Stack gap rules. It uses the pinned SVG path, spacing, line heights, weights and Neutral palette values independently of the port stylesheet. The browser test captures this replay and the unedited showcase subtree in the same Chrome session: desktop 1200 × 1600, device scale 1, LTR, 16px root, Neutral light and dark, resting state, and the local `assets/fonts/Figtree-latin.woff2` (`8330490a01c60c196eae00b823de8102275aaa5862e7b76a7af21b8745338928`). The isolated frame supplies the preview surface and Theme foreground context. This is a source-derived replay, not a capture of the published site or a build of the upstream React app.

Run `node tests/side_nav_heading_closure.browser.mjs` against the coordinator's existing `SHOWCASE_URL` and `CDP_URL`. It checks that both logos and all four text regions paint in the reference and compares all RGBA channels in each 560 × 96 PNG crop. The existing `tests/side_nav_heading.browser.mjs` separately checks the landmarks, whole-heading destinations, 20px logos, and tier order. The new comparison was syntax-checked only; Chrome and Cargo were not run in this worktree.

## Blocked parity

- Shared hover preview/delay and hand-off require work in `src/hooks/use_menu_hover.js`; the existing runtime is coupled to a single trigger and shows no shared hand-off or focus transfer. Menu-item slide/press and host dismissal require work in `src/nav_menu/nav_heading_menu.js` and `src/nav_menu/nav_heading_menu.rs`. Neither runtime was duplicated here.
- The shared focus policy in `src/popover/popover.js` needs a first-menu-item targeting contract; this port focuses the named menu container. The pinned overlapping popup treatment, translated menu messages, and collapsed icon-only menu remain unverified or unported. The CSS hiding contract uses the marker already present in saved SideNav work, not a new collapse implementation.
