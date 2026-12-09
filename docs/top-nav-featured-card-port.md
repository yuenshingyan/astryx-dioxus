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

## Closure follow-up: TopNavMegaMenuFeaturedCard-closure-01

Reviewed the current implementation without changing production code. Re-read the pinned
component and both `.doc.mjs` and TSX templates directly at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. There are no finite visual
variants. Children are inside the body after the CTA in the actual pinned JSX,
not a separate sibling body. The Showcase documentation describes inside-menu usage,
although its TSX is standalone; the existing showcase adaptation is retained.

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before editing. That tip changes only the Stack Toast
verification target and its Python test; it contains no additional card recovery patch.
The existing card tests and examples already contain the earlier content/image work.

Extended `top_nav_featured_card` with
`explicit_empty_and_whitespace_alt_are_decorative` (all three decorative attributes
on the image, with meaningful title/description retained) and
`empty_optional_values_do_not_create_image_description_or_cta` (empty/blank CTA
pairs and absent image/description, preserving trailing caller content).
Extended `top_nav_featured_card.browser` with exact pinned Basic/release copy,
hrefs, headings, standalone Basic placement, and ordered body children. Existing
assertions verify release placement in the opened menu's direct featured slot,
AX informative-image naming/decorative exclusion, link names, and navigation.
These DOM/AX/geometry assertions do **not** prove visual parity.

## Remaining verification

Cargo and Chrome were not run, as required by the assignment. The coordinator can run
`cargo test --locked --test top_nav_featured_card` and
`node tests/top_nav_featured_card.browser.mjs` (requires the running showcase and
Chromium CDP). No manual device or spoken-output verification is claimed.

BLOCKED: pinned visual closure requires reproducible upstream reference captures
for Basic and the open Showcase menu, with viewport, theme, fonts, assets and capture
procedure recorded, plus an executable comparison of Rust output against those
captures. No such reference captures are available in this worktree; no raster
comparison was added or claimed. The coordinator must supply/capture these references
and run the output comparison before closing pinned appearance.

## Blocked and out-of-scope items

No production changes were needed for the assigned content/image contracts. Visual
closure is blocked as specified above. The pinned card's parent-menu dismissal and
focus return on keyboard, touch, and pen CTA activation remain outside this assignment.
