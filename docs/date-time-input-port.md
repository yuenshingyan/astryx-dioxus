# Date and Time Input: native picker checkpoint

## DateTimeInput-closure-17 (agent-07; requirements 17–20 only)

Read AGENTS.md, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification routing;
no DateTimeInput recovery patch to replay). Reviewed current DateTimeInput and
pinned source/doc at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Cached source/doc
Git blobs match `5c290d11c7c666ee828bc1403fcdeba00bfc882c` /
`fc9e27ced128aabd75768d95f401700ee81457a0`. Re-fetched the two named template
metadata files and Validation source; their blobs match `7d43d50f6e26047801295c41a59c57a1e115f35c`,
`244f2e18177045cc393bd7c58f06f409dd109cea` and `b902d474f5e7f357b2b5f67ce91ae628d1f05bbe`.

Existing production behavior was retained. No production or CSS changes.

- **17 (native subset):** Added five refusal fixtures to `date_time_input_closure`
  browser suite. Assertions compare visible time/date messages for caller warning,
  success, nonempty error, empty error and bare error. They assert retained time
  invalidity and description under a date error, and restored visible time error
  after date recovery. These are native bound refusals, not typed-entry tests.
- **18 (native subset):** Extended
  `disabled_segments_keep_the_combined_contract_and_describe_the_reason` to check
  both disabled description references, no negative tabindex, and no caller row
  class on native inputs. New browser DOM-contract fixture asserts change-before-
  caller-input/change order, mounted-ref focus on the date input, date-only ID/
  ARIA/description, row-only inline style/class, focusable readonly aria-disabled
  inputs, both disabled descriptions, canceled click/ArrowUp but uncanceled Tab,
  restored native values and unchanged controlled output on blocked edits, and
  caller callbacks still running on blocked date events. Existing browser suite
  retains actual Tab traversal and disabled-reason tooltip assertions.
- **19:** Pinned showcase metadata says desktop calendar/time and touch Date/Time
  sheet. This describes the example, not default routing: the pinned component
  docs explicitly default to `adaptive-native`. No native fixture is labeled a
  faithful implementation of that showcase.
- **20:** Existing scheduling recipe retained, with browser assertions added for
  all three pinned labels, ISO values, severities, messages, error-only invalidity,
  and edits retaining the caller-owned status. This checks semantics/interaction,
  not pinned appearance.

**BLOCKED (17 typed / callback-sensitive date precedence; 18 non-native surfaces;
19 pointer/sheet showcase):** There is still no DateTimeInput typed entry,
`onEntryErrorChange` or presentation API. Upstream allows caller date-error
replacement with that callback; the native-only port currently allows it without
such an API. Native tests document existing behavior, not that missing conditional
contract. Completion needs coordinator-supplied embeddable DateInput/TimeInput
entry contracts, callback API/re-exports and coordinated touch calendar/time
surfaces, or approval to edit their external owners and `src/lib.rs`. Do not
implement duplicate parsers or pretend the native inputs are typed entry.

**BLOCKED (pinned appearance, including Validation):** Reproducible reference
captures from the pinned original plus an executable actual-output image
comparison are required. Neither is available here; DOM/SSR assertions do not
prove visual parity. No manual device or spoken-output checks were performed.

Local checks: direct rustfmt, Node syntax checks for both browser suites, upstream
Git blob verification and `git diff --check`. Cargo and Chrome were not run by
instruction; all runtime assertions above await coordinator execution. Declared
executable suites: Rust `date_time_input`, `date_time_input_closure`; browser
`date_time_input`, `date_time_input_closure`. Evidence:
`docs/closure-evidence/DateTimeInput-closure-17.json`. Parent closure remains with
the coordinator.

## DateTimeInput-closure-13 (agent-07; requirements 13–16 only)

