# useGridFocus port

Upstream at [`476a315`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks): `useGridFocus.ts`, `useGridFocus.doc.mjs` and `useGridFocus.test.tsx`. The existing `src/calendar/calendar_focus.js` already provides Calendar-specific date handling; it is not a general grid hook and remains unchanged. No new dependencies or styles.

## Implementation (01–09)

- `src/hooks/use_grid_focus.rs` and `src/hooks/use_grid_focus/dom.{rs,js}` expose the hook and own its browser behavior. Pass the column count to `UseGridFocusOptions::new`. Bind `grid_ref` to `onmounted`, `handle_key_down` to `onkeydown`, and, for roving focus, `handle_focus` to **`onfocusin`** on the same container. The caller renders roles, labels and selection. The hook is inert before mounting and in SSR.
- Keep disabled and empty positions in the custom selector; filter destinations separately and optionally resolve an inner target. Use a custom selector independent of `tabindex` in roving mode. The default selector retains generic matches after the hook itself writes `-1`. Roving repair honors a seed, follows pointer/programmatic focus, and repairs after DOM or option changes; it restores managed attributes when ownership ends. Focus-only mode does not write `tabindex`.
- Arrow movement scans the full geometry (including RTL horizontal direction). Home/End stay in the row; Ctrl/Meta extends them to the grid. Boundary callbacks carry the zero-based destination column and positive step; PageUp/PageDown forward the Dioxus key event. `focus_cell` clamps, then searches forward and backward; first/last search from the corresponding edge without triggering boundary callbacks.
- `examples/showcase/use_grid_focus.rs` contains **Focus-only grid** and **Roving-tabindex calendar grid**, adapted from the upstream usage examples. The calendar uses the existing `use_calendar_days` data, demonstrates cross-month arrow moves, and uses PageUp/PageDown for a month or Shift+PageUp/PageDown for a year.

## Verification only (open)

- `cargo test --locked --test use_grid_focus` covers defaults, inert SSR focus helpers, and accessible markup and seeding for both examples.
- `node tests/use_grid_focus.browser.mjs` uses the coordinator's Chromium CDP target. It covers actual DOM focus and native Tab, default and custom selectors, disabled/empty geometry, inner targets, row/grid edges, RTL, clamped helpers, edge callback payloads, Page key modifiers at the DOM boundary, and seeded/tab-stop repair and cleanup. With `USE_GRID_FOCUS_SHOWCASE_URL` it also checks Rust callback delivery, calendar month/year changes, and focus across rerenders.
- Browser and Rust checks have not been run in this worktree. Manually check the rendered focus indicator and grid readability, keyboard entry/exit, and assistive-technology announcement of day and month changes. The checklist stays open.

## Blocked integration

`examples/showcase.rs` is outside the assignment. The coordinator needs to declare `#[path = "showcase/use_grid_focus.rs"] mod use_grid_focus;`, import `use_grid_focus::UseGridFocusExamples`, and render `UseGridFocusExamples {}` to expose both examples and enable the optional browser integration probe.
