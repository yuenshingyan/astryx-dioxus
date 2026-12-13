# Multi Selector: native listbox checkpoint

The Issue Labels example now uses the public hook; see the
[useMultiCombobox follow-up](use-multi-combobox-port.md) for its separate status.
The agent-08 notes below describe the earlier checkpoint.

## MultiSelector-closure-25 verification (agent-08)

Reviewed AGENTS.md, these notes, `docs/use-multi-combobox-port.md`, recovery
notes, and saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (its
patch changes only Stack Toast verification scripts). Inspected the current
Issue Labels showcase and public hook before considering recovery `2381ce6`;
no rich-selector recovery is needed for this independent example. Retrieved
`MultiSelector.doc.mjs`, `hooks.ts`, and CLI template
`MultiSelector/useMultiComboboxHookUsage.tsx` from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

**MultiSelector:25 behavior already exists; no production code changed.**
The input owns focus, uses the hook's option IDs for active descendants, and
prevents list mousedown from moving focus. Enter and click toggle the selection
without closing. Token removal restores input focus through its mounted handle.
The current named example uses the public hook, superseding the historical
example-local-hook checkpoint below.

Extended executable browser suite `multi_selector` to assert:

- Initially closed state, absent popup/active descendant, and selected Bug token.
- ArrowDown/ArrowUp active Bug/Documentation transitions with input focus;
  aria-controls resolves to a multiselect listbox containing the active option.
- Enter deselect/reselect updates both aria-checked and token presence, retaining
  the exact active option ID, open popup and input focus.
- Real CDP mouse press/release deselect/select/deselect updates checks and tokens,
  retaining the input focus, open popup and valid active descendant.
- Existing filtered Documentation token removal via native Enter and final Bug
  removal via native Space restore input focus; removing Documentation preserves
  Bug, query `doc`, and closed state. Removing the last token preserves the query.

Existing Rust `multi_selector_closure` remains an executable native-selector
regression suite (status, required/loading/disabled and label/description
assertions), not proof of these interactive example behaviors. No additional SSR
test was added as it cannot verify browser focus or native button activation.

`node --check tests/multi_selector.browser.mjs`, evidence JSON parsing and
`git diff --check` passed. Cargo, Chrome, services and shared checks were not
run, per assignment; coordinator must execute the declared suites. No manual
device, spoken-output or visual parity claim is made. This assigned behavior
has no pinned-appearance assertion; no DOM check is offered as a raster
comparison. Visual parity remains unverified and would require reproducible
pinned upstream reference captures and an executed port/reference raster test.
Parent closure stays with the coordinator.

## MultiSelector-closure-01 audit (agent-08)

**BLOCKED; no requirement closed.** The current `MultiSelector` is still the
native multiple select in `component.rs`; it has none of the size, variant,
trigger-display, indicator-position, or surface-presentation props assigned here.
No production code or tests were changed to simulate those missing contracts.

Reviewed Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: its own
patch changes only Stack Toast queue-verification scripts, not MultiSelector.
Its MultiSelector tree matches the current assigned implementation (including
the native browser suite and showcase). Reviewed `docs/queue-recovery.md` and
the saved rich implementation at `2381ce6afcfa68722da829eb782728f1a8a61a3c`
before considering recovery; that implementation is not integrated here.

Fetched and reviewed `packages/core/src/MultiSelector/MultiSelector.tsx` and
`MultiSelector.doc.mjs` from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The relevant contracts are:

- **MultiSelector:01:** upstream `useSize(sizeProp, 'md')`, `sizeStyles`
  sm/md/lg, and input/secondary/ghost trigger styles. The native port has no
  corresponding trigger or props.
- **MultiSelector:02:** upstream `renderTriggerContent` defaults to count;
  `formatValue` runs only for nonempty count/labels; badges default to three
  before +N. Labels also truncate after three. Saved `trigger_display_element` has the
  badges-before-formatter branch but joins all labels without upstream's
  three-label overflow; recovery alone is not proof of full fidelity.
- **MultiSelector:03:** upstream `renderItem` places the checkbox before or
  after the content for both ordinary and select-all rows. The native port
  has neither custom checkboxes nor a select-all row.
- **MultiSelector:04:** upstream delegates popover/bottom-sheet/adaptive to
  `useSelectorPresentation`; adaptive means compact coarse-pointer screens.
  A permanently visible native listbox does not implement any of these.

