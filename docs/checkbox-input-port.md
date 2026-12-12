# CheckboxInput checkpoint

CheckboxInput composes a controlled native checkbox with CheckboxIndicator, FieldLabel, and optional detached FieldStatus. The browser owns keyboard activation and form participation. The port synchronizes the native mixed state and restores the caller's value when a change is declined. An unavailable checkbox remains focusable, rejects activation, and does not participate in its enclosing form.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `CheckboxInput/CheckboxInput.tsx` (`749516c8c3ea7d2b2c705013c80b8607aa85c10b`), its spec (`75b870b4d1c329a2f2306deb29f3a583d4a9b1b1`), and four adapted catalog arrangements. The following first two sections record historical checks; they do not verify the later changes below.

All five standard Rust checks passed, along with the focused SSR test and three Chrome suites. Chrome verified mixed state, Space activation, controlled restore, accessible checkbox naming, and disabled form exclusion. The loading follow-up adds caller-controlled `is_loading`, which keeps the checkbox focusable, blocks activation, exposes `aria-busy`, and replaces the mark with a decorative Spinner. The local demo simulates loading without a request. The CSS bundle check, all five Rust checks, and the CheckboxInput, CheckboxList, Switch, and showcase-navigation Chrome suites passed. Chrome verified that clicks and Space do not change the value while busy, and Space works again afterward. The Spinner motion suite was not rerun. Published visual parity and manual assistive technology were not verified. The checklist remains open.

## Explicit required follow-up

Pinned FR7: `is_required` now exposes `aria-required="true"` on the native checkbox alongside the existing `required` attribute. An unmarked checkbox has neither attribute. `aria-invalid` remains status-driven (`false` for a required checkbox without an error), without bypassing native constraint validation or changing form submission or caller-owned state.

The focused `explicit_required_preserves_native_validation_and_reports_status` SSR test passed, covering unmarked, required without error, and required with error markup. Formatting and style bundle verification passed. Browser submission and accessibility-tree behavior were not rechecked for this follow-up.

## Enabled-row hover follow-up

The pinned TSX applies `indicatorScope` to the inner row whenever the checkbox is not disabled, including while loading. This port uses the existing `data-astryx-indicator-scope` selector on that row; no styles, activation guards, or indicator APIs changed. The supplied TSX and spec match the pinned blob IDs above.

The focused SSR suite passed (3 tests). The new regression covers all four disabled/loading combinations: scope placement, disabled-state form exclusion attributes, and busy/Spinner markup. The browser regression moves the pointer over the label rather than the native input, checks that enabled and loading rows tint but disabled rows do not, and exercises click/Space blocking and recovery from loading. Run `node tests/checkbox_input.browser.mjs` against the showcase and Chrome CDP to verify that behavior. Only its syntax was checked here; the integrator owns the browser run. No visual comparison or spoken accessibility parity was verified. Host press treatment and replacement-root focus remain outside this follow-up.

## Controlled change, labels and coarse-pointer follow-up

Compared against the pinned component, English doc, and all four template docs and TSX files. The States, Indeterminate and Status showcase sections already cover their requested states and interactions (the arrangements are adaptations, not pixel matches). The pinned Showcase doc calls for three interactive states with descriptions, while its TSX has only checked and unchecked controls; the Rust Showcase follows the doc by including an initially mixed control as well.

