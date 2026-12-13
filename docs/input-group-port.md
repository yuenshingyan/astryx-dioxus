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

### InputGroup-closure-05: addon verification and integration blockers

Reviewed `AGENTS.md`, both InputGroup port notes, recovery notes, saved Git
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast runner only), and
the pinned upstream source/spec/doc/styles at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Fresh upstream downloads match the
InputGroup source/spec blob IDs above; the doc and shared styles have blob IDs
`a6c041d3ad428c6f401d9fed142a7cb31d46414d` and
`ba20bb22897261af98c3b8321bda90de7a8c554f`. No saved InputGroup patch needed
recovery. Existing production code is unchanged.

- **05:** `input_group_closure::static_text_and_icon_addons_surround_control_with_separate_button_action`
  checks prefix/control/icon-and-text suffix/action order, noninteractive div cells,
  member markers, decorative SVG semantics, and a separate native `type=button`.
  `input_group.browser` already checks direct Button height, inner corners,
  keyboard focus and Enter activation after selecting Design. It now also requires
  that focused Button's z-index exceed every visible sibling and its outline have
  nonzero width and nontransparent color. Existing `input_group_text` suites cover
  text/icon examples and static addon tab order. These are DOM/layout/interaction
  checks, not proof of focus-ring paint or pinned appearance.
- **06 — BLOCKED:** Size/disabled context alone is not full compatibility.
  TextInput, NumberInput and DateInput still render standalone Fields; TimeInput,
  Typeahead and rich Selector have partial grouped modes; Tokenizer and
  MultiSelector do not supply the required compact grouped single-line surface.
  Completing this needs permission to edit the child owners listed under
  “Blocked integrations” above (including both Tokenizer component paths), not a
  parent DOM rewrite or local substitute for those public controls.
- **07 — BLOCKED:** The existing internal context supplies disabled state only,
  not upstream's separate group label/description context. Inner controls do not
  automatically compose the group name, helper and detached status references.
  Approval is needed for coordinated edits to those child owners and
  `src/layer/layer_scoped_context.rs` to consume/reset the separate context, plus
  Tokenizer/MultiSelector compact rendering and summary examples/tests. No test
  of row-only ARIA is offered as evidence of child inheritance.
- **08:** This is usage guidance, not runtime rejection. Use one related
  single-line control with static decorations and/or a Button action. Do not use
  TextArea, Slider, Switch, CheckboxInput, RadioList, unrelated controls, or
  multiple text fields. The public component docs already state this restriction;
  no child filter or incompatible-control showcase is added. The older closure
  size-precedence SSR case deliberately renders two standalone TextInputs to
  probe provider precedence only; it is not a recommended grouped composition.

**Appearance boundary:** The existing InputGroupText source-replay pixel suite
compares only static RTL addon rows with inert input spacers. It does not compare
this assignment's full control/Button focus states against pinned upstream.
Full pinned appearance remains BLOCKED pending reproducible upstream reference
captures for those states and a raster comparison against the same production
controls after the above integrations. No visual, manual-device, or spoken-output
verification is claimed.

Worker validation: direct rustfmt, Node syntax check and `git diff --check` only.
Cargo and Chrome were not run, as instructed; all executable suites declared in
`docs/closure-evidence/InputGroup-closure-05.json` await the coordinator. Parent
closure and the checklist remain unchanged.

### InputGroup-closure-09: named example verification

Reviewed `AGENTS.md`, both family port notes, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast runner only; no InputGroup
patch to recover). Downloaded and read InputGroup source/spec and both named
TSX templates directly at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The existing examples already have the requested currency/static addons and
prefix-only price plus URL arrangement; no production or showcase change is made.

- `input_group_closure::named_catalog_examples_keep_currency_and_url_addons_static`
  renders the actual showcase, checking named medium groups, resolving label IDs,
  prefix/input/suffix order, placeholders, independent input names, editable input
  attributes, a prefix-only price row, and static suffix membership/semantics.
- `input_group.browser` retains exact row contents, equal heights and focus
  stacking assertions, and now inserts distinct values into all three native
  inputs through CDP, checks one input per row, static noninteractive addon cells,
  and independent retained values. These are behavioral assertions, not pixels.
- Full pinned `09–10` remains **BLOCKED**: both upstream templates use controlled
  grouped TextInput, not locally styled native inputs. Permission to edit
  `src/text_input/component.rs` for grouped rendering and group-name/context
  integration is required before replacing these stand-ins. Reproducible upstream
  full-row captures (Basic currency, Showcase price and URL) and a raster
  comparison against matching production TextInput are also required. The static
  RTL addon source-replay comparison does not cover these examples. No visual,
  manual-device, or screen-reader speech claim is made.

Worker validation: direct `rustfmt --edition 2024 tests/input_group_closure.rs`,
`node --check tests/input_group.browser.mjs`, JSON parsing of the evidence file,
and `git diff --check`. No Cargo, Chrome, service, or executable Rust/browser suite
was run; the coordinator runs declared suites in
`docs/closure-evidence/InputGroup-closure-09.json` and the shared checks. Parent
closure, checklist and generated stylesheet are unchanged.

### Earlier checkpoint verification

All five standard Rust checks passed. SSR covered naming, nested disabled propagation, size inheritance, and explicit message IDs. Chrome verified row geometry, descriptions in the accessibility tree, and direct addon focus stacking. InputGroupText (including the LTR URL within an RTL layout), Field, and showcase navigation regressions passed. These browser and broader Rust checks were not rerun for the description follow-up.