Prerequisite: coordinator integration (or explicit expanded edit permission) for
`src/lib.rs` public rich exports, `assets/styles/components/multi-selector.css`,
`assets/styles/order.txt`, and coordinator regeneration of `assets/astryx.css`,
together with the saved component/showcase files. Preserve the native component
API and Issue Labels coverage. Do not recover the entire commit blindly: it also
changes the checklist and README, outside this assignment.

Pinned appearance additionally requires reproducible executed upstream reference
captures for the assigned trigger/surface states, with pin, theme, fonts,
viewport, DPR and pointer metadata, plus a matching port/reference raster
comparison test. No such MultiSelector captures or comparison were available in
the inspected tree; DOM assertions cannot substitute for that comparison.

Existing executable `tests/multi_selector.browser.mjs` asserts native `multiple`
and missing-value validity, accessible Columns labeling, rollback to Name/Role,
repeated FormData values, and loading/focus preservation. Its Issue Labels
assertions exercise the separate combobox hook, not the missing rich selector.
None asserts :01–04. Adding assertions against nonexistent rich APIs or DOM
would only introduce known-failing tests, not verify these requirements.
No Cargo or Chrome execution, services, manual device checks, spoken-output
checks, or visual comparisons were performed for this assignment. Coordinator
must run the declared suite after integration and add focused rich-state tests.

## MultiSelector-closure-05 audit (agent-08)

**BLOCKED; :05–08 remain open.** Reviewed AGENTS.md, recovery notes, saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, current native component,
showcase/browser suite, and pinned `MultiSelector.tsx` / `MultiSelector.doc.mjs`
at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The saved result changes only
Stack Toast verification scripts. Recovery `2381ce6` preserves the native
`component.rs` and adds a **separate** `MultiSelectorWithOptions` in
`with_options.rs`, with types/runtime/styles and public exports; those rich
files are absent here. Do not replace the native API.

Added `tests/multi_selector_closure.rs` for the existing subset only:

- `native_status_severities_and_inline_placements`: error/warning/success ×
  attached/detached, control data-status, message description linkage,
  error-only aria-invalid, message ID/text and placement.
- `native_status_defaults_to_attached`: omitted placement renders attached.
- `native_disabled_loading_required_switches_are_independent`: all eight flag
  combinations assert native disabled/required, aria-required/busy, spinner
  presence and retained selected/name markup. This is not a FormData test.

Requirement boundaries:

- **:05:** native Field supports the three severities and two placements only.
  Tooltip and input/secondary/ghost variants are absent. Pinned
  `effectiveStatusVariant` detaches attached requests on non-input variants;
  `showStatusIcon` replaces disclosure except for detached. Recovery still uses
  InfoTip and needs that glyph behavior corrected after integration.
- **:06:** no read-only/create/clear/default-open props or popup exist here.
  Pinned defaults all four to false; true paths need rich-component tests,
  including create with search and default-open blocked by read-only/disabled.
- **:07:** the new tests cover disabled/loading/required on and off; existing
  `multi_selector` browser assertions cover loading focus, busy state, continued
  selection and repeated FormData values. Hidden-label, optional, select-all
  and search props are absent. Issue Labels search belongs to the separate hook
  and is not evidence for MultiSelector search.
- **:08:** native disabled blocks changes but also removes the native tab stop.
  No read-only combobox or disabledMessage exists. Pinned
  `isEffectivelyReadOnly = isReadOnly && !isDisabled`, tabIndex 0,
  aria-readonly/disabled, omitted disabled hidden inputs and guarded activation
  require rich recovery plus focused interaction/FormData tests. The retained
  selected markup assertion does not prove disabled form submission or focus.

Prerequisite: coordinator integration/expanded permission for `src/lib.rs`
rich exports, `assets/styles/components/multi-selector.css`, cascade order and
bundle regeneration alongside saved rich module/showcase recovery. Follow up
on saved InfoTip/disclosure and disabled-form discrepancies before closure.
Full-opacity read-only/dimmed disabled pinned appearance also needs reproducible
upstream captures (pin/theme/fonts/viewport/DPR/pointer metadata) and an executed
port/reference raster comparison test. None is available; SSR/DOM assertions
are not visual parity evidence.

No production code changed. Standalone rustfmt check for the added Rust file,
JSON parsing, `node --check tests/multi_selector.browser.mjs` and
`git diff --check` passed. No Cargo, Chrome, service, device, spoken-output or
visual comparison was run. Coordinator must execute `multi_selector_closure`
(Rust) and existing `multi_selector` (browser); parent closure stays open.

### Closure-05 runtime repair

