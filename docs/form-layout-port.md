# FormLayout checkpoint

`src/form_layout/` renders a plain `div` and owns only outer arrangement. Vertical uses a flex column, horizontal uses implicit `1fr` grid columns in logical order, and horizontal labels use an `auto 1fr` grid that becomes a flex column at viewport widths of 480px or less. The spacing tokens and stylesheet cascade are unchanged. A caller supplies any native form, children, validation, and submission.

The source of record is Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `FormLayout.tsx` (`aab97546c685409a1faa9048d5205fa868d723fa`), `FormLayoutContext.ts` (`fad5cf8885dc29e636a94b37e3e330f3d7d1e2b9`), and the FormLayout component spec. The five pinned templates now use the existing Rust TextInput, TextArea, Selector, CheckboxList, and CheckboxListItem. Selector is native and CheckboxList selection lives in the example's caller-owned state rather than on the list itself. The pinned Showcase and Nested templates intentionally have the same structure and starter values.

## Verification boundaries

- The new regression tests exercise live provider updates, nearest-provider replacement including omitted settings, all three settings resetting at `LayerContentBoundary`, and a fresh provider inside the boundary. Unset entry behavior is published as `None`; the compatible input, not the layout, must resolve that to `Complete`.
- The new SSR tests assert the nonsemantic root, owned direction reflection and caller attributes, native form ownership, optionality markers and inherited `aria-required` on existing text controls, the binary-control exemption, and all five source-derived arrangements. The focused Rust run stopped during compilation with `No space left on device`; the new tests are not verification evidence until they pass. SSR does not prove browser layout or spoken output.
- The earlier Chrome pass on native stand-ins verified computed spacing, equal horizontal tracks in LTR/RTL, the inclusive breakpoint, and native label association. The revised test below exercises actual Field composition for wide RTL and narrow settings, computed geometry, DOM label activation, and Chrome AX roles/names. It needs an integrator run on the new showcase. Neither pass provides paint or raster parity with the published examples. Spoken screen-reader output, touch, and other engines are not verified.

```sh
SHOWCASE_URL=http://127.0.0.1:8145 node tests/form_layout.browser.mjs
```

## FormLayout integration

- Compared the layout, defaults, named template metadata, required-state resolver, and native time rejection path against Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The layout, marker policy, native form ownership, and five named templates already exist; no change was needed there. Keep horizontal-labels outermost, as upstream documents (usage guidance, not a runtime restriction).
- Selector, MultiSelector, ComplexSelector, DateInput, both DateTimeInput segments, TimeInput, and NumberInput now resolve `aria-required` independently of native `required`. DateRangeInput inherits this through its DateInput endpoints. FileInput and Slider use a required description rather than an unsupported ARIA state, following their upstream presentations. CheckboxInput, Switch, and CheckboxList are unchanged and exempt. Field-wrapped custom controls still own their accessibility attributes.
- Native TimeInput now shows its own rejection immediately in `Complete`, or holds it until Enter or blur in `BlurOrEnter`. A valid or empty edit clears it in both modes. A held rejection does not affect caller status, native constraints, or `on_change` acceptance. An already-shown rejection survives further rejected edits. NumberInput continues to commit in either mode. Nested FormLayout replaces inherited settings, and Dialog and Drawer already use `LayerContentBoundary` to reset them.

## Remaining requirements

- **FormLayout:02–03:** Existing field props do not expose an optional exception for Selector, MultiSelector, ComplexSelector, FileInput, NumberInput, DateRangeInput, or DateTimeInput. Typeahead and Tokenizer still need a way to convey inherited required state through BaseTypeahead without applying it to standalone search use. Keep native `required` caller-owned.
- **FormLayout:04–06:** Field-level overrides and entry-error callbacks are absent from the existing date/time/number APIs. The native TimeInput port does not have a typed-entry report, matching upstream native time behavior. DateInput still needs native rejected-date feedback on Enter/blur under both modes. DateTimeInput still needs the native date rejection path and native time policy consumer; its existing value acceptance/clamping was left intact. The fine-pointer typed date/time surfaces that distinguish complete versus deferred typed rejections are not ported. Other layer surfaces not using `LayerContentBoundary` still need equivalent isolation.
- **Verification:** Rust build/test/Clippy and browser checks were not run in this task. Recheck required state and native validity, TimeInput input/change/Enter/blur ordering, the caller-status announcement path, and the layout and five templates in the rendered showcase. The spec's open question about a tighter collapsed label/control gap remains a design decision; the pinned gap is unchanged.
