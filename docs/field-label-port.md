# FieldLabel checkpoint

`src/field/field_label.rs` renders a native label for one control or a span that the caller can reference with `aria-labelledby`. Supporting text stays outside the name and can be referenced with `aria-describedby`. Hidden labels and descriptions stay available to assistive technology without reserving a layout slot. The control still owns required, disabled, and validation semantics.

## Pinned source

Read and checked Git blob IDs against the tree at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

| File | Blob |
| --- | --- |
| `Field/FieldLabel.tsx` | `4faf84745d61a68881b4c48abf50ecfbbf8cba60` |
| `Field/FieldLabel.doc.mjs` | `f9c9359192c6d0cf8fdf26c78ab65db982384230` |
| `Field/FieldLabel.spec.md` | `ca6813520e9dc7e0c488e2eea87fa7c1c83ebb9b` |
| `FieldLabelBasic.tsx` / `.doc.mjs` | `fe28552015d2145a828b3329efed2521e7f4371c` / `2a51c2e58dac364f4eb33fe9a75be00db66ccf50` |
| `FieldLabelShowcase.tsx` / `.doc.mjs` | `4c82fa50a360dbf03db47833008e8197001c099c` / `a4d1621dd8a8b498af38e1acf6eff5ba1a77c30c` |

Also checked `FieldLabel.test.tsx`, `useInputContainer.ts`, `useResolvedRequired.ts`, `Icon.tsx`, `Field.tsx`, and `packages/core/locales/en.json` for the ownership and fallback contracts.

## Named examples — FieldLabel:06–07

`examples/showcase/field_label.rs` exposes the existing source arrangements as `FieldLabelBasic` (**FieldLabel — Basic**) and `FieldLabelShowcase` (**FieldLabel**). Both use standalone label stacks with spacing step 4 and no inserted inputs, matching the pinned templates. The Showcase's lock uses the shared small decorative Icon with the pinned artwork. The separate **Connected controls** examples exercise actual input associations, including the hidden-label-and-help stack used to measure layout.

## Verification only — FieldLabel:02–05

No component behavior needed reimplementation. These rows remain open for integrated evidence:

| Row | Existing behavior and focused regression coverage |
| --- | --- |
| :02 | The default markup is visible. The hidden label and description keep their text and IDs, with neither suppressed from accessibility. The browser test checks clipped boxes, zero layout contribution in a gapped stack, and the hidden control's AX name and description. |
| :03 | The disabled prop controls label presentation; the caller owns the control's disabled state. The browser test compares enabled and disabled cursor/paint. SSR covers no markers by default, localized labels, matching FormLayout default suppression in both directions, and conflict precedence. |
| :04 | The required Rust props drive the label text and native association. SSR checks leading icon, following help button, and separate description ID; the browser test checks the connected control's description does not enter its AX name. |
| :05 | FieldLabel places the named InfoTip outside the native label. Browser checks assert the actual popover previews on hover and keyboard focus, pins on click, emulated tap, Enter and Space, and never sends focus, click, input, or change to the associated control. It also checks that the hidden help has a native tab stop and re-enters layout above the input on keyboard-visible focus. |

Earlier Chrome evidence covered previous markup, not this revision. The coordinator's integration run passed all eight focused SSR tests, then timed out at the first Tab step. To avoid depending on platform Tab settings, the browser regression now transfers focus from a scratch input on a trusted key event and asserts `:focus-visible` on the unchanged help button. Enter and Space still use native input. No component behavior changed. Only `node --check tests/field_label.browser.mjs` and `git diff --check` were run locally for this repair. The focused browser rerun, Rust build and tests, generated CSS, and shared checks are deferred to the coordinator.

## FieldLabel-closure-02 evidence

No production changes were needed. The `field_label` SSR suite checks the plain defaults, hidden text and association, leading icon, following help button, separate description, and localized FormLayout exceptions. Its new locale test checks both defaults in French, including an unmarked field inside each form.