The coordinator's integration run failed all three new SSR tests because
`render_element(rsx! { ... })` constructed event-handler props outside a Dioxus
runtime. Moved the same markup into runtime-owned fixture functions, mounted
with `VirtualDom::new` / `VirtualDom::new_with_props`, rebuilt, and rendered via
`dioxus_ssr::render`. All existing assertions and matrix cases remain unchanged;
no production code changed. Re-reviewed the pinned upstream status/read-only
contracts and prop documentation. This repair does not close the blockers above.

Standalone rustfmt, evidence JSON parsing, and `git diff --check` passed for the
repair. Cargo and Chrome were not run, per assignment; the coordinator must
rerun the declared suites to verify the runtime repair.

## MultiSelector-closure-09 audit (agent-08)

**BLOCKED; :09–12 remain open.** Read AGENTS.md, these port notes and
`docs/queue-recovery.md`; inspected current component, existing browser/SSR
coverage, saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack
Toast verification scripts in its patch), and recovery `2381ce6`. Retrieved and
reviewed upstream `MultiSelector.tsx` and `MultiSelector.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **:09:** native required `value: Vec<String>` / `on_change` already exist;
  existing browser `multi_selector` checks caller rollback, retained callback
  order and repeated `FormData` values. No `change_action` prop or hidden inputs
  exist. Native select serialization is not proof of one hidden input per value.
  Pinned upstream calls onChange before awaiting changeAction and omits hidden
  inputs when disabled. Recovery needs that disabled-form correction.
- **:10:** existing options support value/label/disabled only. Added
  `native_label_description_width_and_disabled_choice` asserts two rows, resolved
  labels and disabled selected choice markup. No strings/icons/sections/dividers
  or renderOption API exists; no renderer-exclusion claim is made.
- **:11:** no popup/action slot/grid exists. Recovery has grid rendering but
  `Row::action` excludes disabled options; stable grid role and keyboard,
  pointer/touch action isolation still need verification after integration.
- **:12:** new SSR test checks label `for` equals control ID, helper ID equals
  aria-describedby, helper text, and width 320px. Existing
  `native_disabled_loading_required_switches_are_independent` checks busy/spinner
  markup; browser `multi_selector` checks loading focus/selection preservation
  and the accessible Columns label/helper. Native label is required by the prop
  type. Start icon and Select... / Search... / Select all defaults are absent.

No production code changed: the existing native subset was inspected and test
coverage extended rather than replaced with a breaking rich API. Prerequisite:
coordinator integration or expanded permission for rich `src/lib.rs` exports,
`assets/styles/components/multi-selector.css`, cascade entry and bundle
regeneration alongside the saved rich modules/showcase. Preserve native API and
Issue Labels coverage; do not blindly recover unrelated checklist/README edits.
No pinned appearance closure is claimed: reproducible upstream captures with
pin/theme/fonts/viewport/DPR/pointer metadata and an executed raster comparison
are still missing. DOM assertions do not establish visual parity.

Standalone rustfmt and browser JavaScript syntax checks passed; evidence JSON
parsing and `git diff --check` passed. Cargo, Chrome, services, manual devices,
spoken output and raster comparisons were not run. Coordinator must execute
Rust `multi_selector_closure` and browser `multi_selector`; parent closure stays
with the coordinator.

## MultiSelector-closure-13 audit (agent-08)

**BLOCKED; :13–16 remain open.** Read AGENTS.md, port/recovery notes,
reviewed saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (its patch
only changes Stack Toast verification scripts), and inspected recovery
`2381ce6afcfa68722da829eb782728f1a8a61a3c`. Retrieved upstream
`MultiSelector.tsx` and `MultiSelector.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Current component/module files
have no diff from the saved result. The rich `with_options.rs`, `types.rs`,
and `popup_runtime.js` remain absent; the current export is the native listbox.

- **:13:** no search input, magnifier, query-clear button, empty-content props
  or polite search announcer exists. Pinned `handleSearchChange` announces
  counts; `useAnnounceRenderedText` handles rendered empty text excluding
  aria-hidden content, gated by open/not-loading/no-real-items/no-create-row.
  Neither the native loading spinner nor the separate Issue Labels hook
  proves this contract. No assigned behavior is testable on this component.
- **:14:** no search/create API or change descriptor exists. Pinned
  `getCreateQuery` checks trimmed case-insensitive label equality, search and
  loading; its synthetic row precedes select-all. Creation must append query,
  emit the descriptor, let the caller add its matching option in the same
  update, and clear search. Recovery alone is insufficient: saved `can_create`
  also excludes selected values, beyond upstream's label rule. Row/Enter,
  same-update and loading tests remain prerequisites after integration.
