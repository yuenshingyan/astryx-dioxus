# TopNavHeading checkpoint

`src/top_nav/top_nav_heading.rs` ports the non-menu forms: static and linked logo-only identity, static text, whole-heading links, and independent destinations. Like the pinned source, product identity text does not create a page heading. Whole-heading and logo links use the shared link renderer and destination validation. Empty hrefs and destinations on omitted supporting lines do not create links or split the product link. A blank `logo_label` does not replace the product-name fallback on independent logo links or the link content's name in logo-only mode.

The grid keeps the logo at its natural width, truncates plain text, and lets independent links wrap. Unlike the pinned TopNavHeading, the whole-heading link puts trailing content in a sibling slot, matching SideNavHeading and avoiding nested interactive controls. Use passive artwork in a linked logo slot; move controls to the trailing slot. A logo-only link with decorative artwork needs a caller-supplied name.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `TopNav/TopNavHeading.tsx` (`cade0cf0f6a9c200097e3e9b364ab47e9cd93296`), the component spec (`6258af6ce95df71723c37f1250a212cb911e1800`), and both catalog templates. Both named examples now use the real `TopNav` heading slot instead of bare `nav` wrappers. Basic uses the pinned Neutral `viewColumns` mapping (`packages/themes/neutral/src/icons.tsx`, `0a1fd9830d30f6ae6e8f3241e3bc84995fdc0b86`) and its locked Lucide Columns artwork. Showcase uses the exact AppIcon path and `VStack` gap from the pin: a plain heading with NavIcon and a whole-heading link with bare AppIcon. The component, spec, API docs, templates and Neutral mapping were verified by Git blob hash against `/tmp/astryx-next/tree.json`.

At the earlier checkpoint, all five standard Rust checks and the SideNavHeading, Link, and showcase navigation browser regressions passed. Chrome AX showed the named logo link; separate layout/interaction assertions checked logo track sizing, narrow RTL truncation, wrapping independent links, and trailing focus. This was not raster or spoken-output evidence.

The focused SSR suite now also checks the native link boundaries, non-heading identity inside TopNav, label markup, renderer precedence, and rejected destinations. The updated Chrome suite checks the named examples inside the heading slot, DOM and AX semantics, and Tab and Enter on the product link and trailing button. It was syntax-checked only. Both templates still need a live comparison for paint, geometry and focus behavior before checking them off; no screen-reader speech check was run. The new constrained Workspace navigation example gives the integrator a real TopNav slot with all three linked lines and a trailing Badge to check FR1: fixed logo width, independently wrapping links that keep their longest word, and region wrapping before link clipping. Also check that plain text truncates first in a crowded bar.

## Closure assignment TopNavHeading-closure-01 (:01, :04)

Reviewed saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before adding tests. The saved heading implementation,
SSR suite and browser suite are unchanged in the starting tree; the saved tip's
own diff concerns Stack Toast verification, not TopNavHeading. Re-downloaded the
pinned component and spec; their Git blob hashes match the source hashes above.
No production changes were needed for the assigned content and click/keyboard
activation contracts. There is no finite style-variant prop in the pinned API.

Extended `top_nav_heading` SSR coverage with
`logo_slot_accepts_image_nav_icon_and_arbitrary_node_with_ordered_identity`
(image/NavIcon/arbitrary artwork, ordered suite/product/account/status, no menu)
and
`both_menu_modes_add_one_named_chevron_and_only_supplied_inline_destinations`
(no-href and three-href menu configurations, exactly one named SVG button and
only the supplied inline links). Existing assertions retain logo links, separate
line destinations and trailing Badge coverage.

Extended `top_nav_heading` browser coverage with physical pointer hits on the
no-href logo, both supporting lines and chevron, each followed by an open-state
assertion and Escape/focus restoration. A physical hit on the mixed row's end
padding verifies the non-link remainder opens the menu. Existing assertions check
title and badge hits, all four independent link destinations without opening,
28px automatic chevrons and keyboard menu opening.

