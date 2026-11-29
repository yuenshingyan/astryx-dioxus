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

## Blocked by file ownership

- `src/lib.rs` must re-export `TabListLayout` and `TabListOverflow` alongside `TabListProps` for typed use from downstream crates. This file is outside the assigned paths. The props already accept `"hug"`/`"fill"` and `"auto"`/`"scroll"`/`"visible"` directly.
