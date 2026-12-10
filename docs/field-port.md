# Field checkpoint

`src/field/component.rs` composes FieldLabel, a caller-owned control, and an optional attached or detached FieldStatus. The caller supplies the input ID and applies description references, required and disabled state, and validation semantics to the control. Field supplies default description and status IDs from the input ID. In horizontal-label FormLayout, the description and status move to the control column. Outside that layout, `width` sizes the whole field.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Field/Field.tsx` (`23bcb0d562644e4d54d17568f2171bd92d63b7af`), its spec (`6a80f424509a533b4ed8dcd05f6b4809df1d14a5`), and four catalog templates. The showcase adapts those examples with native controls, including a horizontal-label arrangement. Field forwards plain-text label help to [FieldLabel](field-label-port.md). Chrome verified the help action in a horizontal layout without changing the input's description or activating the input. Tooltip-only status and its announcement path, production input integration, and manual assistive technology checks remain pending.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified native label association, description activation, computed attached-status stacking, the validation description in the accessibility tree, and retained focus. FieldLabel, FieldStatus, FormLayout, and showcase navigation regressions passed. Computed stacking is not a paint or raster comparison.

The horizontal description now delegates to supporting `Text` when visible, keeps its existing CSS class, and still uses `VisuallyHidden` when hidden. SSR regressions cover native and group markup, explicit IDs before generated defaults, omitted targets for empty text, the protected layout marker, optionality defaults, and label/control/status order. Field does not infer required, disabled, or invalid semantics on the child. The custom range showcase uses explicit description and detached success IDs. The expanded `tests/field.browser.mjs` needs integrator execution for computed name and description precedence, native required and invalid state, live-region DOM writes, and horizontal-description style. These checks do not establish spoken output or published raster parity.

## Field follow-up

Compared `Field.tsx`, `Field.doc.mjs`, `Field.spec.md`, all four template sources and their metadata, and `InputClearButton.tsx` against the pinned Git blob IDs. Field now reports simultaneous optional and required flags through a debug-only `data-field-diagnostic`, following the existing DropdownMenu diagnostic pattern rather than providing an upstream console warning. FieldLabel continues to show at most one marker: optional wins unless the form default suppresses it, in which case required can be shown. The child control is unchanged.

The Filter bar now uses a wrapping HStack, a growing production TextInput, and three shrinkable native-backed Selectors. They supply their own Field shells; the demo only manages the local search and selection values. The Required & Optional template uses TextInput directly, with the fields side by side when there is room (the pinned TSX stacks them, although its metadata describes side-by-side indicators). The Field showcase retains the custom native input rather than nesting a TextInput; it now has a fixed opaque control height matching its attached status overlap. The existing Description, Validation States, and custom range examples retain the Rust checkpoint's horizontal-label, detached-warning, and detached-success adaptations respectively.

### Agent-09 Field changes

- Re-read Field, FieldLabel, InputClearButton, the Field status announcement hook, and the example sources at the pin above. Preserved the saved filter layout, optionality diagnostic, and caller-owned associations rather than reimplementing them.
- Field:09–14: The filter uses the shared semantic search icon. `FieldRequired` remains side by side where space permits per the template metadata. `FieldShowcase` uses a native email input instead of the pinned template's nested TextInput, so only one Field shell names the control. `FieldStatusVariants` uses the three pinned validation states on standalone TextInputs. `FieldWithDescription` uses standalone TextInputs for the pinned helper messages, retaining the horizontal FormLayout and help button as a Rust composition example. The custom range starts at 60 and gives the caller explicit references to both its description and its detached success message.
- Field:06/20: The existing `label_icon` element slot accepts a named `Icon` or caller-owned artwork without changing Field's props. `InputClearButton` now resolves the semantic `close` glyph through the integrated registry. The default path, contextual name, separate generic tooltip, and secondary color seam are preserved. The registry item in the older [InputClearButton handoff](input-clear-button-port.md) is superseded; its other gates remain open.

### Verification only (implemented; not re-verified live)

- Field:01–03, :05–08: Run `tests/field.rs`, `tests/field_label.rs`, `tests/field.browser.mjs`, and `tests/field_label.browser.mjs` for native/group naming, hidden and disabled styling, the debug diagnostic, IDs and description order, localized `About {label}`, and independent help activation. Check hover/focus preview and tap/click/Enter/Space without control activation. Run FieldStatus announcement checks and confirm spoken output separately.
- Field:08–14: Compare the named examples and attached-status paint with the pin. The Field browser test exercises aligned widths, all three severities, and wide/narrow LTR/RTL filter rows; it constrains the row in isolation, so separately verify no document overflow on a narrow showcase viewport.
- Field:15–18: The primitive is already Field-owned. Re-run the existing `tests/input_clear_button.rs`, `tests/input_clear_button.browser.mjs` and `tests/text_input.browser.mjs`. Check live generic tooltip and spoken name/description, the 20px nonshrinking footprint and secondary glyph across hosts (including pinned Search), reduced motion, no scroll jump, and real iOS touch/keyboard retention. The current TextInput shares its change callback/action path between typing and Clear and restores focus synchronously on web. SSR alone cannot establish device or spoken behavior.

### Blocked implementation

- Field:04: Adding `Tooltip` to the public exhaustive `FieldStatusPlacement` requires approval. Then reuse the FieldStatus-owned hook; it is currently inaccessible from Field and requires changes in `src/field_status/mod.rs` and `src/field_status/use_field_status_announcement.rs` outside this assignment. Tooltip placement should not render a FieldStatus box or a false description target. Keep the pinned attached default and caller-selected eligibility until FR9/OQ1 is resolved; arbitrary children cannot be inspected for paint eligibility.
- Field:06: Passing a bare semantic name directly as `label_icon` rather than an `Icon` element needs approval for a public prop type change in `src/field/component.rs` and `src/field/field_label.rs`.
- Field:19: Neighbor-clamped touch growth needs shared `src/hooks/use_press_feedback/press_feedback.js` and `src/button/button.rs` integration, not a CSS-only hit-band override. Popup keep-open capture also needs the popup owner (e.g. the value-clear path in `src/selector/with_options.rs`, which currently explicitly closes) and Layer trigger integration. These files are outside this assignment.
- Field:20: Public InputClearButton export and caller styling/data seams still require API approval and the root re-export in `src/lib.rs`, outside this assignment.

## Field-closure-17 (:17–20 only)

Reviewed `AGENTS.md`, all three Field component notes, the InputClearButton
handoff, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast routing, no Field
patch to recover). Downloaded and read Field.tsx, InputClearButton.tsx,
TextInput.tsx, Field/index.ts and TextInputSearch.tsx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The component and Search Git blob
hashes match the recorded pin. Existing production behavior was retained; no
component, example or stylesheet changed.

New focused evidence (rendered execution is deferred to the coordinator):

- Rust `field_closure` adds
  `text_input_clear_resolves_close_registry_override_at_small_size`: isolated
  thread-local `close` override receives Small/no variant; its unique artwork
  renders exactly once inside Clear with the canonical decorative glyph target
  and secondary-color fallback. Existing `text_input` tests cover editable,
  nonempty and opt-in visibility and localization.
- Browser `field_closure` compares actual button/glyph dimensions, nonshrinking
  flex and secondary ink for pinned Search, busy TextInput and clearable
  NumberInput at 300/96px LTR/RTL. These are geometry checks, not visual parity.
- The same suite asserts reduced-motion native mouse press has no transform or
  transition, pointer clear clicks exactly once, page scroll stays unchanged,
  and focus runs with `preventScroll` while the click event is still dispatching.
  Retyping restores Clear; a detail-zero programmatic click returns focus before
  `click()` returns. Existing `text_input` browser checks shared typing/Clear
  callback/action ordering and cancellation; `input_clear_button` browser checks
  Enter/Space, mouse, cancellation policy and the pinned Search arrangement.

Local checks: standalone rustfmt check on `tests/field_closure.rs`, Node syntax
check on `tests/field_closure.browser.mjs`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome and rendered tests were intentionally not run;
no service was started. No device or spoken-output checks are claimed. The
coordinator owns parent closure and integrated execution.

**BLOCKED — Field:17 device evidence:** requires a physical iOS WebKit device,
focused and unfocused touch Clear cases with one change, input focus, retained
or raised software keyboard and unchanged page/visual viewport position.
Desktop CDP cannot establish real iOS keyboard retention.

**BLOCKED — Field:18 appearance:** requires reproducible pinned upstream and
port captures with matching engine, theme, font and viewport, and an executable
image-output comparison. No reference capture or pixel comparison was produced
here. Three-host geometry cannot establish every host or raster parity.

**BLOCKED — Field:19 shared owners:** the pin's half-gap/PART_REACH=2 hit growth
must integrate with both shared Button hit surface and press JS retargeting;
keep-open pointer-down/click capture must integrate with Layer triggers and
popup owners (including Selector's explicit close path). Permission and shared
changes in `src/hooks/use_press_feedback/press_feedback.js`,
`src/button/button.rs`, Layer and `src/selector/with_options.rs` are prerequisites,
then native neighbor-not-stolen/exactly-once and open-popup retention tests.
Those paths are outside this assignment; a local CSS band is not a substitute.

**BLOCKED — Field:20 public API:** registry override exists and now has focused
coverage; public export and caller styling/data seams do not. Approval of the
public InputClearButton export/props and permission to edit `src/lib.rs` and
required shared owners are prerequisites. No public API was changed.

## Field-closure-05 (:05–08 only)

Re-read project instructions, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification routing,
not a saved Field patch). Downloaded and read `Field.tsx`, `FieldLabel.tsx` and
`Field.doc.mjs` at the pin above; component Git blob hashes match this document
and the FieldLabel notes. Current behavior already implements the assigned
contracts, so production code, examples and CSS were not changed.

Focused assertions added to executable Rust suite `field_closure`:

- `native_and_group_fields_preserve_caller_owned_description_wiring`: native/group
  labels with generated/explicit description and status IDs; unique targets,
  matching caller `aria-describedby`, group `aria-labelledby`, preserved child
  value/checked/invalid attributes, and no generated targets when overridden.
- `caller_artwork_precedes_label_and_help_is_an_external_named_button`: arbitrary
  caller artwork before text, decorative semantics preserved, help outside the
  label and before the control, `type=button` and exact `About Digest` name.
  Existing `field` additionally checks a semantic `Icon` element in this slot.
- `width_belongs_to_field_root_and_standalone_text_input_has_one_shell`: percentage
  width on the Field root only for attached/detached, and a standalone TextInput
  renders exactly one shell, one native label association and one control ID.

Browser `field` now compares label-group, control-wrapper, input and attached
status left/right edges with the root at 320/160/96px in LTR/RTL and asserts the
root's zero minimum width. It also checks eight production-input showcase hosts
have one label, no ancestor Field and no descendant Field. Existing tests exercise
filter shrink/wrap at 900/320/120px, explicit detached IDs, computed AX descriptions
and names. These are geometry and semantic assertions, not image comparisons.
Existing browser `field_label` verifies real popover preview on hover/focus and
pinning on click, CDP-emulated tap, Enter and Space, checking an empty transient
control focus/click/input/change log and unchanged checkbox state after each.

Local checks: standalone rustfmt check, Node syntax checks for `field` and
`field_label`, evidence JSON parsing and `git diff --check`. Cargo and Chrome
were intentionally not run; all rendered assertions await coordinator execution.
No manual device or spoken-output checks are claimed. Parent closure remains
coordinator-owned.

**BLOCKED — strict pinned appearance:** the whole Field/control/status surface
still needs reproducible pinned upstream and port captures in the same engine,
font, theme and viewport, plus an executable image-output comparison and
coordinator execution. Existing label-only comparisons cannot prove whole-field
parity or open-help paint. The shared InfoTip glyph mismatch documented in
[field-label-port.md](field-label-port.md) additionally requires permission to
change `src/info_tip/component.rs`, outside this assignment, for full help-trigger
raster parity. No public prop change is made: semantic names are supplied as
`Icon` elements and arbitrary caller elements remain supported.

## Field-closure-01 (:01–04 only)

Reviewed `AGENTS.md`, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast verification
routing). Downloaded and read Field.tsx, FieldLabel.tsx, Field.doc.mjs and the
Field spec at the pinned upstream commit. The component blobs match the IDs
above. Existing production behavior was retained; no CSS or example changed.

New executable SSR suite `field_closure` adds:

- `field_label_defaults_equal_explicit_false_flags`: omitted flags equal explicit
  false, with a native association, no hidden/disabled reflection, no marker and
  neutral status.
- `field_forwards_every_group_hidden_disabled_combination_to_its_label`: all eight
  combinations preserve text and label ID, select label versus span, apply hidden
  and disabled reflection only as requested, and leave the caller's control alone.
- `field_optionality_matrix_renders_at_most_one_marker`: defaults and each flag
  independently, plus conflict precedence and the debug diagnostic. Existing
  `field` tests additionally cover both FormLayout defaults in conflicts.
- `every_severity_and_inline_placement_handles_optional_message_and_id`: warning,
  error and success across attached/detached, absent/empty/present messages, and
  generated/explicit IDs. It checks the actual status root's severity/placement,
  unique message target, no empty target, wrapper choice, default attached enum,
  and unchanged child description/invalid semantics.

Existing browser `field` checks attached/detached examples, exact AX names and
related descriptions, markers and live-region writes. `field_label_closure`
actually compares PNG RGBA output with its isolated pinned-source reference for
visible/hidden/disabled labels and markers in light/dark; these comparisons are
bounded label evidence, not full Field attached/detached paint parity. Its
Showcase comparison excludes the known shared InfoTip glyph unless explicitly
opted in; see the FieldLabel notes. No new reference or image comparison for the
whole Field/status surface was produced here.

Local checks passed: standalone rustfmt check on `tests/field_closure.rs`, Node
syntax checks on both declared browser suites,
`node --test tests/field_status_announcement.mjs` (five tests), evidence JSON parsing and
`git diff --check`. Cargo, Chrome and all rendered comparisons are intentionally
unrun locally; the coordinator must execute the declared suites. No device or
spoken-output verification is claimed. Parent closure remains coordinator-owned.

**BLOCKED — Field:04 tooltip:** approval is required to add `Tooltip` to the
public exhaustive `FieldStatusPlacement` enum. Reusing the existing
FieldStatus-owned announcement hook also needs permission to change
`src/field_status/mod.rs` and
`src/field_status/use_field_status_announcement.rs`, outside the allowed paths.
A FieldStatus `TOOLTIP` box is not a substitute for no-box Field tooltip
placement. Attached eligibility remains caller-selected, matching the pin's
explicit FR9/OQ1 migration gap; there is no approved automatic child inspection
or default change.

**BLOCKED — full pinned appearance:** reproducible upstream and port captures of
Field's attached/detached surfaces with matching engine, theme, font and viewport,
an executable image-output comparison, and coordinator execution are required.
DOM/AX/overlap assertions do not establish that parity. Label-only reference
comparisons cannot close the whole Field/status surface.

## Field-closure-13 (:13–16 only)

Read the project instructions, component notes, InputClearButton handoff, recovery
notes and saved `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` result (Stack Toast
verification routing, not a Field patch). Downloaded and read Field.tsx,
InputClearButton.tsx, FieldStatusVariants.tsx and FieldWithDescription.tsx at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The component hashes match the
recorded blobs. The example blobs are respectively
`a35c9a77305a67ddcf9a1d654ef8473fe92adc64` and
`9b6675435f92c72dd51570a624bb8b59fbc0dc05`.

Existing production behavior is retained; no component, CSS or example changed.
The pinned examples use Center/VStack; the port uses FormLayout (horizontal labels
for Description), adds email/password native types and password help, and replaces
the API-key-shaped sample value with `example-key`. These are adaptations, not
strict visual equivalence.

Added to executable Rust suite `field_closure`:

- `validation_recipe_preserves_three_pinned_messages_and_control_semantics` renders
  the actual showcase and checks three Field shells, initial values, labels, exact
  helpers/messages, error/warning/success attached roots, unique message IDs,
  description-reference order and error-only invalid semantics.
- `description_recipe_keeps_helper_text_outside_the_native_label` renders the
  Description recipe and checks both pinned helpers, labels excluding helpers,
  supporting-text IDs and references, types/placeholders, and no status/invalid
  semantics. The password constraint and confirmation-link data-use text are the
  two helpers in the pinned source; no additional format example is invented.
- `text_input_clear_separates_localized_context_tooltip_and_decorative_glyph`
  checks a French TextInput inside a form: contextual `Effacer Projets`, generic
  `Effacer` in a separately referenced tooltip, native non-submit button, no
  tabindex override, one affordance and decorative glyph.

Browser `field` adds exact validation value/invalid/message/helper comparisons,
Description label/type/placeholder/reference/helper tuples, and computed AX
name/description checks for the validation trio and the confirmation-link field.
Existing executable `input_clear_button` Rust/browser and `text_input` Rust suites
are declared in the evidence for coordinator verification: they cover separate
English/French name and tooltip, visibility policy, shared clear geometry/ink,
press cancellation, native Enter/Space/mouse activation and input-focus return.
AX and DOM checks do not establish spoken output or tooltip visibility.

Local checks: standalone rustfmt check on `tests/field_closure.rs`, Node syntax
checks on both declared browser suites, evidence JSON parsing and
`git diff --check`. Cargo, Chrome and rendered tests are intentionally unrun;
coordinator execution is required. No service, device or speech test was run.
Parent closure remains coordinator-owned.

**BLOCKED — strict appearance:** reproducible upstream and port captures of these
recipes and Clear in matched engine, font, theme and viewport, plus an executable
image-output comparison, are required. No new visual reference or comparison is
available here; DOM/AX/geometry assertions are not a substitute. The documented
recipe layout adaptations also prevent claiming literal source-layout parity.

**BLOCKED — full InputClearButton parity:** the shared Button/press neighbor-clamped
hit-growth and popup-owner keep-open integrations require changes outside these
allowed paths; public export/styling seams require API approval and permission to
change `src/lib.rs` and shared owners. See the InputClearButton handoff for exact
integration ownership. Live generic-tooltip verification and assistive-technology
name/description/focus observation with locale override remain open, as do real
iOS keyboard/touch/scroll checks. This assignment does not close those gates.
