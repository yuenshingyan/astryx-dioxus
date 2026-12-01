# Top Nav Menu

Compared with `TopNav/TopNavMenu.tsx`, `TopNav/TopNavMenu.doc.mjs`, `TopNav/TopNavContext.ts`, `hooks/useMenuHover.ts`, and both `TopNavMenu` template sources and docs at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **01 — Trigger and items.** The desktop port already composes the shared Popover controller and NavHeadingMenu rows: a named trigger, leading artwork, title, and optional supporting text. There is no visual variant prop.
- **02 — Hover and links.** The 150 ms show and 200 ms hide defaults are unchanged. Hover works without a `TopNav` ancestor; only peer-menu dismissal requires that ancestor. `NavHeadingMenuItem` already enforces the shared Link destination rule; a rejected link remains a visible, disabled row without an `href`.
- **03 — Selection.** Keyboard, touch, and pen picks close and return focus to the trigger; mouse picks leave the menu open. The existing `should_keep_open: true` is the inverse of upstream `hasCloseOnSelect: false`. Preventing default navigation no longer cancels dismissal; the row can opt out explicitly. Closing the panel suppresses transient re-entry when it exposes a trigger under a stationary mouse.
- **04–05 — Examples.** Both named examples were already implemented in `examples/showcase/top_nav_menu.rs`. **TopNavMenu — Basic** groups two destinations, and the **Top Nav Menu** showcase has Analytics, Team Members, Settings, and a ghost icon-only Search button. They use local outline glyphs and local fragment targets. A separate Status sample demonstrates a normal action, a keep-open action that updates its own row, and an unavailable destination without changing either named example.

## Remaining verification

- **01 and 04–05 are verification-only.** The SSR and browser tests cover the named popup, rich rows, and optional description. The browser script checks both examples' item content and fragment activation. Visual comparison against the pinned templates remains open.
- **02–03 runtime verification.** The browser script covers hover timing and handoff, rejected destinations, keyboard/mouse/touch/pen selection, trigger focus return, and the keep-open action. Real touch and pen hardware were not checked.
- A Node smoke test with a mocked DOM and clock passed for timer, selection, hover suppression, and cleanup logic. No Rust build, SSR execution, or browser run was performed in this assignment; the coordinator runs these checks. The existing Tab-exit assertion is retained after the assigned cases; source review shows that its handler requests the menu stay open, so that unrelated assertion is expected to fail until Tab dismissal is addressed.

## Blocked items

No implementation blockers for the five assigned requirements. Shared styling, safe-triangle/press-drag behavior, mobile drawer integration, and Tab dismissal are outside this assignment.
