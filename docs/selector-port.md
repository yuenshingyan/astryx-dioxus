# Selector: native single-choice checkpoint

`src/selector/component.rs` composes Field with a native `<select>`. The caller owns the selected value; browser changes request a new value and reconcile to the caller's state. Native form behavior handles required selection and submission. Empty option values are reserved for the placeholder, and the first option wins when values are duplicated.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Selector/Selector.tsx` (`be45c18a41598401e9e9dc1265837de9297c363f`), its spec (`215561fd0c596ed5a55ebabcb39e55779e0a37d3`), and the Fruit showcase (`976425f99e0cb78977c10b2ed49d5f691a1ee6dd`). The adapted showcase retains the five fruits and uses the native picker; it deliberately declines Mango to demonstrate controlled rollback.

The CSS bundle check, all five Rust checks, and four Chrome suites passed. The focused suite verified the native label, required validation, accepted and rejected changes, and form data using dispatched change events. The status follow-up adds attached and detached caller-owned feedback. The Fruit example shows a detached error when the caller rejects Mango. Chrome verified that the error joins the accessible description without changing native validity, and that accepting Orange clears the error. The CSS bundle, all five Rust checks, and the Selector, Field, FieldStatus, and showcase-navigation Chrome suites passed. The loading follow-up adds caller-controlled `is_loading`. The native select exposes `aria-busy` and shows a decorative spinner while keeping supplied options available. Chrome verified retained focus, selection changes and form data while busy, and removal of the busy state afterward. The CSS bundle check, all five Rust checks, and the Selector, MultiSelector, FieldStatus, and showcase-navigation Chrome suites passed. The system picker UI, Spinner motion, and spoken feedback were not tested. These checks apply to the native checkpoint, not the rich selector below.

## Rich selector

`SelectorWithOptions` adds custom listbox and bottom-sheet presentations without changing `SelectorProps`, `SelectorChoice`, or the legacy `on_change: EventHandler<String>`. The rich field accepts `Option<String>` and requests `None` on clear. It uses `SelectorEntry` for string/object choices, dividers, and named groups. `start_icon` accepts either the existing `Icon` component or a noninteractive custom element. The form value comes from a hidden input; `is_required` is communicated to the label and assistive technology, not enforced by native constraint validation on the hidden input.

Comparison used the pinned `Selector.tsx`, `SelectorOption.tsx`, `hooks.ts`, `useSelectorPresentation.ts`, spec, and named templates. The rich port reuses Rust Field, InputGroup context, Item, BottomSheet, the native top-layer popover bridge, and rendered-text announcements. The searchable fruit, team sheet, clearable department, ghost toolbar, visibility layouts, grouped offices, and validation states are in `examples/showcase/selector.rs`. The toolbar and Save recipes show their demo feedback in a local status region rather than a Toast host. For shrinking values, give the field a width and allow its parent to shrink; the ghost toolbar shows a wrapping flex row. Custom trigger content should be noninteractive; use `SelectorOption` for built-in ellipsis. The standalone trigger's padding leaves room for the selected content to grow by a description line, whereas InputGroup fixes the trigger height and forces an inline `SelectorOption` value without affecting popup rows. See [SelectorOption](selector-option-port.md) for the `render_option` examples and focused verification.

### Selector-closure-01 verification follow-up