- **:15:** no renderTrigger API exists. Pinned caller trigger replaces the
  Field and built-in status/clear/spinner, receives anchor/ref/ID/handlers/ARIA,
  and leaves popup naming tied to label. Native label linkage is not evidence
  for replacement or popup naming. Needs integrated rich fixture and assertions.
- **:16:** no imperative handle, popup visibility or trigger-event props exist.
  Pinned handle delegates open/close/toggle/isOpen to presentation state, with
  onOpenChange from show/hide, click after toggle, focus callback before own
  handling and canceled key events excluded from caller onKeyDown. Needs rich
  integration and event-order/all-opening-and-closing-path assertions; native
  selection rollback does not verify visibility control.

Exact prerequisite: coordinator integration (or expanded edit permission) for
rich public exports in `src/lib.rs`, component styles in
`assets/styles/components/multi-selector.css`, cascade entry in
`assets/styles/order.txt`, and coordinator bundle regeneration, alongside the
saved rich modules/showcase while preserving the native API and Issue Labels.
Do not blindly restore unrelated checklist/README edits. Pinned appearance
also requires reproducible upstream reference rasters with pin, theme, fonts,
viewport, DPR and pointer metadata and an executed port/reference raster
comparison; no such reference/comparison was available here.

No production or test code changed: none of :13–16 exists on the current API,
so adding rich assertions would only create known failures. Existing Rust
`multi_selector_closure` assertions cover native label/description linkage,
status and disabled/loading/required markup; browser `multi_selector` compares
native selection rollback, repeated FormData values and loading focus, plus
separate Issue Labels interactions. These are executable regression suites,
not evidence closing :13–16. `node --check tests/multi_selector.browser.mjs`,
evidence JSON parsing and `git diff --check` passed. Cargo, Chrome, services,
manual device/spoken-output checks and raster comparisons were not run.
Coordinator must execute declared suites after integration; parent closure
remains with the coordinator.

## MultiSelector-closure-17 audit (agent-08)

**BLOCKED; :17–20 remain open.** Read AGENTS.md and recovery notes; reviewed
saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (its patch only
changes Stack Toast verification scripts) and recovery
`2381ce6afcfa68722da829eb782728f1a8a61a3c`. Current component, showcase and
browser suite have no diff from the saved result. Retrieved and reviewed pinned
`MultiSelector.tsx`, `MultiSelector.doc.mjs` and the CLI templates
`MultiSelectorBottomSheet.tsx`, `MultiSelectorColumnVisibilitySelector.tsx`, and
`MultiSelectorForm.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **:17:** current native API has only width, not container/control styling
  props or InputGroup integration. Pinned container props target Field, with no
  effect in InputGroup or horizontal-labels; control props target the painted
  box, not the trigger. Count/labels are recommended for single-line groups.
  Native `multiple` rows cannot verify grouped trigger wrapping. Recovery notes
  already flag grouped/horizontal verification as unfinished; do not claim the
  saved rich component proves this requirement.
- **:18:** current showcase has no Bottom Sheet recipe or selection surface.
  Pinned Teams recipe uses four teams, select-all and bottom-sheet presentation;
  selection and select-all handlers commit without hiding the surface. Saved
  rich showcase contains this recipe but its component is not integrated here.
  Needs executed toggle/deselect/select-all assertions that the same sheet
  stays open, then explicit dismissal, after integration.
- **:19:** current Columns listbox has a visible label, five options, no search,
  select-all or count trigger. Pinned recipe hides the accessible Columns label,
  has seven options, initially selects name/email/role/status and enables search,
  select-all and count. Saved rich recipe matches these props by inspection,
  not executable verification. Existing native accessible-name assertions do not
  prove hidden-label behavior or filtering/select-all/count updates.
- **:20:** native required on/off is already covered by
  `native_disabled_loading_required_switches_are_independent`: all eight flag
  combinations compare required and aria-required, disabled, busy and spinner
  presence while preserving name and selected markup. Browser `multi_selector`
  asserts empty required `validity.valueMissing`, valid selected values and
  repeated FormData entries. No `is_optional` prop or named Form Composition
  example exists here. Pinned form combines required labels-display columns
  with optional badges-display statuses and helper text; the saved rich recipe
  is not integrated. Native non-required is not proof of the optional marker.

No production or test code changed: existing tests already verify the available
required subset; adding assertions for absent APIs would create known failures.
Exact prerequisite: coordinator integration or expanded edit permission for
`src/lib.rs` rich public exports, `assets/styles/components/multi-selector.css`,
`assets/styles/order.txt`, and coordinator regeneration of `assets/astryx.css`,
alongside saved rich modules/showcase, preserving native API and Issue Labels.
Grouped/horizontal styling still needs implementation/audit and focused tests
after that integration; do not blindly restore unrelated checklist/README edits.

Pinned appearance additionally needs reproducible upstream reference captures
(pin, theme, font, viewport, DPR and pointer metadata) and an executable test
comparing port/reference rasters. No such MultiSelector reference/comparison is
available here. DOM checks are not visual parity evidence.

Evidence JSON parsing, `node --check tests/multi_selector.browser.mjs` and
`git diff --check` passed. Cargo, Chrome, services, manual devices, spoken
output and raster comparisons were not run. Coordinator must execute existing
Rust `multi_selector_closure` and browser `multi_selector` regression suites;
these do not close :17–20. Parent closure remains with the coordinator.

## MultiSelector-closure-21 audit (agent-08)

**BLOCKED; :21–24 remain open.** Read AGENTS.md, these port notes and
`docs/queue-recovery.md`. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: its patch changes only Stack Toast
verification scripts, and its component/showcase/browser files match this tree.
Reviewed recovery `2381ce6afcfa68722da829eb782728f1a8a61a3c`, including its
four assigned rich recipes, before considering new work. Retrieved upstream
`MultiSelector.tsx`, `MultiSelector.doc.mjs` and all four named CLI templates
from `meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **:21 — Ghost Toolbar:** pinned recipe combines Refresh/Export ghost buttons
  with hidden-label Columns/Status ghost selectors, labels-display selections
  initially Name/Email and Active, and tooltip warning status. Current showcase
  has none of this recipe; the native API has no variant or painted trigger.
  Recovery contains the recipe, but replaces upstream toast feedback with a
  status message. It needs integration and interaction/appearance verification,
  not another native-listbox imitation.
