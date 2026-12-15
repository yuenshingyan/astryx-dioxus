# Layer text and structure resets: Dialog prerequisite

This is a shared styling prerequisite, not a completed Layer, Dialog or
useImperativeDialog migration. The inventory remains **209/261 integrated**.
The original review reports and earlier implementation receipts remain unchanged.

## Pinned contract and ownership

Sources are pinned at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`Layer/layerTextReset.stylex.ts`, `Layer/layerStructureReset.stylex.ts` and their
application in `Dialog/Dialog.tsx`. The [receipt](prerequisite-implementation/layer-resets.json)
records source URLs and SHA-256 values.

- `assets/styles/layer/layer-text-reset.css` owns the **sixteen** named text
  properties. Family, size, weight and leading use active body tokens.
- `assets/styles/layer/layer-structure-reset.css` resets exactly
  `--step-connector-gap` and `--_astryx-text-overflow-wrap` to `initial`.
  There is no prefix-wide reset or custom-property snapshot.
- Dialog attaches both named classes to modal and inline surfaces. Zero-specificity
  reset rules allow component and caller rules to win. The existing
  `astryx-dialog caller-class` prefix is retained.
- The new source entries precede existing Dialog styles. Every old stylesheet
  entry retains its exact relative order; no existing rule was moved.
  `assets/astryx.css` is regenerated with the existing bundler.
- Theme tokens, direction, writing mode, unrelated custom properties and explicit
  inner formatting continue to inherit or override normally. Dialog's existing
  primary-color rule is unchanged; it is a seventeenth computed comparison in
  the browser test, **not** a seventeenth text reset.

No context/provider chain, focus owner, native lifecycle, style-attribute filter,
public Rust prop, dependency or diagnostic suppression changed. Existing Tooltip
styling was not moved or refactored. Other Layer consumers are not silently wired.

## Fixture and verification

A separate sibling showcase fixture leaves the original imperative lifecycle and
unmount recipe boundaries intact. It contains an actual imperative Dialog and a
visible inline preview under hostile ancestor formatting, a source-derived body
reference, explicit inner overrides, reactive local tokens and caller-class controls.
It does not replace the missing original MyContent/bash examples.

The new checks first failed on the old implementation: SSR lacked the Layer
classes, and native computed `fontFamily` was `cursive` instead of the active
body token's `serif`. The final checks passed:

- 28 tests across seven focused Rust targets; 77 library units and 22 rustdoc tests.
- No-default-feature library, strict focused Clippy, showcase WASM, formatting,
  generated CSS and queue validation checks; all 14 queue-validator regressions.
- 17 browser suites, including exact modal/inline typography and named-channel
  checks, reactive token and caller overrides, Text fallback, trusted native
  activation/reopen, retained Dialog/AlertDialog and fourteen native hold cases.

Retained hook tests caught a caller-class adjacency regression. Production now
preserves the old prefix; those assertions were not changed. The retained
reduced-motion suite also exposed an indirect touch-history primer. That setup
now opens by trusted touch and explicitly asserts touch mode. Its original exact
fade/`0.2s`/no-transform tuple, keyframes and mouse-after-keyboard checks remain.
No comparator, timeout, retry or fallback click was added.

## Remaining gates

Full local Rust tests and all-target Clippy were not rerun; exact-head full CI is
an independent publication gate. Existing ProgressBar idle-budget failures remain
in their earlier receipt; that suite was not rerun or marked passed here.

The complete layer-scoped provider audit and cross-copy reset-registry behavior
remain open. So do automatic Dialog naming, original source examples,
closed-inline compatibility, full Layer renderer/hosting/dismissal/focus/inert,
closed-shadow, hydration, independently executed upstream appearance, physical
input, cross-engine, actual speech and parent review gates. Native computed styles
and source-derived references are not independent upstream-renderer or speech proof.
No queue task was run or released and no migration checklist box was closed.
