# Top Nav Mega Menu: hover and drawer checkpoint

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TopNav/{TopNavMegaMenu.tsx,TopNavMegaMenu.doc.mjs,TopNavRenderContext.ts,TopNavMegaMenuItem.tsx}`, `packages/core/src/hooks/useMenuHover.ts`, and the Basic and Showcase `.doc.mjs` and `.tsx` files under `packages/cli/assets/templates/blocks/components/TopNavMegaMenu/`.

- Desktop still uses the shared Popover controller and a labeled group rather than an ARIA action menu. Mouse entry previews the panel after `delay` (150 ms); leaving the trigger and panel starts `hide_delay` (250 ms). Entering either surface cancels pending dismissal. Activation can pin a hover preview. Visibility is internal; `on_open_change` reports desktop transitions and is not a controlled input. As in the pinned source, the drawer owns its own expansion and does not use the desktop callback.
- `TopNavRenderProvider` supplies the context without a DOM wrapper. The default is desktop; `MobileBar` omits the menu. Wrap the drawer content in `TopNavRenderProvider { mode: TopNavRenderMode::Drawer, … }` inside `MobileNav`. This does not wire automatic responsive placement into TopNav or AppShell. Drawer items choose their own compact styling from context, and collapsed content is inert.
- `items` and `featured` accept arbitrary renderable elements. At desktop widths the panel anchors to the TopNav and places featured content at inline-end; the two slots can wrap at narrow widths. The drawer places featured content after the items.
- The existing named examples match the source composition: `TopNavMegaMenuBasic` has Deploy and Documentation, and `TopNavMegaMenuShowcase` adds API, Security, the “What's New” card and the search glyph. Artwork uses local outline glyphs, and destination URLs are local fragments. A separate custom-slots example shows delay overrides and logs open/close notifications without changing either named example.

## Remaining evidence and scope

### Verification-only

- **01–02:** `tests/top_nav_mega_menu.rs` covers the disclosure markup, arbitrary content, drawer item adaptation and mobile-bar omission. `tests/top_nav_mega_menu.browser.mjs` checks panel alignment and inline width, featured-slot placement, drawer toggle, focus exclusion while collapsed and compact item artwork.
- **03:** The browser script checks the 150/250 ms defaults, 320/420 ms overrides, show cancellation on pointer exit, crossing from trigger to panel, and one notification per desktop open/close transition. Pinning and controller cleanup still need runtime verification.
- **04–05:** The browser script checks the destinations in both named examples. Rendered visual comparison with the pinned examples remains open. SSR, browser checks and Rust builds were not run in this worktree.

### Blocked items

- No implementation blocker for 01–05. Execution of SSR/browser tests and rendered comparison is deferred to the coordinator.
- Outside this assignment: automatic TopNav/AppShell placement, upstream safe-triangle hover, native sibling exclusivity, keyboard focus transfer/arrow navigation, desktop panel transitions, and item selection behavior. The shared manual popover retains its existing click, Tab, Escape and outside-dismiss behavior.
