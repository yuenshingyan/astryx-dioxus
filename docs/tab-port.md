# Tab checkpoint

Sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TabList/Tab.tsx` and `Tab.doc.mjs`, `docs/specs/components/TabList/Tab.spec.md`, and the CLI `TabShowcase` and `TabWithSelectedIcon` templates.

## Implemented

- **Tab:01:** `is_label_hidden` uses `label` as the accessible name and omits visible label text even when no icon is rendered. The default still renders a visible label.
- **Tab:02:** `panel_id` links caller-owned tabpanels. In navigation mode it has no effect and warns once per mount in development. Standalone `TabMode::Panel` and the legacy `TabMode::Panel { panel_id }` spelling still work; an owning `TabList` decides the pattern.
- **Tab:04–05:** “Underline the whole tab in one strip” uses a nested stylesheet theme for the editor navigation strip. It inherits the showcase's colors and uses a scoped `inset-inline: 0` override, not an API guarantee for the indicator target. “Describe a tab with help text” anchors the sibling Tooltip to the tab's DOM element using the existing `TooltipHandle` trigger ID (the Dioxus equivalent of the example's React ref). The strip holds only tabs, the info icon is decorative, and each tab points to its panel.
- **Tab:06–07:** The Tab showcase puts its Inbox badge in a controlled list with default icon/status examples. “Tab — Selected Icon” uses the upstream outlined/filled star and Favorites/Recent states.

## Verification-only and open checks

- **Tab:01–03:** Matching `value` against the owning list, button/anchor/custom link rendering, suppressing links in the tabs pattern, selected-icon fallback, and passive end slots were already implemented. Keep interactive content out of `end_content`.
- `tests/tab.rs` covers controlled selection over local flags, default and hidden labels (including no icon), native/custom anchors, panel-button semantics and link suppression, and fallback icon/end content. `tests/tab.browser.mjs` checks keyboard activation and disabled behavior, icon swapping, scoped underline geometry and color-scheme inheritance, the external tooltip and its accessible description, and panel switching.
- Coordinator verification remains open: Rust tests, browser checks, and regenerated CSS. Manually confirm the navigation diagnostic in a development build, tooltip announcements in assistive technology, and visual parity of the indicators, star and tooltip in light/dark themes. Touch feedback remains outside this assignment.

## Blocked

No in-scope behavior is blocked. The examples use the port's existing stylesheet theme and external DOM anchor APIs rather than introducing StyleX or React refs.
