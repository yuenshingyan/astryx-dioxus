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

## Blocked by file ownership

- `src/lib.rs` must re-export `TabListLayout` and `TabListOverflow` alongside `TabListProps` for typed use from downstream crates. This file is outside the assigned paths. The props already accept `"hug"`/`"fill"` and `"auto"`/`"scroll"`/`"visible"` directly.
