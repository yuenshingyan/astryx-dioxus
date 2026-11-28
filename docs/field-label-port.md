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

## Implementation and evidence

- FieldLabel uses the existing plain-text locale scope for `@astryx.field.optional`, `@astryx.field.required`, and `@astryx.field.labelTooltip`. The fallback help name is now **About {label}**. `label_tooltip_name` still takes precedence. The existing marker props remain `String`s: the English default strings select the catalog entry; other values override it. Required/Optional precedence is unchanged: remove the form's matching default first, then pick Optional before Required.
- Help remains a sibling [InfoTip](info-tip-port.md), not a child of the label. The description retains the shared input-container click path, which focuses text inputs or activates eligible click controls and skips interactive descendants. Its lifecycle is now scoped to the description node, so removing just the description disposes the delegation even if FieldLabel remains mounted. Explicit disabled styling and the native/ARIA-disabled cursor rule use the existing component layer and tokens.
- Both pinned patterns are standalone label stacks with spacing step 4 and no inserted inputs. The Showcase's lock uses the shared small decorative Icon with the pinned artwork. DOM IDs are namespaced for the combined demonstration. The separate **Connected controls** examples exercise the actual association, hidden label with help, group label, and checkable input with a link in its description.
- Earlier Chrome evidence covered the previous markup's native and hidden associations, optionality, description activation and nested link isolation, and keyboard access to the hidden help. It does not verify this revision. The focused SSR suite checks native and group markup, marker precedence and catalogs, inner label props and order, standalone patterns, and the default/localized/caller-named help paths.

Local checks passed: `cargo fmt --check`, `python3 scripts/bundle_styles.py --check`, `node --check tests/field_label.browser.mjs`, and `cargo test --locked --test field_label --test field` through the assigned cargo slot (11 tests). No browser, preview, full suite, all-target Clippy, or WASM build was run in this worktree.

## Integrator handoff

```sh
SHOWCASE_URL=http://127.0.0.1:8146 node tests/field_label.browser.mjs
```

- Run the updated suite on the integrated showcase under the shared browser lock, along with the existing Field and FormLayout browser checks and InfoTip regressions. Check Chrome AX names and descriptions, native and group semantics, the disabled cursor/paint, visible and hidden help, and that description removal/reinsertion leaves one working delegate, not a stale listener. Verify that the hidden label, description, and resting help consume no flex/grid space and that keyboard-focused help is visible above the control or in the horizontal label cell.
- Inspect real pointer independence (mouse, finger, pen), hover/focus preview, Enter/Space toggling, and Escape or outside dismissal on text and binary controls. Pressing help must not focus the text input or change the binary value. Emulated touch and an AX tree are not physical touch or spoken screen-reader evidence. Manually check spoken name/description and trigger reachability.
- Compare Basic and Showcase against pinned references (light/dark, narrow, and RTL where applicable): stack gap, label/description block, optionality typography, lock and help spacing, disabled paint, and no added control boxes. SSR and source inspection verify the arrangement, not raster parity.

## Remaining gates

- The parent **Field Label** stays open for integrator evidence and strict parity decisions. FR7/OQ1 is upstream human API work: keep Dioxus global attributes/events on the actual `label` or `span`; do not introduce a new root or element-specific public ref type without approval.
- The shared input-container implementation uses a document listener to observe Dioxus cancellation before forwarding; unlike the pinned React local-handler implementation, it is not a literal PR1 no-global-listener match. Verify cleanup in the integrated runtime. Strict locality requires a shared hook/event-order decision, not moving description activation into FieldLabel.
- Shared InfoTip/Tooltip owns trigger hit area, modality and presentation; fix any integrated failure there rather than proliferating a FieldLabel-specific controller. FormLayout and each control own inherited `aria-required` and validation coverage. The upstream both-flags development diagnostic is a `Field` concern; FieldLabel preserves FR4/ORD1 and does not add or suppress a diagnostic.