Read `AGENTS.md`, these port notes, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending coverage. The saved
DateTimeInput production files are unchanged in the current tree; the saved tip
itself repairs Stack Toast verification. No recovery patch was replayed.
Re-fetched and read pinned `DateTimeInput.tsx` and `DateTimeInput.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; Git blob hashes match
`5c290d11c7c666ee828bc1403fcdeba00bfc882c` and
`fc9e27ced128aabd75768d95f401700ee81457a0` respectively.

Existing native behavior was retained; no production, CSS, or showcase changes:

- **14:** `native_hints_follow_boundary_dates_without_hour_format_changing_iso_controls`
  checks second-precision min/max on the two boundary dates, no time bounds on
  the interior date, invariant native ISO values/step under both hour formats,
  and no attempt to override the native picker's locale using input attributes.
  `date_time_input_closure.browser` checks initial hint values, then removes
  native min/max attributes while leaving the component's props bounded. A
  refused date and time are now **natively valid**, yet still cannot reach the
  controlled output, under all eight existing policy fixtures. Custom constraint
  refusal and recovery remain covered. `date_time_input.browser` already compares
  the actual closed `14:30` / `2:30 PM` displays and unchanged ISO control values.
  These assertions do not inspect an OS-picker dialog.
- **16 (native subset):** Existing Complete/deferred time tests cover message,
  ARIA, segment severity, unchanged output, Enter/real blur, retained errors,
  accepted edits and empty-time clearing. Extended native-date assertions check
  no precommit invalid styling, shown styling/descriptions after Enter, retention
  across another refused date, and clearing an unavailable date with an empty
  edit. Date errors still wait for Enter/blur under either policy. Runtime checks
  are declared, not claimed to have run.

**BLOCKED (13, 15, typed/touch portions of 16):** DateTimeInput still exposes no
presentation/calendar/increment/preset props, typed entry, touch sheet, or date
entry-error callback. The private native refusal enum is not a typed rejection
API. Shared DateInput/TimeInput parsing and state remain owned by those components
(their private helpers are not embeddable entry contracts). Completion requires
coordinator-supplied shared typed-date/time entry contracts, Calendar-aware
conversion/rendering and coordinated touch surfaces, or approval to extend those
external owners and `src/lib.rs` exports. Do not duplicate those owners here or
add policy props with no working surface. The five rejection kinds, payloads,
deduplication, surface-exit null callback, typed timing, and announcement timing
cannot be verified against a missing DateTimeInput API. No absence-of-callback
assertion is presented as satisfying native/touch callback behavior.

No pinned appearance is claimed. Reproducible pinned reference captures and an
executable actual-output image comparison remain prerequisites for that claim;
DOM/SSR checks are not visual comparisons. No manual device or spoken-output
checks were performed. Local checks: direct rustfmt, Node syntax check, upstream
blob hashes, evidence JSON parsing and `git diff --check`. Cargo and Chrome were
not run by instruction. Coordinator must run `date_time_input` and
`date_time_input_closure` Rust suites and their `.browser` suites on the combined
commit. Evidence: `docs/closure-evidence/DateTimeInput-closure-13.json`; parent
closure remains with the coordinator.

## DateTimeInput-closure-09 (agent-07)

Reviewed AGENTS.md, recovery notes, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast routing only).
Rechecked cached DateTimeInput source and documentation against the Git tree at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; their blob hashes are
`5c290d11c7c666ee828bc1403fcdeba00bfc882c` and
`fc9e27ced128aabd75768d95f401700ee81457a0`.

No production code or styles changed: the native implementation already provides
these default/controlled/bounds paths. Added focused evidence for 09–12:

- `defaults_keep_both_segments_enabled_optional_and_without_end_actions` checks
  visible label, default `<label> time`, no optional marker, no required/locked/busy
  attributes, no clear button and no spinner with a populated controlled value.
- `helper_tooltip_width_and_empty_segment_placeholders_are_forwarded` checks
  shared helper descriptions, named info trigger and tooltip content, whole-field
  width, and both default placeholder strings. This is SSR, not visual parity.
- `controlled_minute_and_second_values_render_one_gregorian_form_value` checks
  separate ISO segment values, precision step and one named combined hidden value.
  The API is controlled (`Option<String>`; clearing requests `None`, corresponding
  to upstream `undefined`). There is no documented `defaultValue` prop.
- `date_time_input_closure` now uses a deterministic caller-owned completion gate
  to check change-before-action ordering, optimistic seconds/clear values while
  the controlled prop remains stale, spinner/read-only/busy state, blocked extra
  changes, and unlocking after completion. A separate native fixture checks custom
  date refusal, retained Gregorian output and recovery to an available date.
- `date_time_input` retains min/max boundary clamping, time rejection and interior
  date bound removal. Its 400px/399px geometry assertions now also check that the
  viewport did not change, stacked segments fill the row, and empty overlays use
  `Select a date` / `Select a time`. Geometry is not a visual comparison.

**BLOCKED (12 calendar portion):** DateTimeInput has no calendar prop or shared
calendar-aware entry surface. Completion requires shared DateInput typed parsing/
formatting and Calendar/touch conversion/rendering contracts for decimal digits,
eras/leap months and Temporal fallback, followed by DateTimeInput forwarding.
Approval to edit those external owners (and `src/lib.rs` for new public exports),
or completed coordinator contributions exposing those contracts, is required.
Provider calendar support alone does not implement this requirement.

**BLOCKED (pinned appearance):** reproducible captures of the pinned original
and an executable actual-output comparison are not available for this slice.
They are required before claiming visual parity; no DOM/SSR check is represented
as visual evidence. No manual device or spoken-output checks were performed.

Local checks: direct rustfmt, Node syntax checks for both browser suites, cached
upstream Git blob verification, evidence JSON parsing and `git diff --check`.
Cargo and Chrome were not run by instruction. The coordinator must execute
`date_time_input` and `date_time_input_closure` Rust/browser suites on the combined
commit. This evidence does not close the parent component.

## DateTimeInput-closure-05 (agent-07)

Repair follow-up: the coordinator's integration run passed both focused Rust
suites and `date_time_input`, but `date_time_input_closure` timed out at the
second native-date rejection's blur assertion. The browser probe now foregrounds
its own target and verifies document focus, focuses each native control **before**
editing its value, and asserts the control is active before blurring and inactive
afterward. It no longer focuses and blurs a date control in the same evaluation
after editing its value; that sequence can normalize native date segments before
the blur being tested. All rejection, policy, and controlled-output assertions
remain intact. No production code changed. Local repair checks: Node syntax,
evidence JSON parsing, and `git diff --check`; no Cargo or browser execution.
Coordinator rerun is required to verify the runtime repair.

Reviewed recovery notes and saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`:
that commit only repairs Stack Toast suite routing, not DateTimeInput. No saved
DateTimeInput changes were replayed. Verified cached upstream source/doc Git blob
hashes (`5c290d11c7c666ee828bc1403fcdeba00bfc882c` and
`fc9e27ced128aabd75768d95f401700ee81457a0`) against the tree pinned at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production code is unchanged. New focused evidence:

