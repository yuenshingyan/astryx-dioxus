# Divider implementation and verification

## Baseline and owners

Pinned authority: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Rechecked all 13 Divider blobs against the pinned Git tree: `packages/core/src/Divider/{Divider.tsx,Divider.doc.mjs,Divider.test.tsx,index.ts}`, `docs/specs/components/Divider/Divider.spec.md`, and all four Divider template implementations and their metadata. Card, Section, Stack/StackItem and the shared container style owners were inspected before reproducing example framing.

`src/divider/` owns Divider, orientation, open variant names and label adaptation. Divider consumes the original inherited container-padding protocol; it does not publish container insets, relocate shared layout infrastructure, or invent a combined context. Shared tokens/styles remain in `assets/astryx.css`. No dependencies, diagnostic suppressions or breaking existing Rust APIs were added.

## Public contract

- `DividerOrientation`: Horizontal (default) or Vertical. The root reflects the actual visual axis in data-orientation.
- `DividerVariant`: an open validated name, default Subtle, with Strong as the other built-in. Subtle uses color-border; Strong uses color-border-emphasized, at the same border-width. Custom names are reflected unchanged. The constructor rejects empty/non-ASCII-identifier content without silently rewriting it.
- `DividerLabel`: optional Empty (default), Text, Number or Rich content. Plain strings/numbers/rich elements convert at the builder. Booleans and empty strings omit the label; numeric zero survives; whitespace and opaque rich containers are shallowly renderable. Rich descendants are never flattened or inspected. Integers retain exact decimal precision without f64 conversion; floating scalar presentation preserves zero/non-finite/exponent boundaries.
- Without a label there is one rule; with a label there are two rules around one wrapper. The label uses supporting text in secondary color, with spacing-3 padding on the separator axis. Vertical labels get block padding, not inline padding.
- The root defaults to separator role and matching aria-orientation. A visible string or rich label names it through a stable aria-labelledby relationship. Explicit aria-labelledby wins, then explicit aria-label, then the generated relationship. An unlabelled separator is unnamed; explicit empty names remain caller-owned native input.
- Native attributes, class/style (the native CSS adapter for `xstyle`), root ref through onmounted, and additional native event builders reach the root. Named and spread mounted callbacks compose on the same root when supplied together. ARIA naming uses the same scalar value for precedence and forwarding, including numeric attributes and explicit empty strings; `AttributeValue::None` is absent. Explicit caller role and aria-orientation override semantic defaults. Data-orientation/data-variant remain component-owned visual theme state.
- IsFullBleed is a Rust `is_full_bleed` bool. Horizontal consumes logical inline-start/end inset; vertical consumes block-start/end. Negative margins and added width/height use the same two per-edge values. Missing variables resolve to zero. Asymmetric values, RTL and post-mount CSS changes require no component measurement.
- Rule segments add no role/name/focus target. Divider creates no Tab stop, interaction, live region, browser bridge, listener, observer, request, effect or timer. Its sole ID hook matches the original stable label-ID responsibility; caller-supplied native listeners remain caller-owned.

The aggregate `.astryx-divider` target reflects orientation/variant. Internal line/label classes implement anatomy; they are not newly invented public theme targets or a stable part API. Shared base/theme CSS layering supports existing token overrides without reorganizing other component CSS.

## Authoritative contract versus source gaps

The pinned spec explicitly records two current implementation gaps:

1. **Caller semantic overrides (FR2/FR6):** the authoritative contract says explicit role/aria-orientation must reach the root, even when contradictory to the visual orientation. The React implementation overwrites them. This new Rust port follows the authoritative rule, with dedicated SSR/browser assertions, rather than reproducing the implementation bug. Defaults and all original examples remain identical.
2. **Unmatched custom variant paint (FR3/OQ2):** the requested custom name is reflected, but unmatched inner rules have no built-in paint. The spec leaves the fallback/painting-part decision open to human API review because a subtle fallback may cover an existing themed root background. This port preserves and tests that source behavior instead of closing the axis, choosing a fallback, adding a new public paint variable or adding public Rule/Label targets (OQ1). Use built-ins for reliable component-owned paint. Resolving custom-rule paint remains separate approved design work, not an implemented fallback or a passing visibility claim.

