# SideNavSection checkpoint

`src/side_nav/side_nav_section.rs` renders a group named by its title, with an optional subtitle and inline-end content. The explicit hidden state uses VisuallyHidden and preserves the group name and item DOM. As in the pinned source, clipping the header does not remove its content from the tab order; do not put focusable controls in `end_content` when the header is hidden. The upstream spec records this as an open accessibility issue.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `SideNav/SideNavSection.tsx` (`bc4d6457da45ebc804bac261ecb48571dbfe9e6b`), `SideNavSection.doc.mjs`, its spec (`7645ff30c5edc7b861ce161859e0bb6d93d5eaac`), and the `SideNavSectionBasic` and `SideNavSectionShowcase` catalog templates. Existing section styles use the pinned spacing, supporting-text, semibold, and secondary-text tokens.

## Named examples (03 and 04)

`examples/showcase/side_nav_section.rs` retains the existing SideNav/SideNavItem composition and adds the catalog names and bundled SVG artwork. **SideNavSection — Basic** groups Dashboard and Analytics under Overview, and Profile under Account. **Side Nav Section** adds Settings to Account. Both select Dashboard and use local fragment destinations in place of upstream `href="#"`. The example SVGs use the pinned `Icon(sm)` treatment: the selected icon inherits the row's color and the others use the secondary icon token.

## Verification only (02)

The Rust `is_header_hidden` prop already defaults to false and clips the header when true. No component behavior changed. The separate visibility probe uses plain links to isolate section behavior. Collapsed rails also clip the header via the existing collapse context; unlike upstream, the port already omits end content in that rail state.

- `tests/side_nav_section.rs`: default visible headers, titled groups and distinct title references, ordered links with decorative glyphs and a single current-page link per rail, plus hidden-header markup, root label precedence and a disabled item outside the clipped header.
- `tests/side_nav_section.browser.mjs`: computed clipping on a visible → hidden → visible round trip, preserved title reference and item DOM, and name, title/subtitle text, and links in the probe's own Chromium accessibility subtree in each state. Also checks RTL end placement and item spacing.
- `tests/side_nav_section_closure.browser.mjs`: generates offline reference PNGs and captures the corresponding actual showcase rails in the same Chromium session, then compares all RGBA channels. The capture isolates each 260px rail on a Neutral light or dark surface at a 16px root, device scale 1, with bundled Figtree and checks that all rows fit. The reference recipes and path data in `tests/fixtures/side-nav-section-closure/catalog.json` come from the two pinned catalog `.tsx` templates. Reference HTML resolves the pinned `SideNav.tsx`, `SideNavSection.tsx`, `NavItem/navItemStyles.stylex.ts`, and `Icon.tsx` styles using `tokens.stylex.ts` and `neutralTheme.ts` palette/type values, not port CSS.

## Blocked items and open checks

No implementation blocker for the assigned rows. Hidden interactive `end_content` under explicit `is_header_hidden` remains subject to the upstream spec's open decision (OQ1); the documented restriction on focusable end content is unchanged. The coordinator runs the declared SSR and browser suites; they were not executed in the assignment worktree. The raster comparison covers the pinned source replay, not the published site's surrounding layout. The accessibility assertions inspect the Chromium tree; no manual assistive-technology or device checks were performed.
