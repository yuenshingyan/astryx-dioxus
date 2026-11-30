# TopNavMegaMenuItem checkpoint

Reviewed the [item source and API](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/TopNav) and [both catalog recipes](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/TopNavMegaMenuItem) at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implementation

- **01:** Keeps the existing title, optional description and leading icon. The desktop tile has no finite size/color/style variants; the existing render context selects the compact drawer row, with the drawer's indentation, smaller icon and normal-weight title.
- **02:** Keeps native or custom-rendered links (`render_link` is the Rust equivalent of `as`), native action buttons and static desktop tiles. A keyboard, touch or pen pick closes its desktop panel and focuses its trigger by default. A mouse click does not request closure. `has_close_on_select: false` lets the item display its action result in place. As in the pinned source, drawer rows instead ask the open AppShell drawer to close, except for uncancelled modified link clicks.
- **03–04:** Reuses the saved link content and glyphs. `TopNavMegaMenuItemBasic` puts the two rich links in a two-column `Grid`. The pinned showcase recipe renders four tiles in a standalone grid; `TopNavMegaMenuItemShowcase` places those tiles in the `TopNavMegaMenu` grid as requested by the showcase metadata and checklist.

## Verification only — open

- SSR covers native roots, link destinations, tabindex forwarding, and drawer context with optional slots. The browser regression covers both named layouts, icon position and sizing, a rich link's accessible name, native and custom link navigation, drawer dismissal, keyboard/touch/pen focus return, mouse retention, and the opt-out result. The coordinator must run these checks; they were not run in this worktree.
- Compare both examples with the published original, including desktop and drawer spacing, icon/text styling, and hover/active/focus appearance. Manually verify real touch and pen devices, cross-browser click modality, and screen-reader activation and focus announcements. The pinned press-feedback lifecycle was not part of this assignment; the tile retains CSS hover and active feedback.

## Blocked items

No assigned implementation item is blocked. The coordinator owns regeneration of `assets/astryx.css`. The checklist remains open.
