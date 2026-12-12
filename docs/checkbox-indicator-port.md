# CheckboxIndicator port

## Pinned source

Verified the supplied `Indicator/CheckboxIndicator.tsx` (`ca8594e71c04c6a3a80c2e6a06e1b0ff9fe8546c`) and `CheckboxIndicator.spec.md` (`4ee206165fdfe84a0005be03f16516e6b454e1ab`) against the complete Git tree at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. Also verified the blobs for the owning `Indicator.doc.mjs`, `Indicator.stories.tsx`, `Indicator.test.tsx`, types and marker, `CheckIndicator`, `RadioIndicator`, `CheckboxInput`, `Spinner`, `isRenderable`, `mergeProps`, `themeProps`, theme tokens, `defineTheme`, registry, `useIndicator` and `useIndicatorFocusRing`. Also verified the CheckboxInput tests and indeterminate template and the theme target tests. The three named examples are inline in `Indicator.doc.mjs`; the pin contains no Indicator CLI templates.

## Contract and evidence

- The decorative span persists in all three states. The check SVG path and dash geometry match the source; CSS selects the visible mark. `sm` and `md` map to 20px and 24px; `md` and enabled are defaults. SSR covers all states and sizes, the canonical box/check/dash targets and owned data attributes. Prior Chrome geometry evidence for the unchanged base styles covers the empty box, 14px medium check and 10×2px small dash. The small mixed showcase renders the TSX example.
- The existing Rust slot maps rejected shallow React inputs to `None` at the call site (for instance, `is_loading.then(|| rsx! { Spinner { ... } })`). The component does not inspect a supplied `Element` or its descendants. SSR covers missing content, text, empty output and an empty wrapper. The showcase adds a decorative small Spinner using the inherited foreground.
- SSR confirms owned `aria-hidden`, no inherent role or tab stop, preserved `id`, `dir`, class and style, and a separate native checkbox with an associated label. Native attributes and `onmounted` are the existing Dioxus passthrough; there is no separate StyleX `xstyle` or React ref API. Replacement content must be decorative and non-focusable.
- The original scoped restyle used the canonical CSS target, the full-radius token, a 2px border and checked/disabled token paint. The BrandCheckbox demo uses direct composition, token paint, a single hidden root and children-first precedence. The single-selection demo contrasts checked/unchecked check and radio visuals; it does not change `CheckboxIndicator` states or substitute a theme registry.

## Integrated Chrome and offline source checks

PR #241 passed `tests/checkbox_indicator.browser.mjs` as one of eleven integrated Chrome suites, and passed full CI. The focused suite checked the state geometry, hidden attributes, Spinner precedence, and the scoped restyle's computed 2px border, rounded corners and distinct fills. It focused the native CheckboxInput programmatically, checked its associated label and the built-in indicator's solid outline, then used Space to check the input and update the indicator. It also verified that removing the demo's ancestor marker removes the hover fill, that reduced motion gives a computed `0s` transition, and that the check and dash computed colors differ from their box fills under Chrome forced-color emulation. These are DOM, interaction and computed-style checks, not speech, raster or upstream comparison results.

The offline source review rechecked the TSX, spec and family doc against the pinned Git blobs. The original demo's box rules matched the checkbox portion of the family restyle at the declaration level: full-radius token and 2px border, checked accent fill and border, and checked-disabled muted fill. At that point those rules only covered one showcase row; the pinned family example also restyles the radio box and dot.

## Queue follow-up

- **Owner interaction (04):** the enabled-row marker already exists in `CheckboxInput`. The host stylesheet now puts the outline and pointer-event rule on the single element immediately after the input, so the outline follows that element's radius without a built-in class. A fine-pointer press on the row, including the label, paints the control overlay without intercepting activation. CheckboxListItem's own press rules are unchanged.
- **Restyle an indicator (05–06):** one stylesheet-backed brand scope now applies the pinned declarations to standalone checkboxes and visuals inside CheckboxInput and RadioList. This uses the stable checkbox box and radio box/dot targets; it is not `defineTheme` registration. The canonical check/dash targets and existing forced-colors and reduced-motion treatment are unchanged.
- **Regression coverage added, not run here:** the browser test checks the real enabled-row hover tint and fine-pointer label press/release, native activation and blur, a class-independent outline on a substituted BrandCheckbox root with a different radius, and computed checkbox and radio styles in the shared theme scope. The substitution isolates the host CSS, not theme installation. SSR checks that the showcase uses labelled native owners and renders both radio options in the brand scope.

## Closure 05 evidence

The saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and the
current tree contain the same CheckboxIndicator implementation, showcase and
focused tests. `e4ded262` already supplied the shared checkbox/radio restyle;
no production or showcase changes were needed for this follow-up.

`tests/checkbox_indicator_closure.browser.mjs` overrides the inherited tokens
and checks both standalone and hosted box paint, radio box/dot styling, and
independent check/dash targets. It checks the BrandCheckbox token paint and
hidden Spinner precedence, the standalone check/radio comparison, and the
unchanged mixed checkbox. In Chromium forced-color emulation it compares each
mark's screenshot against the same box with only the mark hidden, requiring at
least eight pixels with 3:1 contrast; reduced-motion duration is checked
separately. These checks are queued, not recorded as passing here.

The same suite can capture and compare the indicator pixels against the
original React components and pinned theme declaration. See the
[reference build and capture instructions](../tests/fixtures/checkbox-indicator-closure/README.md).
Pinned raster comparison is blocked pending a self-contained
`CHECKBOX_INDICATOR_REFERENCE_HTML` generated from the locked upstream build.

## Verification only — open

- **Manual AT:** verify that the native owner is exposed and announced once by name and state (including mixed), and that the decorative marks and replacement Spinner are not announced separately. The Chrome suite does not exercise speech or mixed/busy owner announcements.
- **Visual:** run the closure 05 raster checks above. The separately assigned replacement-root outline comparison and device/browser coverage outside Chromium remain open.

## Implementation blocked by unassigned files

- **Full host press (04):** coarse-pointer press ownership, hold and release need registration and cleanup in `src/checkbox_input/sync_checkbox.js`; the new CSS only supplies the fine-pointer fallback.
- **Theme-installed BrandCheckbox (05, 07):** the registry needs theme scope integration in `src/theme/component.rs` and resolution in `src/checkbox_input/component.rs`. Checkbox consumers in `src/dropdown_menu/dropdown_menu_checkbox_item.rs` and `src/tokenizer/bottom_sheet.rs` also render the built-in visual directly. Direct composition already demonstrates the token-styled, hidden root and children-first replacement; it is not theme installation.
- **Radio visuals for single selection (08):** `SelectorWithOptions` now exists, but `src/selector/with_options.rs` emits the built-in glyph only for the selected option. The pinned example needs the same theme integration and a `check` resolver called for every row, selected or unselected. The existing side-by-side example illustrates the two shapes without changing the checkbox's three-state contract; it is not a themed Selector.

The coordinator runs focused SSR and browser tests and the shared checks.

```sh
SHOWCASE_URL=http://127.0.0.1:8122 node tests/checkbox_indicator.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8122 node tests/checkbox_indicator_closure.browser.mjs
```