Reviewed `AGENTS.md`, both Selector port notes, `docs/queue-recovery.md`, and saved
commit `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That saved commit only repairs
the Stack Toast verifier target; there is no Selector patch to repeat. Downloaded
`packages/core/src/Selector/Selector.tsx` at pinned revision
`476a3153417dbf75c565f7df05b0784e94ddd59e` and verified its Git blob hash is
`be45c18a41598401e9e9dc1265837de9297c363f`. Compared its size/variant declarations,
status-placement fallback, and content-derived mark-column behavior with the current
rich Selector. The assigned behavior is already implemented; no production Rust,
showcase, or stylesheet changes were made.

`tests/selector_closure.rs` adds focused SSR assertions:

- Default medium/input/end, plus every explicit size × trigger-variant combination.
- The 72 severity × trigger-variant × status-placement × message-presence cases:
  error-only invalid state, default/fallback placement, status-icon substitution,
  inline/tooltip message ownership, and no dangling descriptions without messages.
- Start/end mark ordering, selected-only mark rendering, and unselected rows without
  empty leading/trailing mark slots, also when the field has no selected value.

`tests/selector_closure.browser.mjs` uses existing examples, without new fixtures. It
checks medium token height, input border/ghost transparency, the existing validation
messages and tooltip association, and actual open-row geometry: an unselected row's
content occupies the entire inner row width, whereas a selected row leaves room for
the end mark. This is a contract/geometry suite, **not a visual parity test**. The
existing executable `selector` browser and `selector_option` Rust suites are also
declared in `docs/closure-evidence/Selector-closure-01.json`.

Local checks: direct `rustfmt --edition 2024 tests/selector_closure.rs`, Node syntax
check for the new browser suite, JSON parsing, and `git diff --check`. Cargo, Chrome,
services, device checks, and assistive-technology speech checks were not run. The
coordinator must execute the declared suites; these declarations are not pass results.

**BLOCKED for pinned appearance:** reproducible reference captures of the pinned
Selector chrome (sizes, variants, statuses, and mark positions) and a test comparing
Rust output with those captures are missing. The existing SelectorOption raster
reference covers row content only, not Selector chrome. A pinned React capture recipe,
reference artifacts, and actual pixel comparisons must be supplied before appearance
closure; DOM or token geometry checks cannot substitute. The existing trigger-anchored
status-tooltip adaptation is retained and its interaction is not closed by SSR.
Parent closure and checklist updates remain with the coordinator.

### Selector-closure-01 integration repair

The coordinator's integration run at `709514ffb8f698a34dea41b599dadd5709d9a922`
reported all four `selector_closure` tests panicking before rendering: callback props
were constructed outside a Dioxus runtime. The test helper now accepts a cloneable
render factory, and every matrix case constructs its RSX inside the VirtualDom root.
This preserves every existing assertion and leaves production code unchanged.
Direct rustfmt, browser-suite syntax, evidence JSON parsing, and diff whitespace checks
were repeated; Cargo and Chrome execution remain deferred to the coordinator.
The pinned-appearance reference/comparison blocker above is unchanged.

### Selector-closure-01 status assertion repair

At integration checkpoint `cebe2dda40dc322c245bc9d46a0c992357904345`, three
closure tests passed; the status matrix failed because its negative inline-feedback
check also matched the tooltip's decorative `astryx-field-status__core-glyph` SVG.
The matrix now checks the actual `data-astryx-field-status` container marker:
present for inline messages and absent for tooltip messages. Tooltip role, description
association, and message assertions remain intact. Production code is unchanged.
Reviewed the saved upstream file again and verified its pinned Git blob hash.
Direct rustfmt, Node syntax, JSON parsing, and whitespace checks were run; no Cargo,
Chrome, or services were started. Runtime re-verification remains with the coordinator,
and the pinned-appearance capture/comparison blocker remains unchanged.

### Selector-closure-05 verification follow-up

Reviewed `AGENTS.md`, both component port notes, recovery notes, and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only, no Selector
work to repeat). Inspected pinned `Selector.tsx` (Git blob
`be45c18a41598401e9e9dc1265837de9297c363f`), `useSelectorPresentation.ts`, and
`hooks/useAdaptivePresentation.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Requirements 05–08 already exist in `SelectorWithOptions`; production code and CSS
are unchanged. The native checkpoint is not the rich-selector contract.

Extended `tests/selector_closure.rs` with named tests for all eight false defaults,
explicit clear/search/label/optionality/loading flags, fixed and initial adaptive
surfaces, readonly editing-surface removal, form submission, and disabled precedence.
Added a controlled-policy/adaptive showcase fixture in `examples/showcase/selector.rs`.
Extended `tests/selector_closure.browser.mjs` to assert rejected and accepted
selection/null callbacks against FormData, readonly identity/focus/blocked activation,
disabled precedence and focus/hover tooltip visibility, fixed sheet opening, and all
four compact/wide × fine/coarse adaptive resolutions using CDP emulation and actual
open popover/dialog listboxes. This is automated emulation, not manual device testing.
Computed opacity checks verify the readonly contract only, not pinned appearance.

