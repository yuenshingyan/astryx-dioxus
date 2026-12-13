# CheckIndicator port

## Pinned authority

Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Indicator/CheckIndicator.tsx` (`9903cf1c`), `docs/specs/components/Indicator/CheckIndicator.spec.md` (`26ef6d4e`), the owning `Indicator.doc.mjs` (`baeea1c0`), and `types.ts` (`17ae1ae6`). The supplied source and spec matched the Git blob IDs in the complete pinned tree. That tree contains no standalone CheckIndicator CLI template. It does contain `apps/storybook/stories/Indicator.stories.tsx` (`45630bdd`), with direct state, size, disabled and busy-slot examples; the three family recipes are inline in the family doc.

Also verified against the pinned tree: `isRenderable`, `mergeProps`, Icon rendering/sizing/registry and `defaultIcons.tsx` (`8bd4b70b`), theme tokens, Spinner, RadioIndicator, the indicator registry and hook, `defineTheme`, Selector, and the upstream indicator, registry and theming-target tests. The pinned comparison images are `.github/visual-baseline/shots/core-indicator--all-states__neutral-{light,dark}.png` (light `62d78fcb`, dark `280dbc13`). Both PNGs were hash-verified and inspected offline: the CheckIndicator row has a blank unchecked cell and a bare check in the checked cell, dark on light and light on dark. The fixtures do not show disabled, replacement, or theme-provided artwork. No matching port raster was available for comparison.

## Supported standalone contract

- The required enum has exactly two states. Unchecked without a replacement renders nothing. Checked uses the shared Icon root without a CheckIndicator wrapper or new theme target. The local default check now uses the pinned `defaultIcons.tsx` path and stroke. The global `check` icon entry can override that artwork, not the indicator component or its unchecked behavior.
- Both sizes resolve to the small Icon box (one rem); Medium and enabled are the defaults. The glyph and reserved replacement box use `--color-accent` / `--color-icon-disabled`. Disabled is visual only.
- The Rust shallow slot choice is `Option<Element>`: map nullish, boolean and empty-string slot inputs to `None`; pass `Some` for actual replacement elements, including empty-rendering elements or containers. The port deliberately does not inspect an `Element`'s descendants. The reserved one-rem span is used before testing selection, so a pending visual works in either state.
- Class, inline style and neutral native attributes/callbacks go to the rendered root, with `aria-hidden` enforced on both branches. The component introduces no role, name, tab stop or keyboard behavior. Keep focus props and interactive content out of the hidden subtree. The native button demo owns the accessible name, pressed/busy state, and activation; its small indicator is mounted in either selection state and can swap in a decorative, inherit-shade Spinner.

## Named recipes and source examples

The [CheckIndicator showcase](../examples/showcase/check_indicator.rs) labels the existing small selection example and links to the existing family demos instead of duplicating them.

### Restyle an indicator (the common path) — verification only (06)

Use one scoped set of author CSS rules over the stable family targets. The [CheckboxIndicator showcase](../examples/showcase/checkbox_indicator.rs#L9) already demonstrates the pin's recipe: round the checkbox with `--radius-full`, use a 2px border, paint checked fill and border with `--color-accent`, and give checked+disabled fill precedence with `--color-background-muted`. The same scope sets a 2px radio border and 2px dot radius. It applies to standalone indicators and to indicators inside `CheckboxInput` and `RadioList`. This is the stylesheet-backed Rust equivalent, not a Rust `defineTheme({components})` call. CheckIndicator has no chrome target; style the host target or the shared Icon root if only the check glyph needs a style change.

The existing `tests/checkbox_indicator.browser.mjs` checks the computed styles across these placements. Port-to-upstream visual comparison for the recipe is still open.

### Replace an indicator with your own component — direct demo verified by inspection; theme registration blocked (07)

The same showcase already composes `BrandCheckbox` with a checked star and with pending content in its place. The upstream replacement receives the family's `state`, `size`, `isDisabled`, and `children`; the checkbox family also has an indeterminate state, unlike check/radio. Use one `aria-hidden` root, leave state, focus, and semantics with the host, and use theme tokens for paint, radius, and border width. The root's radius is what the host's indicator focus outline should follow. In Rust, use `Option<Element>` for the shallow slot: `Some` wins before looking at state (even if the element renders nothing), while `None` falls back to the state mark. The existing checkbox browser test checks the star and pending branches. Neither direct composition nor filling CheckIndicator's slot registers a component through `defineTheme({indicators: {checkbox: BrandCheckbox}})`.

### Use radio visuals for single selection — theme behavior blocked (05, 08, part of 09)

```tsx
import {RadioIndicator} from '@astryxdesign/core/Indicator';