Local checks: direct rustfmt (edition 2024), `node --check` and `git diff --check`.
Cargo and Chrome were not run, per assignment; executable suites are declared in
`docs/closure-evidence/TopNavHeading-closure-01.json` for the coordinator. No raster
comparison, manual device check or spoken-output verification is claimed. These
contract assertions do not establish pinned visual parity; earlier visual and
broader menu lifecycle boundaries below remain open for the parent closure.

## Closure assignment TopNavHeading-closure-05 (:05, :06)

Agent-08 reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and the recovery
notes before repeating work. That commit changes Stack Toast verification, not
these recipes. Re-read the pinned component, spec, both `.doc.mjs` files and both
`.tsx` templates from GitHub at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The current showcase already matches their composition; production code is
unchanged.

`tests/top_nav_heading_closure.rs` imports the actual showcase module and renders
it with a VirtualDom (needed for its signal). The Basic assertion checks one `/`
link enclosing the Columns artwork, NavIcon and product name inside the real
TopNav heading slot. The Showcase assertion checks plain-before-linked order,
no plain anchors/buttons, one linked home anchor, NavIcon only on the plain row,
and AppIcon SVG attributes/path plus text inside the link. These are content and
structure assertions, **not visual comparisons**.

The existing `top_nav_heading` browser suite now checks the three catalog roots,
link destinations, text, artwork and lack of nested focus targets; real Tab skips
the plain recipe, Enter activates the linked recipe, and pointer hits on Basic's
artwork and title activate its home anchor. A test-only click listener records
the destination and uncancelled default before cancelling navigation to keep the
showcase mounted. This verifies activation, not a destination page load.

Local verification: direct rustfmt (edition 2024), `node --check`, JSON parsing
and `git diff --check` only. Cargo and Chrome were not run, as instructed.
Coordinator suites: Rust `top_nav_heading_closure`, existing Rust
`top_nav_heading`, existing browser `top_nav_heading`.

**BLOCKED for pinned appearance (:05 and :06):** no reproducible upstream raster
captures for these two recipes are present in the worktree. Required prerequisite:
reference captures of both pinned templates with recorded viewport, DPR, browser,
Neutral theme, font readiness and default/hover/keyboard-focus states, plus a
coordinator-run browser capture/comparison of the corresponding Rust examples.
No raster comparison test or visual-parity claim is supplied without those
references. No manual device or spoken-output checks are claimed. Parent closure
remains with the coordinator.

## Queue agent-08 handoff

**Implemented (:04).** `menu` accepts renderable rows (normally `NavHeadingMenuItem` without a wrapper). Both modes add a 28px native chevron button. Its hit area covers passive row content, including a trailing badge; independent links and controls stay above that hit area. A lone product href stays inline when a menu is present, rather than enclosing the row. The shared `Popover` anchors to the row; it is nonmodal and delegates semantics and keyboard movement to `NavHeadingMenu`. Both menu modes have showcase examples. The trigger has a caller-overridable accessible name; the default includes the visible heading when present.

**Verification only (:01, :05, :06).** Existing logo, text, and trailing-slot APIs and both pinned named compositions were retained. SSR assertions cover an image, stacked identity text and a trailing badge with no trigger for an empty menu, plus the separate links, button and nonmodal menu markup with a lone product href. The browser regression adds real pointer hits on the title and badge, independent activation of all four links in the mixed fixture, chevron dimensions, keyboard opening and movement, and dismissal/focus return. SSR and browser tests were not run in this queue. Keep the checklist open: compare the two named templates live and review menu paint/overlap, narrow and RTL layout, focus rings, touch and screen-reader output manually.

**Outside the assigned activation boundary.** Full upstream hover hand-off, slide-to-select/dismiss and automatic close-on-selection are not provided by this port. A shared selection-to-close contract would require work in `src/nav_menu/nav_heading_menu.rs` and `src/nav_menu/nav_heading_menu_item.rs`; neither file is in this assignment. This does not block the click/keyboard activation boundary in :04.

```sh
SHOWCASE_URL=http://127.0.0.1:8149 node tests/top_nav_heading.browser.mjs
```