## Original examples and native framing

`examples/showcase/divider.rs` ports all four named patterns:

- **Divider — Variants / DividerShowcase:** 500px maximum-width column, subtle, strong and `or`.
- **Divider — Full Bleed:** exact order summary content, two edge-to-edge rules.
- **Divider — Variants / DividerVariants:** the separate 400px sign-in comparison Card, labelled alternative and strong rule.
- **Divider — Vertical:** Revenue/Users/Conversion values and supporting text, two stretched auto-height separators.

Native showcase-only article/section/stack markup reproduces required geometry. It is not a placeholder reusable Card/Section/Stack port and does not complete those migration checklists. Neutral publishes 12px container inset; a default Card draws a 1px border inside it, leaving **11px CSS padding + 1px border**, while full bleed still consumes **12px**, reaching the Card's outer border edges. A transparent Section adds 12px outside the Card. The Vertical template is intrinsic (398.4375px Card at the captured viewport), not forcibly 400px; StackItem fill uses grow with auto basis rather than equal zero-basis columns.

The sign-in note and all three metric captions now explicitly request secondary ink like the pinned templates (also the current Text supporting default). The native reference frames retain the captured inset publication; a separate real Section/Card composition exercises Divider against Card's corrected padding publication without changing the frozen comparison. Additional cases exercise zero/boolean/empty/rich labels, explicit names/references/semantic overrides, root ref/events, dynamic label removal/restoration, custom names, both labelled axes/weights, asymmetric horizontal/vertical bleed in LTR/RTL, absent inset and live CSS inset changes.

## Appearance evidence

`tests/fixtures/divider-neutral-reference.json` selects contract-relevant measurements from an actual catalog capture: all nine original controls, light/dark, at 1200×1600/DPR1, Chrome 157.0.8103.79. The catalog reports Core v0.7.16; it is not asserted identical to the pinned commit. The unrelated site-footer divider is excluded. No replacement controls were injected into the catalog.

Tests use the same DOM metric function for source and local frames, comparing the default attributes/naming relationship, root/rule/label geometry and paint, flex alignment, logical margins/padding, typography and first font family, native frame sizes/insets/backgrounds, and relative offsets from layout/Card/Section content and borders. Generated IDs, page coordinates, documentation chrome, unused font fallback stacks and no-op global reset styles are not golden public contracts. Numeric geometry permits one native layout unit (1/64px); other selected values match exactly. Rule-width asymmetry of one layout unit is native flex rounding. The tests use frozen evidence, not live services.

## Verification

Run the five standard project checks plus:

```sh
node tests/divider.browser.mjs
node tests/button.browser.mjs
node tests/button_group.browser.mjs
node tests/icon_button.browser.mjs
node tests/link.browser.mjs
node tests/spinner.browser.mjs
node tests/badge.browser.mjs
node tests/spinner_rotor.browser.mjs
node tests/announcement.browser.mjs
```