`tests/field_label_closure.browser.mjs` captures and compares two 340×160 PNGs per scheme in the same Chromium target at scale 1: the isolated [pinned-source HTML/CSS reference](../tests/fixtures/field-label-closure/reference.html) and mounted showcase markup with the port's core theme. The comparison checks every RGBA channel for the visible labels and markers, description, disabled paint, and whether the hidden group displaces the probe below it. It does not cover the appearance of the shared icon or tooltip. The suite separately checks the visible and hidden controls' AX names and descriptions and the enabled/disabled cursors. To reproduce, run `SHOWCASE_URL=http://127.0.0.1:8146 node tests/field_label_closure.browser.mjs` against the showcase and the coordinator's CDP endpoint. Cargo and browser execution are deferred to the coordinator.

## FieldLabel-closure-05 evidence

The saved `f8e2af30` tip changes Stack Toast's test selection; its FieldLabel behavior and named examples match the integrated baseline. No production changes were needed for :05. The browser suite now also checks the exposed AX button names and checks the associated controls immediately after hover, focus, and Space pinning. The named-template SSR test ties each indicator to its own custom-control target, checks the description stays outside the label, and checks the Showcase help text.

The closure browser suite captures each standalone stack from the mounted showcase and from the isolated pinned-source reference at scale 1, in light/dark at 340px LTR and 240px RTL. It compares every PNG channel for Basic. For Showcase it compares the lock, label text, spacing and disabled treatment, and checks the help button and SVG bounds before comparing every channel outside the help SVG box. The pinned InfoTip resolves the solid registry icon; `src/info_tip/component.rs` renders a hardcoded outline icon. Full resting-Showcase raster parity is blocked on permission to change the shared InfoTip artwork outside this assignment. Set `FIELD_LABEL_COMPARE_INFO_GLYPH=1` when running `tests/field_label_closure.browser.mjs` to include those pixels. The captures do not compare open tooltip paint.

Only static checks were run in this worktree. Cargo and browser execution are deferred to the coordinator; AX and CDP touch assertions are not spoken-output or physical-device checks.

## Integrator handoff

```sh
SHOWCASE_URL=http://127.0.0.1:8146 node tests/field_label.browser.mjs
```

- Run the updated suite on the integrated showcase under the shared browser lock, along with the existing Field and FormLayout browser checks and InfoTip regressions. Check Chrome AX names and descriptions, native and group semantics, the disabled cursor/paint, visible and hidden help, and that description removal/reinsertion leaves one working delegate, not a stale listener. Verify that the hidden label, description, and resting help consume no flex/grid space and that keyboard-focused help is visible above the control or in the horizontal label cell.
- Inspect real pointer independence (mouse, finger, pen), hover/focus preview, Enter/Space toggling, and Escape or outside dismissal on text and binary controls. Pressing help must not focus the text input or change the binary value. Emulated touch and an AX tree are not physical touch or spoken screen-reader evidence. Manually check spoken name/description and actual Tab/Shift+Tab reachability with full keyboard navigation enabled; the automated focus transfer does not verify sequential focus traversal.
- Run `SHOWCASE_URL=http://127.0.0.1:8146 node tests/field_label_closure.browser.mjs` for the source-derived Basic and Showcase captures and the explicit shared InfoTip glyph exclusion described above.

## Blocked strict-parity work outside this assignment

- FR7/OQ1 is upstream human API work: keep Dioxus global attributes/events on the actual `label` or `span`; do not introduce a new root or element-specific public ref type without approval.
- A literal PR1 no-global-listener port requires a shared event-order decision in `src/hooks/use_input_container.js`, which is outside the assigned paths. The current hook uses a document listener to observe Dioxus cancellation before forwarding. Verify cleanup in the integrated runtime; do not move activation into FieldLabel.

Shared InfoTip/Tooltip owns trigger hit area, modality and presentation. FormLayout and each control own inherited `aria-required` and validation. The upstream both-flags development diagnostic is a `Field` concern, not a FieldLabel requirement. None of these strict-parity gates changes the scope of FieldLabel:02–07; the checklist stays open pending integrated evidence.