- **05:** `sizes_and_caller_statuses_apply_to_both_segments_under_either_entry_policy`
  checks omitted/md, sm, md, lg; warning/error/success with and without messages;
  both segment selectors, error-only ARIA invalidity, shared descriptions, and
  detached feedback under both entry policies. This is rendering coverage, not
  visual parity. DateTimeInput exposes no status-variant prop.
- **08:** `date_time_input_closure` browser suite exercises default Complete,
  each explicit policy, inherited defaults, both explicit-over-layout overrides,
  and a nested nearest layout. It asserts rejected changes never reach the
  controlled output; message, ARIA and segment severity timing; Enter and blur;
  retention through another invalid edit; accepted/empty clearing; and native
  date deferral under either policy. Showcase fixtures are explicitly native.
  Caller status independence under both policies is also checked in Rust.

**BLOCKED:** 06 has no month-count/week-start props or pointer/sheet surfaces in
DateTimeInput. Completion needs shared Calendar month-count/week-start support,
embeddable DateInput entry/popover contracts, and the upstream-owned touch month
scroller/wheels, outside this assignment's allowed files. Do not add ignored props
and call this complete. 07 has no DateTimeInput calendar prop or calendar-aware
entry/grid. The provider now DOES expose `calendar` and `use_calendar_system`;
the older checkpoint below describing missing provider support is historical.
Completion needs shared DateInput calendar parsing/formatting and Calendar/touch
calendar conversion/rendering, then DateTimeInput forwarding and surface selection.
Approval to extend those external owners (or completed coordinator contributions)
is required. Typed-surface coverage of 08 remains blocked by those shared entry
contracts. Pinned appearance for 05 remains unverified: reproducible upstream
captures of the size/status matrix and an executable output-comparison test are
required; SSR/DOM assertions are not a substitute.

Local verification: targeted rustfmt, Node syntax check and `git diff --check`
only. Cargo, Chrome, device checks, spoken output and visual comparisons were not
run; executable Rust/browser suites are declared in the closure evidence for the
coordinator. This does not close the parent component.

## DateTimeInput checklist pass (agent-07)

Compared the saved native implementation and the pinned `DateTimeInput.tsx`,
`NativeDateSegment.tsx`, `NativeTimeSegment.tsx`, `TouchDateTimeField.tsx`, English
component doc, and both named templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

### Implemented in the native surface

