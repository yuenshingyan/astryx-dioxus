# TopNavMegaMenuFeaturedCard checkpoint

`src/top_nav/top_nav_mega_menu_featured_card.rs` renders the optional image, title, description, CTA, and caller content in order. Images without meaningful alt text are decorative. The CTA requires both a label and destination, uses the LinkProvider renderer when present, and mirrors its decorative arrow in RTL.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `TopNav/TopNavMegaMenuFeaturedCard.tsx` (`c180f7d1a2e9cd24c4beefc3b097e1f04a8dae8b`), its spec (`53740cfc351cef5c3af3b976b30ae4f54aa352b1`), and both catalog templates. The pinned Basic and Showcase TSX files both render standalone cards. The Basic example stays standalone; the Showcase retains the pinned v2.0 copy but places the card in the Products mega menu's featured slot to match its template documentation and checklist. The supplemental RTL example reuses an existing offline image.

Before the Showcase was wrapped in a menu, all five standard Rust checks passed. SSR verified image semantics and conditional CTA rendering. Chrome verified offline image geometry, RTL arrow order and transform, accessible link names, and native navigation.

## Remaining verification

Re-run the featured-card browser check with the Products panel open to verify placement and the scoped CTA's accessible name, and confirm the CTA navigates to the release target. Visual comparison of Basic and the open Showcase panel and manual assistive-technology checks for informative and decorative images remain open. The pinned card also uses the parent menu's close context for keyboard, touch, and pen picks; input-specific CTA dismissal and focus return are outside this checklist assignment and remain pending.
