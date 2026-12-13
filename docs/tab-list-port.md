# TabList port

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/TabList/TabList.tsx` (`8513e9b8f3bbd84d720d535fffc12ccad6f01ac5`), its API docs and tests, `docs/specs/components/TabList/TabList.spec.md` (`02b0c34070a8dc3a980f162616fb492f387b3e44`), and the seven CLI templates under `blocks/components/TabList`. This pass follows the shipped `isFullBleed` API, not the spec's proposed `edge` migration.

## Implemented

- **01–02:** `layout` defaults to `hug`; `fill` grows tabs equally where their labels fit. `is_full_bleed` cancels the inherited inline container insets and pads the strip back by `max(inset − tab padding, 0)`. The surrounding layout still owns block-edge docking. The divider is outside the scroll mask; it reserves space below the tabs so same-size actions can align above it.
- **03:** `overflow` defaults to `auto`, which uses `scroll`. Scrolling reuses the existing overflow observer and native scrollport with fades and hover-pointer paging. Pointer controls are not tab stops and do not take focus. `visible` removes the controls and detaches overflow handling, but keeps list focus behavior. A new controlled selection is revealed even if focus is on a different tab; moving keyboard focus also reveals the focused tab.
- **04:** Explicit `role="tablist"` uses the tabs pattern, with the role and name on the strip and paging buttons outside it. Other explicit roles pass through without enabling the tabs pattern. Existing `TabListMode::Panels` still works when no role is supplied. Supply only `Tab` children and associate caller-rendered panels with `TabMode::Panel`. As with upstream production behavior, callers are responsible for not supplying unrelated markup.
- **07–13:** `examples/showcase/tab_list.rs` registers all seven named templates: Tab List, Fill Layout, With Actions, With Badge, With Icons, With Overflow Menu, and With Status Dot. It also includes a full-bleed and overflow-mode probe.

## Verification-only / pending coordinator checks

- **01, 04–06:** Controlled selection, shared size inheritance, roving focus, navigation `aria-current`, panel association and ignored links, `TabMenu` in navigation (and its omission in panel mode), and passive badge/icon/status slots already existed. The named menu shows curated options without replacing scroll handling. No child component was rewritten.
- **06:** The default token colors on `--color-background-surface` meet 4.5:1 when compositing the hover and pressed overlays. Rest/hover/pressed/selected ratios are **6.51 / 5.98 / 5.44 / 18.78** in light and **7.44 / 6.52 / 5.54 / 12.64** in dark. Applications with custom surfaces or themes must check their own contrast. Browser checks compare the actual rendered label and composited background in those states.
- Added SSR coverage in `tests/tab_list.rs` and browser checks in `tests/tab_list.browser.mjs` for semantics, sizing, bleed, overflow, curated options and contrast. The previous checkpoint verified panel roving focus in Chrome, but the new assertions, paint and cross-browser behavior were not run in this queue. Rust build/tests, browser checks and shared bundle regeneration are coordinator-owned. The component checklist is unchanged.

## TabList-closure-01 verification follow-up

- Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md` before extending coverage. Re-read pinned `TabList.tsx`; behavior already exists, so production Rust/CSS are unchanged.
- Added `tests/tab_list_closure.rs`: `all_sizes_inherit_and_selection_is_owned_by_the_list` checks all three inherited sizes and controlled selection precedence; `explicit_auto_and_scroll_have_the_same_server_contract` checks explicit auto/scroll, hug, and default divider/bleed omission.
- Added a caller-owned controlled showcase probe and `tests/tab_list_closure.browser.mjs`: asserts callback request without parent acceptance, external value acceptance without another callback, and selected-tab bounds inside the scrollport while another tab keeps focus. Existing `tab_list` suites cover fill, inline-only bleed geometry, visible mode, fades/arrows, and role semantics.
- Checks run here: standalone `rustfmt --check` on changed Rust files, `node --check tests/tab_list_closure.browser.mjs`, JSON parse and `git diff --check`. Cargo and Chrome were not run, per assignment; the coordinator must execute `tab_list` and `tab_list_closure` Rust/browser suites and shared checks.
- BLOCKED for pinned visual parity: no reproducible upstream reference captures with fixed viewport, fonts, theme and state, or executable output-image comparison are supplied. Existing browser geometry assertions are not visual parity evidence. No manual device or spoken-output checks are claimed.

