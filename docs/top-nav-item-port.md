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

## Closure-01 evidence (01–04)

The saved result at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` already contains the TopNavItem checkpoint (`46660607`). Its production code and example were left unchanged. The pinned English `TopNavItem.doc.mjs` exposes no independent finite horizontal size, color, or variant: the `size` in `TopNavItem.tsx` applies to drawer mode only. The interaction suite now checks Basic's enabled default attributes and verifies that native primary and middle clicks cannot activate a disabled link.

`tests/fixtures/top-nav-item-closure/basic-reference.html` replays the pinned `TopNavItemBasic.tsx` markup and the relevant declarations from `packages/core/src/TopNav/{TopNav,TopNavHeading,TopNavItem}.tsx`, `packages/core/src/utils/interactionOverlay.stylex.ts`, `packages/core/src/theme/tokens.stylex.ts`, and `apps/docsite/src/themes/astryxTheme.ts`. It uses independently resolved CSS values (including the brand radius and primary ink), not the port's tokens. Both captures use the bundled Figtree face, a 16px root and a 480 × 64 Astryx surface at scale 1. The reference excludes catalog framing and tests settled paint, not motion timing.

The coordinator can reproduce the paired PNG captures offline with `node tests/top_nav_item_closure.browser.mjs` against its `SHOWCASE_URL` and `CDP_URL`. The suite compares every decoded pixel in each pair at rest, on Projects hover, and on Dashboard hover in both color schemes. It allows one RGB step for alpha quantization, requires exact alpha, and checks that the reference actually shows selected and hover fills. This is a source replay comparison, not a published-catalog capture or manual device check. Cargo and Chrome were not run in this assignment.

Showcase (**05**), narrow-width published comparison, drawer mode, touch press feedback, and other native attribute forwarding are outside Closure-01.

## Closure-05 evidence (Showcase)

The saved `f8e2af30` tree already includes the mounted Showcase example; no Rust component or example change was needed. The pinned `TopNavItemShowcase.doc.mjs` names it “TopNavItem” / “Top Nav Item.” `tests/top_nav_item.browser.mjs` checks both titles, the App heading and named navigation landmark, the ordered current/icon, default, and disabled links, the disabled link's missing destination and retained Tab stop, and the decorative home and end-slot search glyphs.

The standalone Core-theme replay in `tests/fixtures/top-nav-item-closure/showcase-reference.html` uses the pinned template, resolved TopNav/TopNavHeading/TopNavItem and NavItem styles, and the pinned default search SVG. The upstream disabled state uses `--color-text-disabled`, not group opacity; `assets/styles/components/navigation.css` now uses that token. The coordinator must regenerate `assets/astryx.css` with `python3 scripts/bundle_styles.py` before building the combined showcase, since this assignment leaves the generated stylesheet untouched.

`node tests/top_nav_item_closure.browser.mjs` captures the replay and the mounted Rust Showcase against the same 600 × 64 Core surface at device scale 1. It compares every decoded PNG pixel (exact alpha; at most one RGB step) in light and dark, at rest and on Projects and Dashboard hover. The captures include the App heading, all four item labels and the home and search artwork. The reference is a pinned-source replay, not a catalog-page capture. Browser execution is deferred to the coordinator.