- The original `on_change: EventHandler<bool>` remains supported. `on_change_event` receives the boolean and Dioxus's native `FormEvent`; preventing that event vetoes `change_action`, not any value update already made by the caller. An accepted action receives the same boolean and event, displays the optimistic value with a Spinner while pending, and yields back to the controlled value on completion. Explicit loading also blocks activation. The native control supplies the busy announcement.
- The coarse-pointer band extends the visible, enabled, writable row without resizing it, uses the shared interactive-neighbor geometry, and delegates only band taps to the native input. Disabled reasons use the existing private tooltip bridge (positioned from the row rather than the native input's box). Disabled inputs remain focusable and excluded from forms; read-only inputs retain normal paint and form participation.
- `label_icon` accepts a registered semantic name or custom content. Required wins over optional when both flags are set. Width applies to the entire field. `onmounted`, `onfocus`, and `onblur` observe the native input.

The implementation and examples still need coordinator Cargo/SSR/WASM checks and live verification: native click/Space and mixed restoration, event veto and async pending/settlement including busy announcements, coarse-pointer band geometry and live neighbor changes, read-only/disabled paint and disabled reason on hover and focus, form data and mount/focus/blur callbacks, label/status accessibility, and interaction/appearance of the four examples. No browser or screen-reader claims are made for this follow-up. Upstream press ownership, custom theme-indicator focus targets and unrestricted native attribute forwarding are not part of this change.

## Agent-03 checklist follow-up

Re-read `CheckboxInput.tsx`, `CheckboxInput.doc.mjs`, and the four template docs and TSX files at the pinned revision. The preceding controlled-change implementation was already integrated (`1b573c8`); it was not replaced.

### Implemented

- `CheckboxInput:05` — the action callback receives the same event during dispatch, after the change callbacks and veto check, before native state can be restored. Only its returned future is spawned. Use the reported boolean as the snapshot; the event can read the live input.
- `CheckboxInput:06` — semantic label icons now use `Icon`'s named lookup, which covers both built-in glyphs and registered extensions. Custom content is unchanged.
- `CheckboxInput:08` and `:11` — the selectable examples are now interactive. Status starts unchecked for error and checked for warning and success, with descriptions and associated messages. `:09` now follows the template's two initially checked choices and separates the group from Select all. `:10` keeps all three interactive initial states from the catalog description.
- Added a manually settled async demo and test coverage for event veto, rejection and acceptance, native mount/focus/blur and form data, disabled tooltip and read-only behavior, and coarse-pointer expansion with a moving neighbor. The SSR regression covers a hidden label with a built-in icon and default attributes.

### Verification-only

- `CheckboxInput:01–04` and `:07` were already implemented: controlled values and event reporting, coarse-pointer geometry, default/optional/required flags, read-only and disabled guards, and native form/ref callbacks. The legacy boolean callback remains supported; the event-bearing callback is `on_change_event`.
- Coordinator verification remains pending for `:01–11`: run the focused SSR and browser suites alongside the shared checks. Published visual comparison and manual assistive-technology verification remain open. No browser, Cargo, or generated stylesheet work was run in this queue.

### Blocked items

None within that earlier implementation assignment. The checklist remains open.

## CheckboxInput-closure-01 verification follow-up (agent-03)

Reviewed recovery notes and saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`.
That result changes Stack Toast's verification target, not CheckboxInput. Re-read
the pinned component, English doc and spec; fetched files hash to
`749516c8c3ea7d2b2c705013c80b8607aa85c10b`,
`10c9c72ea384221a5e7b6a0d9da2f3cfaa69d10c` and
`75b870b4d1c329a2f2306deb29f3a583d4a9b1b1` respectively.

No production change was needed for assigned requirements `:01–04`:

- Controlled Unchecked/Checked/Indeterminate values are required; there is no
  defaultValue/uncontrolled API. `on_change_event` reports `(bool, FormEvent)`;
  `on_change` remains the boolean-only compatibility adapter.
- sm/md and the invisible neighbor-limited coarse band already exist. The
  existing browser suite exercises sm growth, live neighbor insertion/removal
  and band activation. It now also checks md's unchanged row/control dimensions,
  growth toward 44px, an 8px neighbor limiting the lower inset to 4px, and recovery.
- All six flags default false. Existing SSR tests cover omitted md and flags;
  `controlled_values_and_sizes_preserve_default_flags` adds the six value/size
  combinations. `required_wins_over_optional_in_every_flag_combination` checks
  all four marker combinations and native/ARIA required state. Required wins
  when both flags are supplied, preserving the existing adapter behavior.
- Existing browser assertions check read-only click/label/Space rejection at
  opacity 1, dimmed disabled paint, disabled-reason hover/focus, retained native
  focus, no native disabled attribute and blocked activation. Existing SSR
  assertions cover their attributes and reason relationship.

`tests/fixtures/checkbox-input-closure/compare.mjs` provides the pinned-output
raster comparison, not a DOM parity claim. See
`tests/fixtures/checkbox-input-closure/README.md` for reproducible upstream HTML
and retained PNG/report generation. It compares full md fields in five states
and the sm mixed indicator, requires nonblank references and zero changed RGBA
pixels, and fails when its reference prerequisite is missing. Full sm text/layout
and tooltip appearance are outside this capture matrix.

Checks run here: direct rustfmt on the new Rust test, Node syntax checks for both
browser suites and the reference generator, and `git diff --check`. No Cargo,
Chrome, browser runtime, raster comparison, manual device or spoken-output
verification was run. The coordinator owns all runtime/shared checks.

BLOCKED for appearance closure: supply `CHECKBOX_INPUT_REFERENCE_HTML` generated
from a clean built checkout at the pin, then run the declared raster suite with
the existing CDP browser and showcase and retain the passing PNG/report pairs.
No reference captures or passing comparison results are claimed here.

### Integration prerequisite repair

The coordinator's checkpoint `be9877316794e919036182c0bd93389079741c53`
passed both focused Rust suites (7 tests) and `checkbox_input` browser behavior,
but `checkbox_input_closure` failed before CDP because the upstream reference
HTML was not supplied. This was the documented missing reference, not a failing
pixel comparison or behavior assertion.

Moved the unchanged fail-closed raster comparison to the fixture directory as
`compare.mjs` (adjusting relative imports/font paths). It still requires the
pinned HTML, retains PNG/report pairs, and requires zero changed RGBA pixels.
It is an explicit prerequisite-dependent command, not an automatically selected
shared browser suite and not a silently skipped comparison.
`checkbox_input_closure` now runs independent native contract assertions against
the shared showcase: all three initial states, default md and six false flags,
linked visible labels, explicit sm, and focusable read-only/disabled click and
label guards. These assertions do not establish appearance parity.

Repair checks: Node syntax for both browser suites and both fixture scripts,
missing-reference fail-closed check, and `git diff --check`. Cargo and Chrome
were not run. Coordinator must rerun runtime suites. Appearance remains BLOCKED
on generated pinned upstream HTML and a passing retained raster report.

## CheckboxInput-closure-05 verification follow-up (agent-03)

Reviewed `AGENTS.md`, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification only).
Re-read the pinned component and English doc from the retained source files,
confirming blobs `749516c8c3ea7d2b2c705013c80b8607aa85c10b` and
`10c9c72ea384221a5e7b6a0d9da2f3cfaa69d10c`. Retrieved and read
`CheckboxInputBasic.doc.mjs` and `CheckboxInputBasic.tsx` from the same pin.
The Basic TSX has four controls, including mixed, despite the doc naming three.

No production changes: requirements `:05–08` already have implementations.
Focused executable coverage is declared in the closure evidence JSON:

- `checkbox_input` browser already exercises veto, manual async settlement,
  callback-before-action (acceptance requires the action to observe the prior
  callback's event/value), pending Spinner, explicit loading, and native
  mount/focus/blur and `FormData` (`on` when checked, absent when unchecked).
  Added direct input clicks to pending guards and explicit Spinner removal on
  successful settlement. No spoken-output claim is made.
- `every_status_links_its_message_and_only_error_is_invalid` adds SSR assertions
  for all three status types, custom message IDs, combined description/status
  references, and width on the whole field. Existing SSR tests cover linked
  hidden labels, semantic and custom label icons, and optional descriptions.
- `checkbox_input_closure` browser now checks the actual Basic recipe's four
  initial states, exact descriptions and links, plus accessibility-tree names
  and descriptions for checked/unchecked/disabled. This is behavioral evidence,
  not appearance evidence. The disabled demo has an extra required marker.

Checks run: direct rustfmt on `tests/checkbox_input.rs`, Node syntax checks on
both edited browser suites, and `git diff --check`. Cargo, browser runtime,
Chrome, raster comparisons, manual devices and spoken output were not run.
Coordinator must run `checkbox_input` and `checkbox_input_closure` Rust/browser
suites and shared checks.

BLOCKED for pinned appearance (`:08`): no built pinned upstream reference HTML,
reference PNGs or passing raster report were supplied. The existing reproducible
`tests/fixtures/checkbox-input-closure/reference.mjs` and `compare.mjs` compare
actual decoded RGBA pixels (zero changed pixels, nonblank upstream, retained
pairs/report), but their current full-field on/off cases use the separate
Showcase descriptions. Full Basic recipe closure additionally requires capture
coverage of the actual Basic arrangement/descriptions and its required-marker
adaptation, then a retained passing output comparison. Fixture changes are
outside this assignment's allowed paths; no DOM assertions are substituted for
that missing visual prerequisite. Parent checklist closure remains coordinator-owned.

## CheckboxInput-closure-09 verification follow-up (agent-03)

Read AGENTS.md, recovery notes and saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verification only). Retrieved and read CheckboxInput.tsx and the
IndeterminateState, Showcase and StatusVariations doc/TSX pairs from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected the current component and
showcase: all assigned interactions already exist; no production changes made.

`checkbox_input_closure` browser now asserts the exact initial child values
(true/false/true/false), native mixed state, visible dash and count; child-driven
mixed/checked/unchecked transitions; select-all Space on/off; and partial-to-all
label activation. It also toggles each of the three Showcase states by label
and Space, and verifies status initial values, message/type, description links,
error-only invalidity and persistent feedback after label/Space toggles.
Existing `checkbox_input` browser and Rust `checkbox_input` suites additionally
cover group activation and all status associations. These are behavioral tests,
not appearance evidence or spoken-output/device checks.

The explicit fixture `compare` suite now compares decoded RGBA output for the
initial partial select-all field and all three complete status fields as well
as the existing three-state captures. Reference generation uses actual built
upstream components and CSS, preserves pinned status message punctuation, and
checks the upstream revision and tracked cleanliness. PNG pairs and a report
are retained; nonblank references and zero changed pixels are required. This
is an isolated-field matrix, not full recipe-layout parity. Known adaptations:
Rust status messages add trailing periods, Rust flattens the nested group Stack,
and the Showcase follows its doc's three described states rather than the TSX's
two undescribed controls. No reference captures/passing comparison were supplied.

Checks: Node syntax checks for both browser suites and both fixture scripts,
missing-reference fail-closed assertion, and git diff --check. No Cargo, Chrome,
browser runtime, visual comparison, manual device or spoken-output checks run.
Coordinator must run declared runtime/shared suites. Appearance closure is
BLOCKED on a clean built pinned upstream checkout, generated
CHECKBOX_INPUT_REFERENCE_HTML, and retained passing PNG/report comparisons;
full recipe-layout coverage and disposition of the documented adaptations are
also required before claiming full pinned recipe parity.

### CheckboxInput-closure-09 integration assertion repair

Checkpoint `548394d8563343c69cc5a522e33a98f551a1947f` passed both focused
Rust suites and the existing `checkbox_input` browser suite, but the closure
suite mistook a mounted, CSS-hidden dash for a visible dash after selecting all.
`CheckboxIndicator` always renders both marks; `indicators.css` displays the dash
only for `data-checked="indeterminate"`. No production behavior needed changing.
The closure suite now checks computed display and positive bounding width/height
in every `expectGroup` assertion, requiring a painted dash only for partial
selection and a hidden dash for fully checked/unchecked selections.

Repair checks: Node syntax and JSON parsing, plus `git diff --check`. Cargo,
Chrome and browser runtime were not run; coordinator must rerun the declared
suites. The pinned-reference appearance prerequisites above remain BLOCKED.
