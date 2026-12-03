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

## NavHeadingMenu-closure-01 audit

Read `docs/queue-recovery.md` and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before making changes. That
commit changes Stack Toast verification routing, not NavHeadingMenu; there is
no menu patch there to repeat. Re-read pinned `NavHeadingMenu.tsx`,
`NavMenuContext.tsx`, `NavHeadingMenuItem.tsx`, both heading implementations,
and `docs/specs/components/NavMenu/NavHeadingMenu.spec.md` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

The size minimum, override ordering, size context, custom children, keyboard
movement and activation already exist. No reusable component or CSS was changed.
The showcase adds a focused size matrix and enabled/disabled callback counter.
`tests/nav_heading_menu_closure.rs` asserts all three inherited sizes, default
sibling isolation, owned roles/tab indexes, custom content, and arbitrary minimum
precedence for each size. `tests/nav_heading_menu_closure.browser.mjs` compares
computed minima (160/200/240px and a 123px calc override below the large minimum)
and row block/inline padding (4/8, 8/8, 12/12px), then asserts exact callback counts
for Enter/Space, disabled click/key inertness, wrap, Home/End and disabled-row
typeahead. Existing `nav_heading_menu` browser coverage retains heading Escape
close/focus return and link activation checks. These are behavior/geometry tests,
not image comparisons or proof of pinned appearance.

**BLOCKED — NavHeadingMenu:03:** The menu has no controlled open prop, as required,
but neither heading supplies a selection-close context. Completing the contract
requires permission to change `src/side_nav/side_nav_heading.rs` and
`src/top_nav/top_nav_heading.rs`, and coordination of their close/dismiss
providers with the upstream-owned NavMenu contexts. TopNavHeading and collapsed
SideNavHeading must supply selection-close; expanded SideNavHeading must not.
Do not replace that policy with DOM/class inspection or unconditional dismissal.
Both heading owners also still wrap supplied NavHeadingMenu content in a second
menu. The existing expanded SideNav showcase does not prove collapsed/TopNav
selection-close policy.

Checks run here: direct rustfmt (edition 2024) for the two added/changed Rust
files, Node syntax check for the new browser suite, and `git diff --check`.
Cargo and Chrome were deliberately not run per assignment; all declared Rust and
browser suites await coordinator execution. No reproducible pinned appearance
captures/comparison are supplied, so visual parity remains unverified. No manual
device or spoken-output checks are claimed. Parent closure stays with the
coordinator.

## NavHeadingMenu-closure-05 audit (agent-02)

Re-reviewed recovery notes and `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
that saved commit only changes Stack Toast test routing, with no menu work to
recover. Read the pinned `NavHeadingMenu.tsx` (blob
`ecd02fa5d4f201937c1daa59a586b337f26eb00b`), `NavMenuContext.tsx`, menu spec,
and SideNavHeading dismissal providers. Also retrieved the pinned
`NavHeadingMenuShowcase.tsx` (`d2fb516fe29edc70c818945321dbf6a3abd37374`)
and its template doc (`ee101d1c4c5e26c9df954f5af85d7373ebc83acd`) directly
from revision `476a3153417dbf75c565f7df05b0784e94ddd59e`.

No reusable production component or CSS changed: hit-tested held selection,
capture cancellation tracking, supported bubble-handler composition, mounted
root ref, and the large SideNavHeading product-switcher recipe already exist.
Added test-only key observations to the inline fixture, then extended
`nav_heading_menu.browser.mjs` to assert non-cancelling capture/bubble callbacks
alongside ArrowDown movement, bubble delivery after capture cancellation,
release highlight cleanup, release-target hit testing without an intervening
move event, exact action counts, and outside-release inertness/cleanup. Its
existing assertions retain capture/bubble cancellation, descendant cancellation,
root mounted ID, enabled/disabled slide highlighting, and Escape focus return.
The popup assertions now navigate all three local destinations and assert that
the expanded SideNavHeading stays open after selection.

`named_showcase_supplies_large_product_switcher_to_side_nav_heading` in
`nav_heading_menu_closure.rs` renders the actual named showcase and asserts Acme
Platform's menu trigger, the named large menu and three large menuitem rows,
Dashboard/Analytics/Settings hrefs, and matching local destination IDs. This
verifies the recipe, not visual parity. The template doc names precisely this
SideNavHeading product-switcher composition.

**BLOCKED — NavHeadingMenu:05 (outside-release dismissal):** the current JS
outside-release branch only clears highlighting and blurs; no callback is
available. `SideNavHeading::HeadingMenu` owns `is_open` but supplies neither
upstream close nor dismiss context. Prerequisite: coordinator authorization to
edit `src/side_nav/side_nav_heading.rs` and, for the complete heading-host
contract, `src/top_nav/top_nav_heading.rs`, and agreement to port the separate
upstream-owned close/dismiss providers under `src/nav_menu/`. Expanded SideNav
must dismiss on outside mouse release without closing on row selection. No DOM
class inference, synthetic Escape, or direct Popover manipulation was added.
The new outside-release test verifies no activation, not dismissal.

Pinned appearance remains **unverified** for the showcase (:08): there are no
reproducible pinned reference captures or image-comparison assertions for this
menu. Prerequisite for a visual claim: pinned reference captures with recorded
viewport/theme/font/state and an executable pixel comparison against the Rust
render. DOM, computed geometry, and href assertions are not substitutes.

Checks run: direct rustfmt (edition 2024) on the changed Rust test and fixture,
Node syntax check of `nav_heading_menu.browser.mjs`, JSON validation, and
`git diff --check`. Cargo and Chrome were deliberately not run; the declared
Rust/browser suites require coordinator execution. No manual device or spoken
output checks are claimed. Parent closure remains with the coordinator.
