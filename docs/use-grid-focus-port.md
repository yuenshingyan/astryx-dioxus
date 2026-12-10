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

## Closure assignment useGridFocus-closure-01 (01–04)

Reviewed the pinned `476a3153417dbf75c565f7df05b0784e94ddd59e`
`useGridFocus.ts` and `useGridFocus.doc.mjs`, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`.
The current hook, bridge, Rust tests, and showcase are unchanged from that saved
result. Requirements 01–04 already exist; no production changes were needed.

Extended `use_grid_focus.browser` to assert that a custom selector with no
predicate can focus empty and aria-disabled cells, retains a two-column stride,
and focuses a wrapper itself rather than its button when no resolver is supplied.
It asserts unchanged tab indices in focus-only mode. A second case asserts repair
of duplicate initial and subsequently introduced zero stops, resolved-target-only
stamping (no wrapper tabindex), and focusin synchronization after external focus.
The existing suite supplies filtered disabled/empty geometry, seeded native Tab
entry/exit, and removal/focusability repair assertions. Rust coverage remains in
`use_grid_focus`, notably `options_require_columns_and_default_to_focus_only` and
`examples_render_named_patterns_with_a_calendar_seed_and_accessible_labels`.

Locally ran only `node --check tests/use_grid_focus.browser.mjs`, JSON parsing of
the closure evidence, and `git diff --check`. Cargo and browser execution are
intentionally deferred to the coordinator. These are behavioral assertions, not
visual comparisons; no pinned appearance, device, or spoken-output claim is made.
Parent closure and the checklist remain coordinator-owned.

## Closure assignment useGridFocus-closure-09 (09)

Reviewed `AGENTS.md`, the recovery notes, saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and upstream
`useGridFocus.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The existing helpers already clamp and search forward before backward; production
code is unchanged. Extended `use_grid_focus.browser` to compare helper return
values and actual active-element IDs for signed i32 extreme indices, exact-index
focus, forward preference, backward fallback, and first/last across disabled and
empty edges. Both focus-only and roving modes run these assertions; roving checks
also compare the two eligible targets' tabindex values. Empty and wholly
ineligible grids assert false returns and unchanged outside focus. All helper
cases assert no boundary callback delivery. Existing `use_grid_focus` Rust test
`focus_is_inert_without_a_mounted_browser_grid` covers the unmounted/SSR contract.

Locally ran Node syntax checking, closure JSON validation, and `git diff --check`.
Cargo and browser execution are deferred to the coordinator as requested. These
are behavior tests, not appearance comparisons; no device or spoken-output claim
is made. Parent closure remains coordinator-owned.

## Blocked integration

`examples/showcase.rs` is outside the assignment. The coordinator needs to declare `#[path = "showcase/use_grid_focus.rs"] mod use_grid_focus;`, import `use_grid_focus::UseGridFocusExamples`, and render `UseGridFocusExamples {}` to expose both examples and enable the optional browser integration probe.
