# TopNavItem checkpoint

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [`TopNavItem.tsx`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/TopNav/TopNavItem.tsx), its English API and `TopNav.test.tsx`, and the `TopNavItemBasic` and `TopNavItemShowcase` template sources and metadata.

## Implemented

- **02**: Icon-only items have a square hit area sized to the single-line label row and center the icon. The icon-only label is accessible but not visible. Custom children replace the visible label and now supply the link's accessible name, as upstream.
- **03**: Hover uses the upstream semantic overlay token. Selected items keep their selected fill on hover. Horizontal items expose no independent size, color, or variant.
- **04–05**: The named Basic and Showcase examples use `TopNav` with an App heading and local fragment links. Basic selects Dashboard; Showcase adds its home icon, default links, disabled Archived link, and decorative search glyph. A separate example exercises icon-only, replacement content, and native button actions.

## Verification-only

- **01**: Default, selected, and disabled behavior already existed. Enabled destinations use an anchor or the resolved link renderer; disabled links omit the destination and target, keep their Tab stop and disabled link role, and suppress activation.
- **02 (existing behavior)**: Optional icons, fallback to a visible label without an icon, and explicit `render_link` (upstream `as`) taking precedence over `LinkProvider` were already supported.

## Verification and open checks

`tests/top_nav_item.rs` covers default and selected attributes, disabled and rejected destinations, provider precedence, and the label/icon/children modes. `tests/top_nav_item.browser.mjs` covers the named examples, square geometry and icon alignment, normal/hover/selected paint, accessible names, disabled click and keyboard activation, and native action focus. Both suites are pending coordinator execution.

No blocker within **01–05**. Manual comparison with the published Basic and Showcase examples, including narrow widths and themed appearance, remains open. Drawer mode and close-on-activate, touch press feedback, and additional native attribute forwarding remain outside this horizontal assignment.