- **03, 14:** The browser formats closed Gregorian date and time text using the
  provider locale. An explicit `hour_format` (`TwelveHour` or `TwentyFourHour`)
  overrides the locale hour-cycle extension. Seconds display when enabled. The
  real date/time inputs keep their ISO values and native picker locale, and
  focused editable inputs show the native segments. Server rendering falls back
  to the native controls until browser formatting is available.
- **14, 16, 18:** Valid native `input` events now use the same commit path as
  `change`, before the caller's DOM callback. A following `change` for the same
  value does not request the edit twice. An empty `input` event alone is not a
  clear, since an unfinished native edit can temporarily have an empty value.
- **18:** The shared tooltip controller shows the disabled reason on row hover
  or focus in either segment. Both native inputs reference that reason without
  adding a tab stop or setting HTML `disabled` on the inputs. Tab and Shift+Tab
  remain available while native editing is blocked.
- **20:** The named validation example uses a bounded vertical Stack and retains
  the three pinned scheduling values and messages. The separate native-format
  example demonstrates a provider hour cycle, an explicit override, and the
  disabled reason.

### Verification only / pending coordinator checks

- **05, 08–11:** Existing size and status props, FormLayout policy, labels and
  field options, controlled ISO value and async/loading behavior, and intrinsic
  segment wrapping were retained. The 400px/399px wrap is covered by a browser
  assertion that changes container width without resizing the viewport.
- **12, 14–18 (native only):** Existing date/time bounds and custom date rules,
  deferred native date rejection, time rejection policy, message precedence,
  date-only ID/ref/attributes, and row-level control styling were reviewed. The
  SSR and browser tests cover native attributes, time rejection on input, date
  rejection on Enter, and the disabled description. Native surfaces do not
  emit typed-text rejection callbacks.
- Ran targeted `rustfmt --check`, `git diff --check`, browser-test JS syntax
  checking, and a Node test of the display bridge (explicit and locale hour
  cycles, seconds, empty values). No Rust build/test, browser, or CSS bundle
  regeneration was run for this pass. OS picker behavior and visual parity
  remain unverified.

### Blocked / still open

- **01–02, 04, 06, 13, 15–17 (typed/sheet), 19:** The port is still native on
  both pointer types. Do not interpret the native demo as implementing
  `adaptive-native` or use the template's description to select a different
  default. The existing standalone DateInput/TimeInput components own their
  editing state and render whole fields; they are not embeddable segments for
  this two-segment field. Shared entry and rendering contracts are needed in
  `src/date_input/mod.rs`, `src/date_input/component.rs`,
  `src/date_input/typed_date.rs`, `src/time_input/mod.rs`,
  `src/time_input/component.rs`, `src/time_input/typed_time.rs`, and
  `src/time_input/locale.rs` before wiring the presentation and legacy mapping,
  adaptive time fallback, typed keyboard/preset behavior, typed rejection and
  callback lifetime, and the main pointer/touch showcase. The coordinated sheet
  also needs ports of the pinned shared `MonthScroller.tsx`,
  `MonthYearWheels.tsx`, `Wheel.tsx`, `datePickerTouch.tsx`, and
  `timeWheelRules.ts` (`src/date_input/month_scroller.rs`,
  `src/date_input/month_year_wheels.rs`, `src/date_input/wheel.rs`,
  `src/date_input/date_picker_touch.rs`, and `src/time_input/time_wheel_rules.rs`
  are absent). New public presentation/legacy types would need re-exports in
  `src/lib.rs`.
- **07, 12–13 (calendar systems):** The locale accessor exists, but the provider
  and calendar machinery do not forward the pinned calendar contract. Calendar
  defaults need `src/i18n/internationalization_provider.rs`,
  `src/i18n/internationalization_context.rs`, and `src/i18n/mod.rs`;
  calendar-specific formatting and parsing need the shared Calendar and
  DateInput contracts (`src/calendar/component.rs`, `src/date_input/typed_date.rs`,
  `src/date_input/locale.js`), not a second parser in DateTimeInput. Non-Gregorian surfaces, conversion (including Temporal
  fallback, eras and leap months), and explicit-native override warnings remain
  open. None of these external files were changed.

## Native follow-up

Compared the existing port against `DateTimeInput.tsx`, `NativeDateSegment.tsx`,
`NativeTimeSegment.tsx`, `TouchDateTimeField.tsx`, the English component doc,
and both DateTimeInput templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The port still renders native date and time controls on all pointers. In the pinned
source, that is the explicit `native` surface, **not** the default. The default
is `adaptive-native`; the main showcase's description of a touch sheet does not
change that default.

