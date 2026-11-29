# TopNav checkpoint

`src/top_nav/component.rs` composes a named default-mode navigation landmark with heading, start, center, and end slots. An explicit start slot takes precedence over the children alias. The region layout wraps when constrained and centers the middle slot when all regions fit.

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TopNav/TopNav.tsx` and `TopNav.doc.mjs`, the compact and mega-menu implementations, and the seven `.doc.mjs` / `.tsx` pairs under `packages/cli/assets/templates/blocks/components/TopNav/`. The port already used the upstream default-mode flex arrangement, the named landmark, and explicit-start precedence. The five-destination and shallow-menu recommendations are guidance, not enforced limits.

`examples/showcase/top_nav.rs` now includes all seven compositions: the basic bar, centered links, enterprise actions, rich hover menu, mega menu with a featured card, coordinated dropdowns, and linked logo/profile. The examples use local fragments, local outline glyphs, the bundled collaboration image, and Toast for utility action feedback. The previous RTL center-slot example remains available.

Inside TopNav, the compact popups preview on mouse hover without moving focus; an activation keeps the preview open and focuses its first item. Opening a sibling closes the previous compact popup. The mega panel anchors to the enclosing bar and spans its width subject to viewport gutters, with its existing click disclosure and featured region preserved.

### Remaining evidence and scope

- The previous checkpoint verified default naming and start-slot precedence in SSR, and landmark naming, RTL centering, and narrow wrapping in Chrome. Those suites were not rerun for this follow-up.
- Verify the seven new compositions in the rendered showcase, especially symmetrical centering and wrapping, mouse transfer from trigger to panel, click and keyboard switching/focus, and mega panel alignment and width with multiple bars. Published visual comparison remains open. No Cargo builds or browsers were run for this follow-up.
- The mega panel still opens on activation only; the pin also opens it on hover. Full mega-menu hover/focus parity, slot-specific dismissal, and mobile bar/drawer modes belong to separate integration work and are not claimed here.