Use the existing [Chrome/CDP setup](button-port.md#browser-checks). CDP_URL and SHOWCASE_URL can override defaults; rebuild the watch-disabled showcase before running browser tests.

SSR/unit tests cover all 48 built-in axis × weight × bleed × label cases, scalar skip/zero/rich/large-integer behavior, floating presentation, stable/unique reference IDs, explicit naming and semantic precedence, native ref/event/style inputs, protected target metadata, invalid/open variant names, dynamic label updates and None-valued reference inputs. The FR2/FR6 follow-up adds SSR coverage that unset `role` and `aria-orientation` retain the separator role and visual orientation on a labelled vertical Divider, alongside the existing explicit-override test. Browser checks add actual AX names/orientation, all nine original light/dark controls and native frame geometry, no extra rule semantics/press/focus/live machinery, root callbacks, both labelled axes, logical/asymmetric/changed/absent inset, narrow/mobile Card edges, theme thickness/paint, custom source gap and forced-color semantic exposure. Existing six component suites and two renderer-boundary suites remain regression checks.

## Contrast and remaining verification boundaries

`node tests/divider.contrast.mjs` (optional --json) audits 16 core/Neutral × light/dark × page/surface × subtle/strong contexts. **16/16 rules are below the conditional 3:1 line target; 0/16 secondary labels are below 4.5:1.** Orientation and full bleed do not change paint. The line threshold is required when the line is necessary to understand grouping; a purely decorative separator is not automatically an essential boundary. If a product relies on these lines, strengthen border tokens in its theme.

The audit intentionally exits 1 and retains the original palette under the existing source-fidelity decision, not a blanket accessibility-compliance claim. Custom/unmatched paint, arbitrary rich labels and caller backgrounds remain caller-owned. Forced-color testing establishes continued separator semantics/name, not certification of essential line visibility in every system palette. Actual screen-reader delivery, physical devices, Safari and Firefox remain unrun. Custom paint/part OQ1/OQ2 remain upstream human design questions; no remediation policy is invented here.

## Follow-up checks

`cargo fmt --check`, `python3 scripts/bundle_styles.py --check`, and `node --check tests/divider.browser.mjs` passed. The assigned Cargo slot ran `cargo test --locked --test divider --example showcase`: all 11 Divider tests passed and the native showcase test target compiled (zero tests). The contrast audit reproduced the expected nonzero result below the conditional rule target. No live browser, preview, WASM build, full tests, or all-target Clippy run was performed for this follow-up.

## Integrator handoff

### Divider:08 — Verification only, pending coordinator run

The root callback composition, scalar naming, both bleed axes, and all four named examples already exist. No component or fixture changes are needed for this rerun. Run `node tests/divider.browser.mjs` against the integrated showcase. It compares all nine controls in both light and dark with the unchanged frozen capture and checks the four supporting captions/notes use secondary ink. The capture is published-catalog evidence, not a pinned raster comparison.

The script checks AX name and orientation on each specific separator root, including numeric `aria-label` and `aria-labelledby` with an integer reference. Both mount callbacks must report the exact `#dv-native` DOM node (checked with `isSameNode`) once each, regardless of report order; clicking the root must add exactly one native event without replaying either mount callback. In the separate real Section/Card examples, the browser test measures the applied asymmetric padding and checks that both RTL bleed roots and their rules reach the **inside** of the 2px Card border without adding scroll extent. The frozen catalog frames instead reach the outer border edge. `tests/card.browser.mjs` remains a separate Card padding/context regression suite.

### Divider:09 — Manual verification and design approval pending

1. On the integrated showcase, use a screen reader's reading or browse mode, not Tab, to move through **Divider — Full Bleed** from “3 items” through “Shipping” and through the **Variants (card comparison)** from “Sign in with email” through “Sign in with SSO.” Record how each separator is announced in context. The full-bleed separator has no name; the sign-in separator is named “or.”
2. Read through **Divider — Vertical** from Revenue through Users and Conversion, and through the zero, rich, and caller-named cases in **Labels, naming and native root inputs**. Note whether separator boundaries, names, and orientation are spoken, whether the two rule segments produce duplicate stops, and whether keyboard Tab skips the static separators. Compare the visible “Visible” labels with the explicit names “Caller name,” “73,” and “Numeric reference.”
3. Record the browser, OS, screen reader, versions, navigation mode, and actual announcements (including omissions). Speech varies with mode and verbosity; a DOM or AX pass is not a speech result.

`tests/divider.browser.mjs` checks the AX role, name, and orientation of both full-bleed separators and both separators in the vertical metrics example. It checks that the rule segments in the labelled sign-in, full-bleed, and vertical examples are either ignored by AX or generic, unnamed, and not focusable. It sends Tab and Shift+Tab between the theme switch and the label toggle to check that the intervening separators do not take focus. The coordinator's isolated Chrome run passed these checks. They do not substitute for the screen-reader record above.

No live browser or assistive-technology run was performed by agent-02. FR3/OQ1/OQ2 remain blocked until the component owner decides whether Rule or Label gets a stable public target and whether the custom variant axis closes or stays open with an approved fallback and paint owner. The browser assertion that `custom-rule` is reflected and both rule segments remain transparent documents the existing gap; it does not resolve it. The contrast audit still intentionally exits 1 for 16/16 conditional essential-rule findings. Use stronger theme tokens where the line is needed to understand grouping; neither baseline fidelity nor this follow-up certifies essential-rule contrast.
