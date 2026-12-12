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

## Tab-closure-01 review

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the tip itself changes Stack Toast verification, not Tab), `docs/queue-recovery.md`,
and the pinned `Tab.tsx`, `Tab.doc.mjs`, and `Tab.spec.md`. The existing Tab
implementation already covers the assigned behavior; no library code or CSS was
changed. `render_link` is the Dioxus adapter for upstream's custom link `as`.

Focused additions in `tests/tab.rs` assert selected/unselected tab stops, absence
of navigation `aria-controls`/`aria-selected`, the selected/default icon matrix,
empty-selected-icon fallback, hidden labels with icons, and actual passive Badge,
StatusDot and decorative Icon end slots (including optional-slot omission).
`tests/tab_closure.browser.mjs` uses the intentionally invalid navigation
`panel_id` showcase fixture to assert one development warning per mount, no
`aria-controls` before/after selection, and the hidden tab's accessible label.
It also rejects interactive descendants in the showcase end slots. This suite
requires a **development** showcase build and fails explicitly on a release build.
The existing `tab` browser suite retains the selected-star swap and the editor
strip's scoped edge-to-edge geometry and inherited light/dark color-scheme checks.
These are behavioral/geometry assertions, not a visual comparison.

Local checks: direct `rustfmt --edition 2024 --check` on the changed Rust files,
`node --check` on both Tab browser suites, and `git diff --check`. Cargo and browser
execution are intentionally delegated to the coordinator; no manual device or
spoken-output checks were performed. Suite declarations and requirement evidence
are in `docs/closure-evidence/Tab-closure-01.json`.

## Integration assertion repair

The coordinator's integration run at `7e835b80` passed five of six `tab` Rust
checks. `owning_list_controls_selection_and_hidden_labels_do_not_require_an_icon`
failed on the quoted `tabindex` expectation: Dioxus SSR emits the numeric
attribute as `tabindex=-1` (and `tabindex=0`), not a quoted string. Updated only
those two assertions to match numeric SSR serialization; selection, labels and
production behavior are unchanged. Direct rustfmt and diff checks were run;
Cargo and browser reruns remain coordinator-owned.

## Browser mount-wait repair

The coordinator's `9ab98eb2` integration run passed all six `tab` Rust tests
and the `tab` browser suite. `tab_closure` failed during its first poll because
`tab-navigation-diagnostic` had not mounted yet: optional chaining guarded the
tab result but not its root. The shared `waitFor` propagates evaluation errors,
so it never reached a second poll. Made the root lookup null-safe; the existing
selection predicate still requires the named tab to be selected before proceeding.
No production code changed. A browser-free Node regression evaluated the actual
suite predicate with an absent root, an absent tab, and mounted unselected/selected
tabs, asserting false/false/false/true without exceptions. `node --check` and
`git diff --check` also passed. Cargo and Chrome were not run, as requested;
the coordinator must rerun the declared suites.

## Tab-closure-05 review

Reviewed `AGENTS.md`, the recovery notes, and the saved Tab files at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (whose tip commit concerns Stack Toast).
Read pinned upstream `Tab.tsx`, `Tab.doc.mjs`, `TabShowcase.doc.mjs` /
`TabShowcase.tsx`, and `TabWithSelectedIcon.doc.mjs` /
`TabWithSelectedIcon.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The assigned behavior already exists; no production or showcase changes were needed.
The upstream TabShowcase recipe itself contains only Inbox with an info Badge;
Archive/status and disabled Drafts are additional local coverage, not faithful
copies of extra upstream recipe tabs.

Extended the executable `tab` browser suite to assert:

- **Tab:05:** the external tooltip's `data-tooltip-anchor` equals General's ID,
  it is a following sibling of the tablist, its end-slot SVG is decorative,
  and both `aria-controls` targets are real tabpanels with matching
  `aria-labelledby`. `assertPanels` checks selection and visibility in both
  directions. Existing checks retain focus-open popover and AX description
  coverage (not spoken-output verification).
- **Tab:06:** visible Inbox label, Badge count 3, Archive icon and StatusDot
  end slot, alongside existing controlled selection and disabled behavior.
- **Tab:07:** exact heading and Favorites/Recent labels, absence of a Recent
  icon, and `assertStar` comparisons of viewBox, pinned path data, fill,
  stroke and decorative semantics in selected/unselected/reselected states.

Existing `tab` Rust tests already exercise selected/default icon fallback and
passive Badge/StatusDot/Icon end slots; no duplicate Rust tests were added.
`node --check tests/tab.browser.mjs` and `git diff --check` passed locally.
Cargo, Chrome, device and assistive-technology execution were not performed;
coordinator execution of the declared suites is required.

**Pinned appearance for Tab:05–07 remains BLOCKED.** No reproducible pinned
reference captures or raster comparison baseline for these examples was found.
Prerequisite: captures of the pinned help recipe (both selected panels, tooltip
open/closed), TabShowcase, and selected-icon recipe (Favorites/Recent selected),
with recorded theme/tokens, light/dark modes, browser version, viewport, device
scale, fonts and capture procedure, plus an executable comparison of Rust
captures against those references under the same environment. The DOM, SVG
attribute and AX checks above do not establish visual parity.
Evidence and suite declarations: `docs/closure-evidence/Tab-closure-05.json`.

## Tab-closure-05 integration assertion repair

The coordinator's `ca2c4f06` run passed all six `tab` Rust tests, then failed
`tab` browser's help sibling assertion. The assertion confused the inner
`role="tablist"` strip with the outer `.astryx-tab-list` root, which also owns
paging controls. The showcase already renders Tooltip after the outer root.
Updated only the browser predicate to compare that root's parent and document
order and reject containment within the whole root. External anchor, decorative
SVG, focus/description and panel assertions remain unchanged; no production
code was changed.

A browser-free Node regression evaluated the actual updated suite predicate:
it accepts a Tooltip following the outer root and rejects a Tooltip nested in
that root, preceding it, or anchored to another tab.
`node --check tests/tab.browser.mjs` and `git diff --check` passed. Cargo and Chrome were not
run; coordinator reruns of the declared `tab` suites remain required. The
missing pinned reference captures/raster comparisons described above remain
blocked; this repair does not claim visual parity.

## Blocked

**Tab:04 pinned appearance remains BLOCKED.** Prerequisite: reproducible reference
captures of the pinned `Tab.doc.mjs` “Underline the whole tab in one strip”
example (selected App.tsx and styles.css, inherited light and dark modes), recording
theme/token setup, browser version, viewport, device scale, fonts and capture
procedure, followed by an executable raster comparison against the Rust editor
strip under the same environment. No such captures or pixel comparison baseline
were found in this worktree. DOM/geometry checks cannot close appearance parity.
The scoped `inset-inline: 0` theme override remains best effort, not a guaranteed
theme target property. The stylesheet theme and external DOM anchor APIs are
existing Dioxus adaptations rather than newly introduced StyleX or React refs.