- **:22 — Searchable:** pinned Countries recipe has ten countries, empty initial
  selection, width 300, search, select-all and Select countries... placeholder.
  Upstream `handleSelectAll` toggles enabled *filtered* items and preserves
  selections outside that set. Neither search nor select-all exists on the
  current native MultiSelector. Issue Labels filtering tests exercise the
  separate hook, not this recipe. After integration, assert United filtering,
  selecting/deselecting both matches, preservation of an outside selection and
  restoration of all ten rows when clearing search.
- **:23 — Sectioned Permissions:** pinned recipe has Read (read_posts,
  read_comments, read_users) and Write (write_posts, write_comments) titled
  sections, width 300 and Select permissions... placeholder. Current
  `SelectorChoice` supports only flat value/label/disabled rows; there is no
  section API or recipe. Recovery includes both titled groups. It still needs
  rendered heading/order and cross-section selection assertions after integration.
- **:24 — standard showcase:** pinned recipe is an initially empty, controlled,
  300-wide Columns popup with Name/Email/Role/Status/Created and Select columns...
  placeholder. Current native Columns compatibility demo has the same five
  labels but is a required visible listbox and deliberately rejects Created.
  Existing rollback tests prove that different demo's behavior, not the standard
  popup recipe. Recovery contains the separate standard recipe; test acceptance
  of Created and multi-toggle/count updates there without removing compatibility
  coverage.

No production or test code changed: none of the four assigned recipes exists
on this base. Existing executable Rust `multi_selector_closure` checks native
label/description IDs, option labels, width, disabled choice, status placement
and required/loading switches. Existing browser `multi_selector` asserts native
multiple/required validity, caller rollback to Name/Role, repeated FormData values
and loading focus preservation. These actual assertions are regression coverage,
not evidence closing :21–24; adding rich assertions now would create known failures.

Exact prerequisite: coordinator integration or expanded edit permission for
`src/lib.rs` rich exports, `assets/styles/components/multi-selector.css`,
`assets/styles/order.txt`, and coordinator regeneration of `assets/astryx.css`,
alongside saved rich modules/showcase while preserving native API and current
Issue Labels examples/tests. Do not restore unrelated checklist/README changes.
Pinned appearance additionally requires reproducible upstream captures of these
four recipes (pin, theme, fonts, viewport, DPR and pointer metadata), and an
executed test comparing matching port/reference rasters. No such captures or
comparison are available; DOM assertions cannot establish visual parity.

