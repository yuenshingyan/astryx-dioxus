# Top Nav Menu

Compared with `TopNav/TopNavMenu.tsx`, `TopNav/TopNavMenu.doc.mjs`, `TopNav/TopNavContext.ts`, `hooks/useMenuHover.ts`, and both `TopNavMenu` template sources and docs at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **01 — Trigger and items.** The desktop port already composes the shared Popover controller and NavHeadingMenu rows: a named trigger, leading artwork, title, and optional supporting text. There is no visual variant prop.
- **02 — Hover and links.** The existing desktop TopNav controller opens on mouse hover after 150 ms and closes a hover-opened menu after 200 ms away from both trigger and panel. NavHeadingMenuItem already enforces the shared Link destination rule; a rejected link remains as a visible, disabled row without an `href`. Rust keeps its existing API (the timings are fixed defaults).
- **03 — Selection.** The TopNavMenu controller distinguishes the input of the click itself, so a keyboard-generated click after a mouse interaction still dismisses the popup. Keyboard, touch, and pen picks return focus to the trigger and close; mouse picks do not dismiss the popup or change its existing hover behavior. The existing `should_keep_open: true` is the inverse of upstream `hasCloseOnSelect: false`. Dioxus still owns the row callbacks and navigation; preventing default also cancels automatic dismissal.
- **04–05 — Examples.** `examples/showcase/top_nav_menu.rs` includes the two-destination **TopNavMenu — Basic** and the **Top Nav Menu** showcase with Analytics, Team Members, Settings, and the ghost icon-only Search button. Both use equivalent local outline glyphs and working local fragment targets rather than importing Heroicons.

## Remaining verification

No Cargo builds or browser checks were run for this change. Verify the rendered menu name and rich row content; measure the 150 ms show / 200 ms hide and hover handoff; confirm an unsafe destination stays visible without navigating; exercise keyboard, mouse, touch, and pen picks and trigger focus return, including a keep-open action that reports its result. Compare both named examples against the pinned desktop templates in-browser. The existing shared Popover and menu styling was not changed; exact visual parity, the upstream safe-triangle/press-drag behavior, and mobile drawer integration are outside this desktop follow-up.
