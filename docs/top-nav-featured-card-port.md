# TopNavMegaMenuFeaturedCard checkpoint

`src/top_nav/top_nav_mega_menu_featured_card.rs` renders the optional image, title, description, CTA, and caller content in order. Images without meaningful alt text are decorative. The CTA requires both a label and destination, uses the LinkProvider renderer when present, and mirrors its decorative arrow in RTL.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `TopNav/TopNavMegaMenuFeaturedCard.tsx` (`c180f7d1a2e9cd24c4beefc3b097e1f04a8dae8b`), its spec (`53740cfc351cef5c3af3b976b30ae4f54aa352b1`), and both catalog templates. The pinned Basic and Showcase TSX files both render standalone cards. The Basic example stays standalone; the Showcase retains the pinned v2.0 copy but places the card in the Products mega menu's featured slot to match its template documentation and checklist. The supplemental RTL example reuses an existing offline image.

## Assignment coverage

| Item | Implementation and coverage |
| --- | --- |
| `:01` Content | Existing component retained. No finite variants. Caller content follows the standard title, description, and CTA within the body, matching the pinned JSX. SSR coverage checks content order and optional rendering, including each one-sided CTA. |
| `:02` Images | Existing informative and decorative image semantics retained. The showcase now includes an informative image and caller content alongside the decorative RTL example. SSR checks both attribute sets; the browser check targets each image in Chromium's accessibility tree. |
| `:03` Basic | Standalone with the pinned heading, promotional copy, and CTA. The CTA now points to a separate Q2 changelog target in the showcase. |
| `:04` Showcase | Existing Products menu and release example retained. The browser check identifies the card in that panel's featured slot and checks the scoped CTA's accessible name and release destination. |

## Remaining verification

The updated SSR and Chromium checks have not run in this assignment. The coordinator can run `cargo test --locked --test top_nav_featured_card` and `node tests/top_nav_featured_card.browser.mjs` (requires the running showcase and Chromium CDP). Rendered comparison of Basic and the open Showcase panel, and manual assistive-technology checks for the two image examples, remain verification-only.

## Blocked and out-of-scope items

No implementation blocker for `:01`–`:04`. The pinned card's parent-menu dismissal and focus return on keyboard, touch, and pen CTA activation remain outside this assignment.
