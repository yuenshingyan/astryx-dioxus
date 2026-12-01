# NavHeadingMenu inline checkpoint

`src/nav_menu/nav_heading_menu.rs` renders a named menu with size defaults and a caller-supplied minimum width. The menu passes its size to NavHeadingMenuItem. Its keyboard handler wraps Arrow Up/Down, supports Home and End and first-character navigation, and activates enabled rows with Enter or Space. Disabled rows remain reachable but do not activate. The host owns menu entry and dismissal.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `NavMenu/NavHeadingMenu.tsx` (`ecd02fa5d4f201937c1daa59a586b337f26eb00b`), its spec (`9af61fbe539990fb8fa78fa1dfc1abde0651175c`), and the product-switcher template. The showcase now uses the actual menu container inline rather than opening a heading popover. Popover integration, Escape dismissal and focus return, pointer slide selection, and touch overflow policy remain pending.

At the inline checkpoint, all five standard Rust checks passed. SSR verified role ownership, the width override, and inherited size. Chrome verified size and padding, keyboard movement, first-character navigation, and disabled activation suppression. NavHeadingMenuItem and showcase navigation regressions passed. Published visual parity and manual assistive technology were not verified. The migration checklist remains open.

## Keyboard focus follow-up

The pinned spec calls out that focus was indicated by fill alone. Rows inside
NavHeadingMenu now use the shared focus outline tokens on `:focus-visible`,
including disabled rows reached by keyboard. The outline is inset, like
DropdownMenu's, to fit between closely spaced rows. The existing fill and
activation behavior are unchanged. This addresses the spec's documented gap;
it is not a pixel-for-pixel copy of the pinned styling.

The showcase browser test now checks that the outline follows arrow-key focus
from an enabled row to a disabled row. That regression was added but not run in
this pass; browser rendering, contrast, and assistive technology remain
unverified for this change. Heading integration (including menu semantics and
naming in a popup), Escape and focus return, pinned caller key-handler
composition, and pointer/touch behavior remained open at that checkpoint.

## Checklist follow-up (agent-02)

- **Implemented:** A held press starting on an enabled heading-menu row follows hit-tested rows, skips dividers and disabled rows, and activates the enabled release target once. The web `onkeydown_capture` callback runs on the root; its cancellation and the menu's `onkeydown` cancellation are honored without letting a row's default prevention suppress menu keyboard handling. `NavHeadingMenuShowcase` supplies a large Acme Platform product switcher to `SideNavHeading` with Dashboard, Analytics, and Settings destinations. These use local fragments instead of the upstream app routes.
- **Verification only:** Size defaults, arbitrary width override, size inheritance, divider/custom content, root `onmounted` ref, and enabled/disabled keyboard handling were already present. The existing heading Popover supplies Escape and focus return; no menu-controlled open prop or second Escape handler was added. The focused cases in `tests/nav_heading_menu.rs` and `tests/nav_heading_menu.browser.mjs` cover these contracts plus capture/bubble/row cancellation, press highlight and release, and the named popup with actual navigation.
- **Blocked integration:** `src/side_nav/side_nav_heading.rs` and `src/top_nav/top_nav_heading.rs` are outside the assignment. Both currently wrap supplied content in another `NavHeadingMenu`, and neither provides a close/dismiss callback. The showcase supports keyboard entry from the existing wrapper, but the redundant role remains. The heading owners need to supply selection close in TopNav and collapsed SideNav, and outside-release dismissal in expanded SideNav without closing it on selection. The menu does not infer these policies from CSS classes or manipulate Popover state itself.

Browser and Rust tests have not run for this follow-up. Published visual comparison, touch/pen behavior (including scrolling when the menu overflows), cross-browser pointer behavior, and manual assistive-technology checks are open. The checklist remains open.