The follow-up enforces bounds and caller availability rules before reporting a
combined value. Date changes keep the existing boundary-day time adjustment.
A refused native date becomes a field error at Enter or blur; a refused native
time follows the explicit policy, nearest FormLayout default, or `Complete`.
The date rejection takes precedence over the time message, and warnings and
success cannot replace a rejection. Both controls expose the disabled reason as
an accessible description. The date input receives the mounted callback, ID,
and caller ARIA; control styles apply to the row. Asynchronous change actions run
after the change callback and hold the optimistic datetime or clear while both
segments are locked. The row wraps at 400px of available space, including when
clear or loading is shown. Scheduling validation now presents the pinned
booking error, outside-hours warning, and confirmation examples on native controls.

**Remaining at that checkpoint:** The Rust DateInput and TimeInput modules did
not expose the upstream shared typed-entry hooks, and the provider did not
supply the needed locale/hour-cycle or calendar integration. Without duplicating those owners, this slice does not implement
presentation selection or deprecated `nativePicker` mapping/precedence; the
fine-pointer typed calendar and time (including arrow cadence, preset list, two
months, and configurable week start); the coordinated Date/Time sheet (one
swipe-paged month and cadence-independent wheels); or adaptive per-segment
fallbacks and explicit-native calendar warnings. Closed hour-format localization,
calendar/Temporal conversion and parsing (decimal digits, eras, and leap months),
and typed date/time rejection states, deduplicated date callback/clear on surface
exit, and typed message retention/precedence remain open. The disabled reason is
not a visible hover/focus tooltip. The pointer/sheet showcase still needs those
surfaces. The existing bounded demo keeps its explicit `Time` accessible name;
the scheduling examples use the new `<label> time` default. No Cargo build or
browser was run for this follow-up.

## Prior native checkpoints

`src/date_time_input/` renders separate native date and time segments and reports one local ISO datetime, without a time zone. A time picked before a date is retained as a draft. Picking the date first uses the browser's current local time as a default. When named, the form submits one combined value rather than separate segments. The renderer does not read the clock until a date-first change needs a default.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `DateTimeInput/DateTimeInput.tsx` (`5c290d11c7c666ee828bc1403fcdeba00bfc882c`), its spec (`01567226dfc0172f9f8385030b4e72c1510198d6`), and the Meeting time showcase (`68102e9d323e001f71a53bb5c6771d9956df0db4`). The adapted showcase starts empty and omits the custom clear button.

All five Rust checks and five Chrome suites passed. The focused test dispatched segment changes and checked labels, time-first entry, combined form data, clearing, and a date-first default. The status follow-up uses Field to show one detached caller-owned message. Both segments reference that message and the optional field description. Error status marks both segments `aria-invalid` without changing native validity. The local Review example demonstrates a fixed booking conflict; it does not check availability. The CSS bundle check, all five Rust checks, and the DateTimeInput, DateInput, TimeInput, Field, and showcase-navigation Chrome suites passed. Chrome verified the shared accessible description, detached placement, and unchanged native validity. The bounds follow-up adds inclusive local ISO `min` and `max`. The date control uses their date portions; the time control uses a bound only on its corresponding date. Changing to a boundary date clamps the existing, drafted, or default time to that date’s limits. Native validation still owns subsequent time edits. The CSS bundle check, all five Rust checks, and the DateTimeInput, DateInput, TimeInput, and showcase-navigation Chrome suites passed. Chrome verified boundary clamping and native time validity, and that time bounds clear on an interior date. System picker interaction, spoken feedback, controlled rejection and reset behavior, custom and adaptive pickers, and visual parity remain open. The clear-action follow-up reuses Field’s InputClearButton. With `has_clear`, an enabled field with a combined value can request clearing that value and discard any pending draft. Native mode does not refocus either picker segment. The CSS bundle check, all five Rust checks, and five Chrome suites passed. Chrome verified Enter activation, both segments and the named form value clearing, and no input, change, or focus event on either segment. The loading follow-up adds caller-controlled `is_loading`. Both native segments stay focusable but become read-only and expose `aria-busy`. A decorative spinner replaces Clear while the combined value remains in form data. Chrome verified retained focus, suppression of change requests, and restoration of editing and Clear after loading. The CSS bundle check, all five Rust checks, and the DateTimeInput, DateInput, TimeInput, InputClearButton, and showcase-navigation Chrome suites passed. The system picker, Spinner motion, spoken feedback, and visual parity were not tested. The checklist remains open.