### Integration assertion repair

- The coordinator's integration run failed `all_sizes_inherit_and_selection_is_owned_by_the_list`: its global `data-size="sm"` count included the two decorative paging icons. Scoped the assertion to the navigation wrapper and the two `data-tab-value` elements, asserting exactly three elements and the requested size on each. Paging icons retain their independent small size; production code is unchanged.
- Repair checks: standalone `rustfmt --check tests/tab_list_closure.rs`, evidence JSON parsing, and `git diff --check`. Cargo/browser suites remain unrun here as instructed; coordinator rerun required.

### Browser readiness repair

- The integration checkpoint `b92833aadea3389ee7f5bedd353a51fa525fd0ba` passed both focused Rust suites and `tab_list` browser checks, but `tab_list_closure` threw during its initial wait: the probe was not mounted yet. Made both probe-to-strip and strip-to-tab selector chains null-safe so the existing bounded readiness wait can poll until selection mounts. No production behavior, timing limit, or assertions changed.
- Re-read pinned upstream `TabList.tsx` and reviewed the saved source and recovery notes. Ran `node --check tests/tab_list_closure.browser.mjs` and a Node VM check of the actual initial wait expression: absent probe, absent strip, and absent tab return false; a mounted selected tab returns true. Evidence JSON parsing and `git diff --check` passed. Cargo and Chrome were not run; the coordinator must rerun the declared suites.

## TabList-closure-05 verification follow-up

