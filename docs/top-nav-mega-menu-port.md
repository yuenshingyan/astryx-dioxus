# Top Nav Mega Menu: hover and drawer checkpoint

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TopNav/{TopNavMegaMenu.tsx,TopNavMegaMenu.doc.mjs,TopNavRenderContext.ts,TopNavMegaMenuItem.tsx}`, `packages/core/src/hooks/useMenuHover.ts`, and the Basic and Showcase `.doc.mjs` and `.tsx` files under `packages/cli/assets/templates/blocks/components/TopNavMegaMenu/`.

- Desktop still uses the shared Popover controller and a labeled group rather than an ARIA action menu. Mouse entry previews the panel after `delay` (150 ms); leaving the trigger and panel starts `hide_delay` (250 ms). Entering either surface cancels pending dismissal. Activation can pin a hover preview. Visibility is internal; `on_open_change` reports desktop transitions and is not a controlled input. As in the pinned source, the drawer owns its own expansion and does not use the desktop callback.
- `TopNavRenderProvider` supplies the context without a DOM wrapper. The default is desktop; `MobileBar` omits the menu. Wrap the drawer content in `TopNavRenderProvider { mode: TopNavRenderMode::Drawer, … }` inside `MobileNav`. This does not wire automatic responsive placement into TopNav or AppShell. Drawer items choose their own compact styling from context, and collapsed content is inert.
- `items` and `featured` accept arbitrary renderable elements. At desktop widths the panel anchors to the TopNav and places featured content at inline-end; the two slots can wrap at narrow widths. The drawer places featured content after the items.
- The showcase now includes the Basic two-destination pattern, the Showcase four destinations with the featured card and search glyph, and a separate drawer presentation. Artwork uses local outline glyphs, and destination URLs are local fragments.

## Remaining evidence and scope

- **01–02:** Verify desktop anchor, width and slot geometry; confirm the drawer collapses/expands inline, the collapsed contents cannot be focused, the item layout compacts, and featured content follows arbitrary items. Automatic TopNav/AppShell placement is not part of this checkpoint.
- **03:** Verify the 150/250 ms defaults, overrides, cancellation when crossing between surfaces, pinning, cleanup, and one notification per desktop open/close transition in the browser. The shared manual popover retains its existing click, Tab, Escape and outside-dismiss behavior. Upstream safe-triangle hover, native sibling exclusivity, keyboard focus transfer/arrow navigation and desktop panel transitions are not reproduced here; item selection behavior is outside this menu checkpoint.
- **04–05:** Render both named examples and compare with the pinned patterns. Cargo builds, SSR and browser checks were not run for this change.
