# InfoTip checkpoint

The checklist remains open. Compared the existing port and saved work (`71d7df5`) against Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `InfoTip.tsx`, the API docs, the component spec, the pin tests, `IconSize.stylex.ts`, and the three templates under `InfoTip/`.

## Implementation

- **01, 05:** The existing `IconSize` mapping supplies 12/16/20/24 px at a 16 px root, defaulting to `sm` for InfoTip. The upstream API has no color, placement, or style presets; metric definitions, permission notes, and field help vary the content, not the component styling.
- **02:** The component already requires plain-text content and resolves `@astryx.infoTip.label` when no nonblank caller label is supplied. Blank catalog translations now fall back to “More information” rather than leaving the button unnamed.
- **03–04:** The existing native button owns the name and pressed disclosure, and forwards host data attributes. The shared Tooltip controller owns hover and focus previews, promotion to a pin, dismissal, and the polite announcement. No new interaction or announcement path was added.
- **06–08:** The showcase already contains `InfoTipMetricDefinitions`, `InfoTipPermissionNotes`, and `InfoTipShowcase`, with the pinned titles, copy, and stack arrangements. Only a test selector was added to the compact example.

## Verification only

- `tests/info_tip.rs` covers all four size mappings and the default, text-only help, English and localized names (including blank translation fallback and a caller override), and closed-state attribute ownership.
- `tests/info_tip.browser.mjs` checks the rendered examples, default glyph size, Tab and hover previews, mouse and touch activation, Enter and Space, Escape, outside press, and focus leaving. It also checks that pinning keeps the hovered surface open and writes the help once to the live region. A DOM write does not establish what a screen reader actually speaks.
- The previous checkpoint recorded Chrome focus preview, Enter pin, second activation, and Escape, plus a mocked-DOM check of preview retention and one announcement request. This pass ran `rustfmt --check` on the changed Rust files, `node --check tests/info_tip.browser.mjs`, and `git diff --check`. Cargo and browser checks were not run here; runtime execution, rendered visual comparison, and spoken output remain unverified in this pass.

## Blocked items

No implementation blocker or out-of-scope file change was identified for 01–08. Spoken verification still requires a screen reader; the coordinator runs the shared checks. Registry artwork and the extended touch hit area from the broader upstream spec are outside these eight requirements.