Local checks: direct rustfmt on the two edited Rust files, Node syntax check,
evidence JSON parse, and `git diff --check`. Cargo, Chrome, services, and spoken-output
checks were not run; the coordinator must execute declared `selector_closure` and
existing `selector_option` Rust suites, plus `selector_closure` and existing `selector`
browser suites. Declarations in `docs/closure-evidence/Selector-closure-05.json` are
not pass results. Parent closure and checklist remain with the coordinator.

**BLOCKED for pinned appearance (08):** reproducible pinned React Selector chrome
captures including readonly and disabled states, a documented capture recipe, and an
executable raster comparison against Rust output are missing. Existing SelectorOption
row-only references exclude this chrome. No visual parity is claimed or inferred from
DOM, token, or computed-opacity assertions.

### Selector-closure-09 verification follow-up

Reviewed project instructions, both Selector port notes, recovery notes, and saved
commit `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only the Stack Toast verifier;
no Selector implementation to recover). Re-read pinned `Selector.tsx` and
`SelectorOption.tsx`; cached source Git blobs are respectively
`be45c18a41598401e9e9dc1265837de9297c363f` and
`756ef9631c19b6becd3c76f12b5604d3d8de5f6e`, matching revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Compared entry rendering,
start-icon precedence, renderer dispatch, grouped sizing, default strings and
rendered-text empty announcements with the current implementation. Requirements
09–12 already exist; production Rust and stylesheets are unchanged.

Extended `tests/selector_closure.rs` with:

- `mixed_entries_preserve_order_descriptions_icons_groups_and_disabled_ownership`:
  string/object entries, ordered divider/section, description/icon, selected and
  disabled attributes, default label-only trigger.
- `custom_renderers_replace_only_selectable_content_and_preserve_row_semantics`:
  helper and bare renderers, custom selected value, owner semantics, and structural
  entries that do not receive the option renderer.
- `labels_descriptions_and_start_artwork_preserve_standalone_and_group_shells`:
  semantic Icon/caller artwork, option-icon suppression, label/description references,
  standalone optional marker and InputGroup shell ownership.
- `default_and_caller_empty_text_and_placeholders_are_suppressed_while_loading`:
  default and overridden placeholders, rich/default empty text and loading suppression.

Added `SelectorContentExamples` in `examples/showcase/selector.rs` for mixed entries,
rich/default empty content and loading, bare popup content, and a 100px custom value
in standalone and grouped triggers. Extended `tests/selector_closure.browser.mjs`
with exact mixed-row content/state assertions, independent selected/highlighted rows,
disabled rejection, collapsed/expanded chevron rotation, actual DOM live-region writes
for default/rich empty list and search results (excluding aria-hidden decoration),
loading suppression, and measured tall-node growth/clipping. The announcement observer
records mutations of the real polite region; it does not infer speech from prop strings.
Existing `selector_option` browser assertions compare one-line/two-line heights and
InputGroup inline/ellipsis behavior. Existing `selector_option_closure` compares all
RGBA channels of the four row-content captures against the reproducible pinned React
reference, with font/viewport/source-hash and per-slot paint checks. Its crop excludes
owning rows and trigger chrome, so it is not evidence for their appearance.

Evidence and executable suite declarations are in
`docs/closure-evidence/Selector-closure-09.json`. Direct rustfmt, Node syntax,
JSON parsing, fixture hash validation and whitespace checks were run locally. Cargo,
Chrome, services, manual device checks and spoken-output checks were not run.
Coordinator must execute the declared Rust/browser suites; declarations are not pass
results. Parent closure and checklist changes remain with the coordinator.

**BLOCKED for pinned appearance (09–12):** supply reproducible pinned React reference
captures and a documented capture recipe covering owning selected/unselected/highlighted/
disabled rows, Field/InputGroup shells, icons/disclosure, one/two-line and tall custom
values, and empty/loading states, plus an executable raster comparison against Rust
output. The available row-content-only comparison cannot establish those appearances;
DOM, computed-style and geometry checks are not substitutes.

### Selector-closure-09 integration repair

At integration checkpoint `1997e7e1ae7949861c7599e58c73a7f93399ab81`, the focused
Rust suite failed to compile because the RSX prop parser treated the nested `if`
artwork expression as RSX rather than a Rust expression. The shell/artwork test now
constructs `start_icon` in an ordinary Rust binding inside the active render factory
and passes that binding to the component. All semantic/caller artwork cases and
assertions remain unchanged; no production code changed. Direct rustfmt, Node syntax,
evidence JSON parsing, and whitespace checks were repeated. Cargo and Chrome were
not run; runtime verification remains with the coordinator. The pinned-appearance
reference/capture/comparison blocker above remains unchanged.

### Selector-closure-17 verification follow-up

Reviewed `AGENTS.md`, README setup/workflow, both component port notes, recovery
notes, and saved commit `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That commit
only changes the Stack Toast verifier; there is no Selector patch to recover.
Downloaded and read all four assigned `.doc.mjs` files and their matching `.tsx`
recipes from `packages/cli/assets/templates/blocks/components/Selector/` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Recipe Git blob hashes:

