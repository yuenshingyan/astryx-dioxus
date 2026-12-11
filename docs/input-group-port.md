# InputGroup row checkpoint

InputGroup composes Field, InputGroupText, and caller-owned controls into a named row. The row links to its description and detached validation message, inherits and provides control size, and propagates disabled state to compatible descendants such as Button and nested InputGroup. Direct Button addons join the row shape and rise above their neighbors on keyboard focus. Native input semantics and behavior remain caller-owned.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `InputGroup/InputGroup.tsx` (`4b5c840d460900acadcc4388abb7dbccb05d736f`), its spec (`25c0a3e5e0e75fe6d0b7e2d5f7a9c9681bc5220a`), `groupStyles.ts`, and both catalog templates. The row retains the pinned implementation's fixed height. The checklist remains open.

### Disabled-state follow-up

The pinned source computes disabled state from the prop and the enclosing group (FR6). InputGroup now captures the enclosing Dioxus context before providing its own and reads the enclosing signal on every render. This prevents a rerender from treating the row's own disabled state as inherited. A focused VirtualDom regression toggles the same outer group on and off and checks that the nested group and its Button recover, an explicitly disabled Button stays disabled, and the caller-owned input is unaffected. This verifies rendered state, not browser activation or assistive-technology speech.

### Description follow-up

Both reference files were compared byte-for-byte against the pinned commit. The pinned component generates a status message ID and lists it after the helper description ID (FR1, ORD2). The Rust row now generates that fallback when its optional custom status ID is empty or contains ASCII whitespace, and still preserves valid explicit IDs. Focused SSR coverage verifies that the ordered references resolve to the helper text and detached message. Child controls and shared Field behavior are unchanged.

### Agent-08 follow-up

- Implemented label help (`04`) through the existing Field/FieldLabel help trigger. Typeahead and TimeInput now share the row's fixed height and joined seams; their focused surfaces rise above neighbors, and trailing layer elements do not affect their end caps (`05`, partial `06`). Other child controls are unchanged.
- Named and arranged `InputGroupBasic` and `InputGroupShowcase` (`09–10`) as in the pinned templates: currency with `$`/`USD`, then a prefix-only currency row and a URL row. They use editable native inputs because Rust TextInput does not support the grouped rendering contract. A separate example uses a working Typeahead and Button action, plus a TimeInput row.
- Verification-only: `01` size resolution and size-aware descendants, `02` group-level flags, `03` status `data-status` and detached message, existing static text/icon cells and Button behavior from `05`. `08` is usage guidance, not a runtime child filter: one related single-line control per group; use separate fields for TextArea, Slider, Switch, CheckboxInput, RadioList, or unrelated fields.

### Blocked integrations

`06–07` need group-aware child rendering and ARIA composition, not a DOM rewrite by InputGroup. Typeahead, TimeInput, and the rich Selector already consume some group state, but they do not automatically combine the group and child labels/descriptions. Tokenizer uses group size and disabled state but lacks the grouped single-line body; MultiSelector's native listbox does not provide a compact grouped trigger. The out-of-scope files needed for this work are:

- `src/text_input/component.rs` (also blocks production TextInput in `09–10`), `src/number_input/component.rs`, and `src/date_input/component.rs`
- `src/time_input/component.rs`, `src/typeahead/component.rs`, `src/selector/component.rs`, and `src/selector/with_options.rs`
- `src/tokenizer/with_options.rs`, `assets/styles/components/tokenizer.css`, and `src/multi_selector/component.rs`
- `src/layer/layer_scoped_context.rs` to reset the pinned, separate label/description context at a layer boundary

### Follow-up verification

SSR regressions cover size inheritance, default and explicit label markers, label help, and all three status attributes without messages. The browser regression checks named row contents, focus stacking, row/control geometry, ordered description/status references, separate label help, and action activation. The agent did not run a browser or build Rust. The coordinator runs the suites and regenerates `assets/astryx.css`. Manual screen-reader announcement order and visual comparison with upstream (including focus-ring paint, joined edges, themes and RTL) remain open.

### TimeInput cascade repair

The coordinator's browser run found that the native-control `astryx` layer won over the grouped `astryx-base` rules, leaving a 36px TimeInput in a 28px row with an unjoined start edge and the standalone focus layer. InputGroup now applies its direct-child geometry in `astryx`, without changing standalone TimeInput or the bundle order. The browser regression retains the fixed-height, seam, and focus checks and distinguishes a rounded end before trailing layer markers from a joined end when a visible suffix is inserted. Rerunning the browser suite and regenerating `assets/astryx.css` are deferred to the coordinator.

### InputGroup-closure-01 verification-only follow-up

Reviewed `InputGroup.tsx` and its spec directly at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, the current implementation and tests,
`docs/queue-recovery.md`, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That saved result changes only the
Stack Toast verification runner, not InputGroup. No recovery patch was needed.
The assigned `01–04` behavior already exists; production Rust and CSS are unchanged.

- `tests/input_group_closure.rs` adds explicit medium/outer-provider/child-override
  size precedence, independently toggled flags with resolving visible/hidden label
  IDs, and all three detached status messages ordered after helper descriptions.
  Existing `tests/input_group.rs` retains default sizing, status-without-message,
  optionality/help, custom message IDs, and reactive disabled recovery assertions.
- `examples/showcase/input_group.rs` adds a prop matrix without replacing the
  original catalog examples. Its standalone TextInputs demonstrate inherited size
  only; they do not claim the pending grouped TextInput rendering contract.
- `tests/input_group_closure.browser.mjs` checks real row heights, TextInput size
  reflection, hidden-label naming in the AX tree, independent markers, disabled
  paint/state, all three messages below the row and ordered helper/message AX
  descriptions, and no automatic row border for any status. Existing
  `tests/input_group.browser.mjs` retains executable keyboard label-help and
  tooltip-dismissal assertions.

Worker checks: direct `rustfmt --edition 2024` on changed Rust files,
`node --check tests/input_group_closure.browser.mjs`, and `git diff --check`.
Cargo, browser execution and all shared suites are delegated to the coordinator,
not run by this worker. Declared suites are in
`docs/closure-evidence/InputGroup-closure-01.json`. The browser checks here are
behavior/layout/AX assertions, **not visual parity evidence**. No new pinned
appearance, manual device, or screen-reader speech claim is made. The earlier
visual and cross-control integration boundaries remain open; parent closure is
left to the coordinator.

### Earlier checkpoint verification

All five standard Rust checks passed. SSR covered naming, nested disabled propagation, size inheritance, and explicit message IDs. Chrome verified row geometry, descriptions in the accessibility tree, and direct addon focus stacking. InputGroupText (including the LTR URL within an RTL layout), Field, and showcase navigation regressions passed. These browser and broader Rust checks were not rerun for the description follow-up.
