# TopNavMegaMenuItem checkpoint

Reviewed the [item source and API](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/TopNav) and [both catalog recipes](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/TopNavMegaMenuItem) at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implementation

- **01:** Keeps the existing title, optional description and leading icon. The desktop tile has no finite size/color/style variants; the existing render context selects the compact drawer row, with the drawer's indentation, smaller icon and normal-weight title.
- **02:** Keeps native or custom-rendered links (`render_link` is the Rust equivalent of `as`), native action buttons and static desktop tiles. A keyboard, touch or pen pick closes its desktop panel and focuses its trigger by default. A mouse click does not request closure. `has_close_on_select: false` lets the item display its action result in place. As in the pinned source, drawer rows instead ask the open AppShell drawer to close, except for uncancelled modified link clicks.
- **03–04:** Reuses the saved link content and glyphs. `TopNavMegaMenuItemBasic` puts the two rich links in a two-column `Grid`. The pinned showcase recipe renders four tiles in a standalone grid; `TopNavMegaMenuItemShowcase` places those tiles in the `TopNavMegaMenu` grid as requested by the showcase metadata and checklist.

## Verification only — open

- SSR covers native roots, link destinations, tabindex forwarding, and drawer context with optional slots. The browser regression covers both named layouts, icon position and sizing, a rich link's accessible name, native and custom link navigation, drawer dismissal, keyboard/touch/pen focus return, mouse retention, and the opt-out result. The coordinator must run these checks; they were not run in this worktree.
- Compare both examples with the published original, including desktop and drawer spacing, icon/text styling, and hover/active/focus appearance. Manually verify real touch and pen devices, cross-browser click modality, and screen-reader activation and focus announcements. The pinned press-feedback lifecycle was not part of this assignment; the tile retains CSS hover and active feedback.

## Closure follow-up (`TopNavMegaMenuItem-closure-01`)

Reviewed `AGENTS.md`, recovery notes (`docs/queue-recovery.md`), and the saved
Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That result changes only
Stack Toast suite routing, not this component. Re-read the pinned item, shared
NavItem styles, core tokens, and both recipe sources/metadata. Existing production
behavior already implements the assigned contract; no production code was changed.

Added focused coverage:

- `top_nav_mega_menu_item_closure` (Rust):
  `optional_content_is_omitted_in_both_contexts` checks missing/empty optional
  slots and the context modifier; `custom_link_retains_destination_and_rich_content_in_both_contexts`
  checks the custom renderer, href, tabindex, icon and rich text in both modes.
- `top_nav_mega_menu_item` (existing browser suite): additionally exercises
  `has_close_on_select: false` with mouse, pen and emulated touch, asserting the
  panel stays open and the action result increments. Existing assertions cover
  default keyboard/touch/pen closure and trigger focus, mouse retention, native
  and custom destinations, both named layouts and drawer dismissal.
- `top_nav_mega_menu_item_closure` (browser): captures independent pinned-source
  HTML/CSS replays and cloned actual Rust item output, then compares every RGBA
  channel for Basic, Showcase and drawer rows in core light/dark at rest, hover,
  active and keyboard focus. No positional or percentage tolerance; at most one
  RGB level for decimal versus hex alpha, and exact alpha. State assertions
  ensure hover/active/focus-visible really apply. The fixtures retain pinned
  source copies and SHA-256 provenance in `sources.json`.

The appearance comparison isolates the item surfaces at 600×240 with a fixed
core-theme/system-font stage. Showcase uses all four pinned tiles; its parent
menu chrome is deliberately excluded. This is a source replay, not a capture of
the published React app, a Neutral-theme proof, or parent TopNav closure. Basic's
CircleStack glyph is the Heroicons outline database path. Browser captures are
created reproducibly by the suite; they have **not been executed or judged to
match** in this worktree. No manual device or spoken-output verification is claimed.

Local checks: Node syntax checks for both browser suites, standalone rustfmt on
the new Rust suite, and `git diff --check`. Cargo, Chrome, all runtime tests and
shared checks were intentionally not run; the coordinator owns those checks.

## Integration repair

The coordinator's integration run reported that
`custom_link_retains_destination_and_rich_content_in_both_contexts` panicked
while constructing `render_link` outside a Dioxus runtime. The test now builds
its props inside `VirtualDom::new_with_props`, rebuilds the DOM, and renders it
with `dioxus_ssr::render`, matching the existing custom-link SSR test pattern.
All destination, tabindex, rich-content and context assertions remain intact.
Production code is unchanged. Standalone rustfmt and `git diff --check` were
run for this repair; Cargo and browser execution remain coordinator-owned.
The failed integration test has not been rerun locally.

## Browser input-order repair

The `c62bebf691951c0e9c91c9d85ba4e33622479e06` integration log reports
all five focused Rust tests passing, then a timeout waiting for `Saved: 4`
after the opt-out touch pick. The preceding keyboard/mouse/pen assertions
completed. The browser suite now completes both touch picks before introducing
pen input, avoiding a hovering emulated pen during touch dispatch. Pen/touch
interference is an inferred harness cause, not a locally reproduced diagnosis.
The touch helper additionally requires an observed trusted native click with
`pointerType === 'touch'`, so a missing click fails separately from component
state. Touch opt-out must retain the panel and increment Saved to 2; mouse/pen
opt-out must increment it to 3/4. Default touch, keyboard and pen picks still
must update Refresh, close the panel and return trigger focus. No production
code, visual comparison or assertion tolerance changed.

Local verification: `node --check` for both browser suites, fixture provenance
hash verification, JSON parsing and `git diff --check`. No Cargo, Chrome or
runtime tests were run; the coordinator must rerun the declared suites.

## Blocked items

No implementation prerequisite is missing for this scoped follow-up. Runtime and
raster verification remain pending coordinator execution, and published/Neutral
appearance and manual checks remain open rather than claimed. The coordinator
owns regeneration of `assets/astryx.css` and parent closure. The checklist remains
unchanged and open.