- `SelectorShowcase.tsx`: `976425f99e0cb78977c10b2ed49d5f691a1ee6dd`
- `SelectorBottomSheet.tsx`: `e60b3d338889a907d24ae04c650f7bc12e80f3f3`
- `SelectorClearable.tsx`: `ef2ba913dd585c9a9c5e9709ed1f04fd9dc12c32`
- `SelectorGhostToolbar.tsx`: `f8df9d11ca98f497bd91fc22f824d66225835be0`

Inspected `examples/showcase/selector.rs` and `src/selector/with_options.rs`.
The four named patterns already exist; production code and CSS are unchanged.
Extended the existing executable `selector_closure` browser suite against those
actual examples, not replacement fixtures:

- **17:** mounted title, initial placeholder, exact five fruits, controlled Banana
  selection retained on reopen and replacement by Orange. The existing search and
  disabled Mango are asserted as adaptations, not attributed to the pinned recipe.
- **18:** compact mobile/coarse CDP emulation, open Team dialog/listbox, four teams,
  single-selection state retained on reopen, and replacement of Engineering by Design.
- **19:** initial Engineering, clearing to placeholder, absent clear button and zero
  selected rows after clearing, four departments, and reselection of Design. Existing
  controlled-policy assertions separately cover actual null callbacks and FormData.
- **20:** sibling order, ghost variants on both selectors and adjacent buttons,
  accessibility-tree names despite hidden labels, exact view/density options,
  independent selected values and both action messages. The existing local status
  region replaces upstream Toast and is not claimed as Toast parity. Earlier suite
  assertions cover transparent ghost paint and the warning description association.

`docs/closure-evidence/Selector-closure-17.json` names the executable suites and
these assertions. Local checks: Node syntax check, evidence JSON parsing, and
`git diff --check`. Cargo, Chrome, background services, manual device checks and
spoken-output checks were not run. The coordinator must run the declared suites;
these declarations are not runtime pass results. No new dependencies or approvals
are requested. Parent closure and checklist remain with the coordinator.

**BLOCKED for pinned appearance (17–20):** reproducible pinned React reference
captures and their documented capture recipe for the Fruit trigger/popup, compact
Team sheet, Department selected/cleared/reselected states, and ghost toolbar including
warning/action feedback are missing, as is an executable raster comparison of Rust
output against them. The existing SelectorOption row-only raster comparison excludes
these surfaces. DOM, accessibility-tree, token and geometry assertions do not prove
visual parity. Existing showcase search/disabled-fruit, string-value and local-status
adaptations remain explicitly outside a claim of exact upstream recipe fidelity.

### Selector-closure-21 verification follow-up

Reviewed project instructions, both port notes, recovery notes and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only; no Selector
patch to repeat). Downloaded and read the four assigned metadata files and matching
TSX recipes at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Recipe Git blobs:

- `SelectorOptionDescriptions.tsx`: `29d3264aaf3b4921ebe2afa0dd4c097b7785a420`
- `SelectorWithSections.tsx`: `a3f97ad410710f0b71b08f5374b1d65b0d9f9947`
- `SelectorWithStatus.tsx`: `daad6fa91bbde38b896bb3a6f22f6251d9de81b5`
- `useComboboxHookUsage.tsx`: `5936e935b1597e4cae52209d8bcc7b32a8d7679e`

