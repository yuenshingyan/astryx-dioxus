# Top Nav Mega Menu: hover and drawer checkpoint

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TopNav/{TopNavMegaMenu.tsx,TopNavMegaMenu.doc.mjs,TopNavRenderContext.ts,TopNavMegaMenuItem.tsx}`, `packages/core/src/hooks/useMenuHover.ts`, and the Basic and Showcase `.doc.mjs` and `.tsx` files under `packages/cli/assets/templates/blocks/components/TopNavMegaMenu/`.

- Desktop still uses the shared Popover controller and a labeled group rather than an ARIA action menu. Mouse entry previews the panel after `delay` (150 ms); leaving the trigger and panel starts `hide_delay` (250 ms). Entering either surface cancels pending dismissal. Activation can pin a hover preview. Visibility is internal; `on_open_change` reports desktop transitions and is not a controlled input. As in the pinned source, the drawer owns its own expansion and does not use the desktop callback.
- `TopNavRenderProvider` supplies the context without a DOM wrapper. The default is desktop; `MobileBar` omits the menu. Wrap the drawer content in `TopNavRenderProvider { mode: TopNavRenderMode::Drawer, … }` inside `MobileNav`. This does not wire automatic responsive placement into TopNav or AppShell. Drawer items choose their own compact styling from context, and collapsed content is inert.
- `items` and `featured` accept arbitrary renderable elements. At desktop widths the panel anchors to the TopNav and places featured content at inline-end; the two slots can wrap at narrow widths. The drawer places featured content after the items.
- The existing named examples match the source composition: `TopNavMegaMenuBasic` has Deploy and Documentation, and `TopNavMegaMenuShowcase` adds API, Security, the “What's New” card and the search glyph. Artwork uses local outline glyphs, and destination URLs are local fragments. A separate custom-slots example shows delay overrides and logs open/close notifications without changing either named example.

## Remaining evidence and scope

### Verification-only

- **01–02:** `tests/top_nav_mega_menu.rs` covers the disclosure markup, arbitrary content, drawer item adaptation and mobile-bar omission. `tests/top_nav_mega_menu.browser.mjs` checks panel alignment and inline width, featured-slot placement, drawer toggle, focus exclusion while collapsed and compact item artwork.
- **03:** The browser script checks the 150/250 ms defaults, 320/420 ms overrides, show cancellation on pointer exit, crossing from trigger to panel, and one notification per desktop open/close transition. It also asserts that confirming a preview pins it without a duplicate open notification and that subsequent activation reports closure. These assertions are unrun here; controller cleanup still needs runtime verification.
- **04–05:** The browser script checks the destinations in both named examples. For Basic it additionally compares the exact two titles and descriptions, checks decorative artwork and verifies the absence of a featured slot. Rendered visual comparison with the pinned examples remains open. SSR, browser checks and Rust builds were not run in this worktree.

### Closure-01 review

Reviewed the saved checkpoint at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md`; the saved checkpoint already contains this implementation and its suites. Re-read the pinned component, documentation, render context and Basic source/doc. No production changes were needed for requirements 01–04. `desktop_delay_overrides_preserve_uncontrolled_initial_state` adds SSR assertions for custom timing, internally closed initial state even with a reporting callback, arbitrary content and omitted featured content. `tests/top_nav_mega_menu.browser.mjs` remains the executable browser entry point; all new runtime assertions await coordinator execution. No Cargo, Chrome, manual-device or spoken-output verification was performed. No image captures or image comparison are available in this assignment, so appearance remains blocked rather than inferred from DOM geometry.

### Closure-01 integration repair

The coordinator's focused SSR run reported three passing tests and a runtime panic in `desktop_delay_overrides_preserve_uncontrolled_initial_state`: constructing its `on_open_change` prop at the test root created an `EventHandler` outside a Dioxus runtime. Moved that fixture into `DelayOverrideFixture`, so `render_element` enters the component runtime before constructing the callback. All existing assertions and production code are unchanged. Repair validation here is limited to `git diff --check` and evidence JSON parsing; Cargo and Chrome remain delegated to the coordinator.

### Closure-01 browser integration repair

At integration checkpoint `d899ed69231adf393febac292ee3b56d461d775c`, all four focused SSR tests passed. The browser log identifies line 103: the second custom-slot hover timed out. Inspection of `src/hooks/use_menu_hover.js` shows a deliberate 300 ms post-close re-entry guard (`closedAt`), so the immediate synthetic pointer entry was ignored rather than scheduling the 320 ms show timer. The test now waits 350 ms between the completed close assertion and the independent preview-confirmation gesture. This is not a retry: the original default/override delay measurements, exact callback sequence, preview pinning and subsequent close assertions remain intact. No production code changed. Validation here: `node --check tests/top_nav_mega_menu.browser.mjs`, evidence JSON parsing and `git diff --check`; runtime execution remains delegated to the coordinator under the no-Cargo/no-Chrome instruction.

### Closure-05: Showcase items and featured card

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only the Stack Toast
verification-target repair), `docs/queue-recovery.md`, the current implementation,
and the pinned `TopNavMegaMenu.tsx`, `TopNavMegaMenuShowcase.doc.mjs` and
`TopNavMegaMenuShowcase.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The named Showcase already supplies all four items and the featured card; no
production changes were needed. The existing local-fragment destinations and
outline-artwork adaptation are retained.

Extended the executable `top_nav_mega_menu` browser suite with an exact ordered
comparison of the four item titles/descriptions and decorative 20px artwork,
Products trigger text, a single direct featured-slot card, exact What's New/Q2
copy and CTA text/href, absent card image and decorative search artwork. The
suite also activates that scoped CTA and waits for the matching changelog target.
Existing assertions cover all five destination hashes, the accessible Products
group/CTA and desktop featured-slot geometry. These assertions verify content,
composition and navigation, **not** pinned visual parity.

Local validation: `node --check tests/top_nav_mega_menu.browser.mjs`, evidence
JSON parsing and `git diff --check`. Cargo and Chrome were not run, per assignment;
Rust/browser runtime execution is delegated to the coordinator. No manual device
checks or spoken output are claimed.

BLOCKED for `TopNavMegaMenu:05` pinned appearance: reproducible upstream captures
of the open Showcase (recording viewport, theme, fonts, assets and capture
procedure), matching port captures and an executable image comparison are
missing. Supply those references and run the comparison before closing visual
parity; the existing DOM/geometry checks cannot substitute for it.

### Blocked items

- No implementation blocker for 01–05. Execution of SSR/browser tests is deferred to the coordinator. Pinned visual closure is BLOCKED until reproducible reference captures and an executable image comparison against the Rust output are available; the existing geometry assertions do not establish visual parity.
- Outside this assignment: automatic TopNav/AppShell placement, upstream safe-triangle hover, native sibling exclusivity, keyboard focus transfer/arrow navigation, desktop panel transitions, and item selection behavior. The shared manual popover retains its existing click, Tab, Escape and outside-dismiss behavior.