Evidence JSON parsing, `node --check tests/multi_selector.browser.mjs` and
`git diff --check` passed. Cargo, Chrome, services, manual device checks, spoken
output and visual comparisons were not run. Coordinator must execute declared
regression suites and rich recipe/comparison tests after integration. Parent
closure remains with the coordinator.

## agent-08 checklist follow-up

Reviewed the pinned `MultiSelector.tsx`, `MultiSelector.doc.mjs`, `hooks.ts`, and
CLI templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The queue base
only exposes the native listbox; the separate saved commit
`2381ce6afcfa68722da829eb782728f1a8a61a3c` already contains a rich popup and the
seven rich examples. Do not reimplement those examples against the native
listbox or replace its public API to make the popup fit.

### Implemented

- **MultiSelector:25** — `useMultiCombobox — Issue Labels` reuses the saved
  example-local hook with existing Card, Item, and Token components. The input
  owns focus and points to the highlighted option; Enter and mouse clicks
  toggle membership without closing. Removing a token returns focus to the
  input. This example does not expose the separately tracked public hook API.

### Verification only

- The scoped browser suite retains native label, required, loading, rollback,
  and form serialization coverage. New assertions cover Issue Labels keyboard
  navigation, filtering, Enter, pointer selection, and token-removal focus.
- Once integrated, reuse the saved implementation for **:01–04, :06–07,
  :10, :12, :15, and :18–24** and verify the public behavior before marking
  anything complete. These items are present by inspection of the saved code,
  not verified on this queue base.
- No browser or Rust build was run for the queue follow-up. The checklist
  remains open.

### Blocked

- **MultiSelector:01–24** — Integrating the saved rich popup and examples needs
  `src/lib.rs` (public exports), `assets/styles/components/multi-selector.css`
  (component paint and layout), and `assets/styles/order.txt` (cascade entry).
  The coordinator must also regenerate `assets/astryx.css`. These files were
  not edited. When bringing in the saved work, retain the standalone Issue
  Labels example and its regression coverage from this follow-up.
- The saved branch still needs follow-up after integration: **:05** uses InfoTip
  instead of the disclosure-replacing status glyph; **:08–09** need a disabled
  precedence/form check (pinned upstream omits disabled hidden inputs, while the
  saved work renders them); **:11** needs a stable grid role and action access
  on disabled choices; **:13–14** need live-region, loading, and create event
  verification (the saved code also suppresses creation for an already selected
  value, beyond upstream's label check); **:16** needs focus and visibility
  callback coverage, including the disabled key path; **:17** needs grouped and
  horizontal layout verification for container overrides and single-line values.

## Earlier native verification

`src/multi_selector/` composes Field with a native multiple select. The caller owns selection; retained choices keep their callback order, and new choices are appended. Native form data submits repeated values in option order. The control reconciles to the caller's selection after a change, including when the caller declines it.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `MultiSelector/MultiSelector.tsx` (`eb891dd212e4c04947a41595e7b230bf9a5384ba`), its spec (`9a61b54f8a1d81bada344c65aff24ff35515f97e`), and the Columns showcase (`0e959329f9e61c181c424d759bd19c328727b620`). The adapted showcase retains the five column choices and uses a visible native listbox rather than the custom popup. It declines Created to demonstrate rollback.

The CSS bundle check, all five Rust checks, and four Chrome suites passed. The focused suite verified native labeling, required validation, selection order, rollback, and repeated form values using dispatched change events. The validation follow-up adds a description and caller-owned attached or detached status messages via Field. In the Columns showcase, rejecting Created preserves the committed selection and exposes the error in the listbox’s accessible description without changing native validity. Chrome verified that accepting another selection removes the error and keeps the help text. The CSS bundle check, all five Rust checks, and the MultiSelector, Selector, FieldStatus, and showcase-navigation Chrome suites passed. The loading follow-up adds caller-controlled `is_loading`. The native listbox exposes `aria-busy` and shows a decorative spinner without disabling the supplied options. Chrome verified preserved focus and form values when loading starts, continued selection through a dispatched change event, and removal of the busy state. The CSS bundle check, all five Rust checks, and the MultiSelector, Selector, FieldStatus, and showcase-navigation Chrome suites passed. Native keyboard selection, touch interaction, Spinner motion, and spoken feedback were not tested. The custom popup, rich options, search, tokens, select-all, and visual parity remain open. The checklist remains open.