Inspected current Selector implementation and actual showcase recipes. Requirements
21–23 already have behavioral implementations; no production code or CSS changed.
Extended executable `selector_closure` browser suite to assert exact description rows
and stacked popup geometry even in InputGroup, independent visibility selections and
Save feedback; all three office groups/seven options, cross-group arrow/Enter selection
and reopen persistence; initial validation values, exact role options, changes without
rewriting caller severity, error-only invalid state and persistent message references.
Existing `selector_option` browser suite measures exactly-one-line standalone growth,
fixed InputGroup height, inline layout and ellipsis. Existing `selector_closure` Rust
status matrix and mixed-entry section assertions are declared alongside these suites in
`docs/closure-evidence/Selector-closure-21.json`. Declarations are not pass results.

Local checks: Node syntax, evidence JSON parsing and `git diff --check`. Cargo, Chrome,
background services, manual device checks and spoken-output checks were not run.
Coordinator must run declared suites and retains parent/checklist closure.

**BLOCKED (24):** public `useCombobox` and Assign To Field are absent. TextInput now
accepts `onkeydown`, but still lacks native role/active-descendant/listbox bindings and
blur forwarding. Prerequisite: approval for coordinated TextInput API extension outside
allowed paths, shared hook/export ownership implementation, and filter/disabled/arrows/
Enter/Escape/focus tests on that public composition. A private Selector search input is
not an implementation of this requirement. No placeholder hook or example was added.

**BLOCKED for pinned appearance (21–23):** supply reproducible pinned React captures,
capture recipe and executable raster comparison for description triggers/popups and
InputGroup, grouped offices and validation states. Existing row-content-only references
exclude these surfaces. DOM/geometry checks do not establish visual parity. The existing
visibility recipe omits upstream lock/globe artwork and replaces Toast with local status;
offices and roles use label strings rather than upstream codes. These adaptations remain
explicitly outside exact upstream fidelity; no appearance closure is claimed.

### Selector-closure-21 integration focus repair

At integration checkpoint `512da74070dce2a9ef9767c01eb015a47b7e8df6`, all 12
`selector_closure` and five `selector_option` Rust tests passed. The browser failed
at the description recipe's post-selection focus assertion. Its synthetic `.click()`
opened a non-search popup without first focusing the trigger; unlike a pointer click,
that DOM method does not focus the button. Inspected Selector runtime and popover
focus ownership: non-search opening leaves focus in place and closing restores only
when focus was inside the popup. The test now explicitly focuses each description
trigger before opening and asserts focus before opening, while open, and after choosing
Public. No production code or CSS changed, and the focus assertion remains intact.
Re-read the four pinned metadata/TSX recipes; recipe Git blob hashes above still match.

Local checks: Node syntax, evidence JSON parsing, and `git diff --check`. No Cargo,
Chrome or services were run; the coordinator must re-run the declared suites. The
Selector:24 API/ownership approval and pinned-appearance reference/comparison blockers
above remain unchanged. No manual device or spoken-output checks are claimed.

### Remaining

- Selector:24: the standalone public `useCombobox` hook and its Assign To Field example are not ported. The current `TextInput` API cannot forward the role, active-descendant, keyboard, and blur bindings to its native input. Completing the source example without a parallel DOM binding requires a coordinated TextInput API extension.
- Selector:03/05/08/11–15: browser/device verification is pending for status and disabled tooltips, compact media resolution, focus/dismissal, actual one-line/two-line geometry and InputGroup clipping, live speech, keyboard sequences, and callback ordering. The status tooltip is associated with the trigger rather than a separate status-icon button. The port uses a below/flip anchor rather than the upstream non-search selected-row overlay; it does not port the upstream drag-to-pick/press tracking or software-keyboard positioning hold. No visual parity is claimed.
- Selector:17–23: the patterns are implemented in the showcase; browser rendering has not been checked in this pass. Cargo builds, tests, and browsers were not run for the rich selector.