- Reviewed the saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` TabList tests/showcase and recovery notes. Re-read pinned `TabList.tsx`, `TabList.spec.md`, and both `TabListShowcase` / `TabListTabsFillLayout` source templates and `.doc.mjs` metadata. The requested behavior is already present; production Rust, CSS and showcase code are unchanged.
- **05:** Existing `tab_list.browser` assertions check navigation Tab/TabMenu composition, passive badge/status/icon slots with no nested focusable controls, and matching top/bottom bounds of divided large tabs and the large Filter Button. These are geometry/semantics checks, not image comparisons.
- **06:** Existing `tab_list.browser` checks actual computed label/background contrast at rest, hover, pressed and selected in light/dark surface contexts. Added a narrow-width curated-menu regression: after shrinking the same navigation to 8rem, assert horizontal overflow and fades, `overflowX === 'auto'`, unchanged Home/Projects strip values, and exactly Analytics/Reports/Billing menu options. This proves the curated menu does not automatically absorb scrolling tabs.
- **07:** Added assertions for the Tab List heading and pinned Home/Projects/Settings labels, values and order; click all three values and assert a single `aria-current` marker follows caller-owned state.
- **08:** Added the exact Fill Layout heading, pinned value order, selection interaction and equal-width assertion after selection changes. Existing assertions check container fill, equal widths and a solid divider.
- Checks run: `node --check tests/tab_list.browser.mjs`, JSON parsing, and `git diff --check`. Cargo, Chrome and all runtime suites are unrun here by assignment; coordinator must execute existing `tab_list` Rust and `tab_list.browser` browser suites (the separate `tab_list_closure` suites remain declared for regression coverage).
- **BLOCKED — pinned appearance for 07/08:** no reproducible upstream reference captures or executable output-image comparison are available. Prerequisite: captures of the two pinned React templates with recorded viewport, device scale, browser, local font files, theme and selected state, plus an approved comparison tolerance and executable Rust-output image comparator. No DOM assertion here is presented as visual parity; no manual device or spoken-output checks are claimed. Parent closure stays with the coordinator.

### Closure-05 evidence suite-name repair

- Integration checkpoint `608efc3ec96718e1767b4de9bc1600701905282f` rejected the browser suite identifiers. Changed only the evidence array names to `tab_list` and `tab_list_closure`: the verifier appends `.browser.mjs` itself. Test assertions and production code are unchanged.
- Verified staged closure evidence with `python3 scripts/verify_queue_contribution.py --require-closure-evidence --list` and `git diff --check`; no Cargo, Chrome or background services were run. Pinned appearance prerequisites above remain blocked.

## TabList-closure-09 verification follow-up

- Reviewed the saved TabList tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and recovery notes before extending existing tests. Read pinned `TabList.tsx` and all four `TabListTabsWithActions`, `TabListTabsWithBadge`, `TabListTabsWithIcons`, and `TabListTabsWithMenu` `.tsx` / `.doc.mjs` templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected the current list implementation, showcase and focused tests; all four recipes already exist. Production Rust, CSS and showcase are unchanged.
- **09:** Extended `tab_list.browser` to assert the named recipe heading, pinned tab values/labels, action order/names, large divided sizing, both actions' alignment, inline-start tabs and inline-end actions in LTR/RTL, and controlled selection for each tab.
- **10–11:** Added per-tab count association (Inbox/error/5, Sent/no badge, Drafts/neutral/2), pinned icon-tab values/labels, decorative SVG paths preceding visible labels, and every tab's selection with exactly one current marker. Existing assertions cover passive slots with no nested focusable controls.
- **12:** Existing suite checks curated Analytics/Reports/Billing options and independent narrow-width scroll overflow. Added selecting every option, closing the menu, reopening with exactly that option checked, and returning to Home clearing the menu current marker. The menu is not automatically populated from overflowing tabs.
- Checks run: `node --check tests/tab_list.browser.mjs`, evidence JSON parsing, and `git diff --check`. No Cargo, Chrome, background service, manual device or spoken-output checks were run. Coordinator must execute declared `tab_list` / `tab_list_closure` Rust suites and `tab_list` browser suite on the combined commit.
- **BLOCKED — pinned appearance for 09–12:** no reproducible upstream captures or executable output-image comparator are supplied. Required: captures of the four pinned React templates with recorded viewport, device scale, browser, local font files, theme, selected/open-menu states, plus an approved comparison tolerance and executable Rust-output image comparison. Current geometry/DOM checks do not establish visual parity. Source inspection also shows the existing showcase's simplified Filter path and SVG sizing/cog-path details differ from upstream; no fidelity claim or production appearance rewrite is made without the comparison prerequisite. Parent closure remains coordinator-owned.

## TabList-closure-13 verification follow-up

- Reviewed the saved TabList showcase/tests at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md`. Read pinned `TabList.tsx` and `TabListTabsWithStatusDot.tsx` / `.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected current list/tab rendering and status-dot composition. The recipe already exists; production code and showcase are unchanged.
- **13:** Extended the existing executable `tab_list` browser suite to assert the exact With Status Dot heading; Production/production with success/Healthy in end content, Staging/staging with warning/Degraded, and Development/development without a dot, in pinned order. It asserts initial Production selection, clicks all three environments, verifies one current marker, and rechecks unchanged health associations after each selection. Existing nested-focusable assertions cover passive status slots. These are DOM/behavior assertions, not appearance comparisons.
- Checks run: `node --check tests/tab_list.browser.mjs`, evidence JSON parsing and `git diff --check`. Cargo, Chrome and runtime suites were not run by assignment; coordinator must run the declared suites. No manual device or spoken-output checks are claimed.
- **BLOCKED — pinned appearance for 13:** reproducible upstream reference captures and an executable Rust-output image comparison are missing. Required: captures of the pinned React With Status Dot template with recorded viewport, device scale, browser, local font files, theme and selected states, plus approved comparison tolerance and an executable output-image comparator. Parent closure remains coordinator-owned.

## Blocked by file ownership

- `src/lib.rs` must re-export `TabListLayout` and `TabListOverflow` alongside `TabListProps` for typed use from downstream crates. This file is outside the assigned paths. The props already accept `"hug"`/`"fill"` and `"auto"`/`"scroll"`/`"visible"` directly.
