# TopNav checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TopNav/{TopNav.tsx,TopNav.doc.mjs,TopNavContext.ts,TopNavMenu.tsx,TopNavMegaMenu.tsx}` and all seven `.doc.mjs` / `.tsx` pairs under `packages/cli/assets/templates/blocks/components/TopNav/`. The source files matched the pinned Git blob IDs.

## Implementation

- **01–03:** The existing default-mode navigation landmark accepts heading, start, optional center, and end content. Explicit start takes precedence over the children alias. The default name is `Top navigation`. Five or fewer primary destinations and a shallow optional More menu are guidance, not enforced limits. The ordinary end region now retains its fit-content width before the bar wraps, as in the pin; the balanced end region uses the pin's separate flex rules. The pinned layout centers the middle in the available width when the flanks can be equal; an intrinsic minimum can make the flanks unequal before they wrap.
- **04–10:** All seven compositions were already present in `examples/showcase/top_nav.rs`; the basic example now also displays its catalog title, **Top Nav**. The centered, enterprise, rich hover, mega, multiple dropdown, and linked logo examples retain their existing content and behavior. The examples use local fragments, outline glyphs, the bundled collaboration image, and Toast for utility feedback.
- Compact menus already preview on mouse hover without moving focus, move focus into the popup on activation, and close the previous compact popup on sibling switch. The mega panel has delayed hover from the separate Mega Menu checkpoint and anchors to its own bar, subject to viewport gutters.

## Remaining evidence and scope

### Verification only

- **01–03:** The previous checkpoint verified alias precedence and default naming in SSR, and landmark naming, RTL centering, and narrow wrapping in Chrome. Added an SSR assertion for the custom landmark and ordered slot contents, and browser assertions for the centered example at wide and narrow widths.
- **04–10:** Added browser assertions for all seven compositions, including hover transfer without stealing focus, switching from a keyboard-opened popup to a hovered sibling, full bar-width anchoring and promotion placement, and the linked logo/profile action. Published visual comparison is still open.
- Cargo/SSR and browser checks were not run in this queue. The coordinator runs them and regenerates `assets/astryx.css`. The checklist remains open; its activation-only note predates the separate Mega Menu hover checkpoint.

### Blocked items

None in this assignment. Automatic mobile bar/drawer placement and full upstream menu focus/hover parity are separate integration work.