defineTheme({name: 'brand', indicators: {check: RadioIndicator}});
```

Under the brand theme, upstream Selector resolves `useIndicator('check')` and renders the result for **every** option with `state={isSelected ? 'checked' : 'unchecked'}`, `size="sm"`, and the option's disabled state. The default check draws nothing in the unchecked state; radio draws an empty circle. A host selection guard would prevent that. The direct radio showcase illustrates the unchecked circle, not a theme-wide override.

### Small checked/unchecked source example — verification only (part of 09)

The showcase's native button already passes the conditional state and `IndicatorSize::Small` unconditionally to CheckIndicator. The button owns focus and pressed/busy semantics. The focused browser test asserts the small Icon root, absence when unchecked, and that clearing pending while still unchecked removes the replacement rather than reintroducing a mark. It also checks that the new recipe links resolve. These follow-up assertions have not been run in a browser.

## Blocked integration paths

- `src/theme/component.rs` and `src/theme/mod.rs` need the theme definition/nearest-theme plumbing for indicator component overrides. The artwork registry cannot fill this role. If the shared resolver is exposed as a public API, `src/lib.rs` also needs its re-export.
- `src/selector/with_options.rs` currently creates a conditional inline `Icon`; `src/tab_list/tab_menu.rs` also only mounts its check in the selected branch. They need to resolve the named visual and call it in both states; a change to standalone CheckIndicator would not fix those hosts.
- The theme-installed checkbox recipe needs a consuming host such as `src/checkbox_input/component.rs`, which currently renders the built-in visual directly.

These paths are outside this assignment. The upstream code shown in the showcase is a source example, not a working Rust theme registration. The checklist stays open.

## Closure follow-up: CheckIndicator-closure-05

Reviewed the saved result at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md` before changing files. That commit only repairs the Stack Toast verifier target; it contains no CheckIndicator recovery patch. Re-read the pinned `CheckIndicator.tsx`, `RadioIndicator.tsx`, `Indicator.doc.mjs`, and `useIndicator.ts` from `meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production code is unchanged. `tests/check_indicator_closure.rs` adds:

- `direct_radio_substitution_keeps_both_states_and_replacement_priority`: the full two-state, two-size, enabled/disabled matrix asserts persistent radio roots, dot only when checked, reflected size/disabled state, pending content instead of either built-in mark, decorative roots and no control semantics. This is direct substitution, **not** global theme resolution or proof of unconditional mounting by production hosts.
- `recipe_examples_name_the_family_paths_without_claiming_theme_installation`: renders the actual showcase and checks the named family recipes, their links, the radio mapping source, pending-first guidance, and the explicit theme-installation limitation.

Existing executable suites remain `check_indicator` (Rust and browser) and `checkbox_indicator_closure` (browser). The latter's `assertThemeTargets` varies inherited tokens and checks the family restyle and BrandCheckbox pending-first branches; `assertDirectSingleSelectionExample` checks both radio states. Its raster comparison requires `CHECKBOX_INDICATOR_REFERENCE_HTML` from a locked upstream build and compares captured RGBA pixels, rather than treating these DOM checks as appearance proof. No reproducible reference render for the assigned recipes was supplied here, so pinned appearance is still BLOCKED, not verified.

Requirements 05/08 remain BLOCKED on permission to edit theme registration/resolution in `src/theme/` and host wiring in `src/selector/with_options.rs` and `src/tab_list/tab_menu.rs`. Inspection still finds `is_selected.then(...)` around an inline Icon in Selector, not a resolved indicator mounted for every option. Requirement 07 additionally needs the family consumer wiring (including `src/checkbox_input/component.rs`) to install BrandCheckbox through the theme rather than direct composition. Requirement 06's scoped CSS adaptation exists, but actual `defineTheme({components})` recipe installation needs shared theme target override support outside this worktree's allowed paths. No new API or ownership adaptation has been introduced without approval.

Local checks: direct rustfmt and `git diff --check` passed; `node --check` passed for `check_indicator.browser.mjs` and `checkbox_indicator_closure.browser.mjs`. Cargo, browser execution, captures, manual device checks, and spoken output were not run. The coordinator must execute the declared suites; no closure or appearance parity is claimed by this follow-up.

## Closure follow-up: CheckIndicator-closure-09

Reviewed the saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only), recovery notes, and the existing closure-05 tests before repeating work. Re-read the cached pinned `CheckIndicator.tsx`, `Indicator.doc.mjs`, `RadioIndicator.tsx`, and `useIndicator.ts`; their Git blob hashes match the tree at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

No production changes: the showcase already passes the selection expression and Small size to the indicator unconditionally. Added `small_selection_source_example_renders_the_actual_showcase_host` to the existing `check_indicator_closure` Rust suite. It renders the actual showcase and asserts the native host's initial pressed/busy state and name, a small hidden Icon root with SVG and no Spinner, and absence of control semantics on the mark. The existing `check_indicator` browser suite already asserts checked-to-unchecked absence, pending/cleared-pending while unchecked, selection during pending, restored check and retained host focus. No duplicate browser suite is needed.

Requirement **CheckIndicator:09 remains partially BLOCKED**: the displayed `defineTheme` mapping is source documentation, not an executable Rust replacement. Current `ThemeName::define_theme` accepts tokens, not indicator components; direct RadioIndicator composition and icon artwork registration cannot prove theme-wide replacement. Prerequisite: coordinator authorization for shared theme registration/resolution under `src/theme/`, public exports if needed, and unconditional resolved indicator mounting in `src/selector/with_options.rs` and `src/tab_list/tab_menu.rs`. These paths are outside the assignment allowlist. No registry or ownership adaptation was attempted here.

No appearance parity is claimed. A reproducible locked-upstream reference capture of the source examples and a corresponding port raster comparison are still required; DOM assertions are not visual evidence. Cargo, Chrome, manual device checks and spoken-output checks were not run. Executable suites declared in `docs/closure-evidence/CheckIndicator-closure-09.json` are for coordinator execution. Local checks passed: direct `rustfmt --edition 2024 --check tests/check_indicator_closure.rs`, `node --check tests/check_indicator.browser.mjs`, `git diff --check`, pinned-source blob verification, and evidence JSON/suite-path validation.

## Other parent-level gates

- **Raster and cross-browser:** Coordinate with the integrator to capture the port's equivalent light/dark unchecked and checked cells and compare them against the pinned images. Disabled, busy and theme-provided artwork need corresponding upstream renders beyond these two fixtures. Run the standalone regression in a second browser engine.
- **Manual AT:** With a screen reader, focus the showcase toggle, change selection by keyboard, and enter/exit pending in both states. Verify that the host alone receives focus and has the accessible name, record what is announced for selection and busy changes, and check that neither the glyph nor the Spinner is exposed as a separate object.
- **Native mount and upstream API:** Source inspection shows `onmounted` is passed to the slot span or the shared Icon span. Actual browser callback delivery on those roots, and its absence in the empty branch, remain unverified. The existing native callback and class/style APIs are not React/StyleX `ref`/`xstyle` parity. FR4/OQ1 needs an upstream decision on the declared span ref versus the Icon-owned root, or explicit acceptance of the Rust adaptation for closure. FR3/OQ2 records that empty containers suppress the mark today; preserve the current shallow slot behavior unless that contract changes.

## Verification

[PR #241](https://github.com/yuenshingyan/astryx-dioxus/pull/241) passed full [CI](https://github.com/yuenshingyan/astryx-dioxus/actions/runs/46143279666), including the focused Rust tests, and the integrated WASM showcase build and all eleven Chrome suites passed. The focused Chrome suite checked unchecked DOM absence, same-root Icon and host classes, 16×16 CSS-pixel boxes, `aria-hidden`, computed Neutral light/dark foregrounds, and host focus and selection/pending DOM transitions with Enter. This closes the current build and Chrome regression gates, not raster comparison, accessible speech, or native mount delivery. The Rust tests cover the pinned fallback path and stroke, both small-box mappings, class/style and decorative precedence, host-owned busy markup, and the global icon artwork override (not theme component registration).

A prior verification-only follow-up passed formatting, CSS bundle verification, and browser-script syntax checks; its focused `cargo-slot test --locked --test check_indicator` stopped during dependency linking with `No space left on device`. For this recipe update, Rust build/tests, live browser checks, and CSS regeneration are deferred to the coordinator. No manual AT or visual comparison was performed.
