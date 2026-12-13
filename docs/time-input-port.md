# Time Input

## Closure assignment TimeInput-closure-17 (focused tests; appearance blocked)

Read AGENTS.md, these port notes and `docs/queue-recovery.md`; reviewed saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification
only). Inspected current TimeInput and the cached pinned `TimeInput.tsx`, whose
Git blob is `9af114b38e0f90812530bcfe23134235a063471d`. Downloaded and read
all three named CLI source/metadata pairs directly from revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Source Git blobs:
Formats `148d7623319c6ff3f93deb008d7049aa1ef28970`, Increment
`ab705cb3f372ecf557ca855da5eab033f7edea7f`, States
`ef6c1a1406960a66c6a862b36d791a4dc8a46666`.

The metadata describes 12h and default states, although those two fields are
absent from the pinned TSX examples. The existing Rust showcase already includes
both, in addition to the source's 24h/seconds and disabled/status fields. Existing
production behavior was retained without CSS or component changes. Added stable
recipe IDs and controlled-value outputs only to the showcase.

Declared executable suites: Rust `time_input` and `time_input_closure`; browser
`time_input` and `time_input_closure` (with `SHOWCASE_URL`). New coverage:

- :17 Rust `formats_recipe_preserves_period_seconds_and_posted_iso_precision`
  compares midnight AM/noon PM and 24h second-precision display attributes and
  each hidden input's ISO value. Browser `time_input_closure` compares initial
  12h/24h/seconds displays, commits 12:05 AM/PM to 00:05/12:05, 23:59 to 23:59,
  and 23:59:58 without truncation, then checks closed fixed-format text.
- :18 browser `time_input_closure` compares exact controlled ISO values across
  two ArrowUp and two ArrowDown events: 09:00 → 09:15 → 09:30 → 09:15 → 09:00,
  then clears to empty. Existing `time_input` also checks the named recipe's
  stepping, and `time_input_closure` checks that coarse pointers
  retain this typed custom-increment field.
- :19 browser `time_input_closure` checks the initially empty/default field has
  no invalid/status selector and accepts 13:15; disabled is readonly/aria-disabled
  and cannot arrow-step. Error/warning/success compare their initial ISO values,
  exact messages, severity selectors, error-only aria-invalid and description
  associations, both before and after controlled edits. Existing Rust
  `caller_status_severity_optional_message_and_placement_preserve_accessibility`
  covers the status/ARIA matrix; existing browser `time_input` verifies disabled
  focus and the explanation tooltip.

Local checks passed: direct rustfmt, Node syntax for both browser suites,
JSON parse and `git diff --check`. No Cargo, Chrome, runtime suite, background
service, manual device check or spoken-output test ran. Assertions above are
coverage awaiting coordinator execution, not passing runtime evidence.

**BLOCKED TimeInput:17–:19 pinned appearance:** no reproducible pinned-upstream
reference captures for Formats, Increment and States are available. Prerequisite:
reference raster captures with viewport, browser/version, locale, fonts, theme,
pointer mode and reproducible capture procedure, then an executable comparison
against the Rust-rendered recipes. DOM assertions are not visual comparisons.
No placeholder reference or self-generated Rust baseline was added. Checklist,
queue plans, generated stylesheet and parent closure remain untouched.

## Closure assignment TimeInput-closure-13 (focused tests; partial, blocked)

### Integration repair

Reviewed checkpoint `ab77f164fd8bd287f020e588a01c246d48bff722` without
merging it and read the full supplied check log. The coordinator reported both
focused Rust suites and browser `time_input` passing. Browser
`time_input_closure` reached the late recipe section but timed out waiting for
`time-input-showcase` to return to text after the native Base-prop interactions.
The earlier fine/coarse/fine routing assertions had completed.

Recipe checks now navigate to a fresh fixture for each initial pointer mode,
with focus and empty controlled-output readiness checks. This isolates recipe
commits from earlier probes' focus/value/surface mutations; it does not retry a
failed assertion or remove the earlier live pointer-switch comparisons. Typed
recipe edits explicitly commit with Enter, so period-less `11:30` also commits
when the environment's default format is twelve-hour. Exact accepted ISO output,
clearing, rejected-window output and native min/max assertions remain.

No production code changed. Local Node syntax checks, evidence JSON parsing and
`git diff --check` passed. Cargo, Chrome, services and runtime suites were not
run, as instructed. The underlying late-switch cause was not reproduced locally;
the coordinator must rerun the declared suites to validate this fixture repair.
Existing appearance, sheet and physical-picker blockers below remain unchanged.

Read AGENTS.md, these port notes and recovery notes before changes; reviewed
saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification
only). Inspected current TimeInput and pinned upstream `TimeInput.tsx` (cached
Git blob `9af114b38e0f90812530bcfe23134235a063471d`) at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Downloaded and read both named CLI
metadata/source pairs from that revision. Showcase source blob is
`8334d58b3b06f7808919c4a57eaa57f3a6d4b140`; Constrained source blob is
`3ce662d841329cfecff09e6728a526089743ce57`.

Existing production behavior was retained; only focused tests and showcase test
probes changed. Declared coordinator suites: Rust `time_input`,
`time_input_closure`; browser `time_input`, `time_input_closure` (SHOWCASE_URL).

- :13 browser `time_input_closure` crosses caller error/warning/success with
  typed and native range rejection. It compares visible status to caller feedback
  only for error, otherwise to `Enter a valid time.`, asserts error styling/ARIA,
  compares typed callback payloads (no native typed callback), then restores each
  caller status after acceptance. A MutationObserver requires the rejection text
  in live-region writes even when the caller error stays visible. These assertions
  concern announcement delivery to DOM, not spoken output.
- :14 Rust assertion
  `placeholder_labels_descriptions_and_base_attributes_target_the_semantic_input`
  compares default/custom placeholder, label association, optional description and
  label-tooltip content, merged ARIA IDs, title and unique data attributes on the
  semantic input, including native. Browser `time_input_closure` focuses via the
  stored mounted handle, checks activeElement, empty focus/blur placeholder hints,
  label/description/data targeting, and exact change-before-input and
  change-before-key callback logs. Caller preventDefault does not undo built-in
  entry/arrow changes. DOM change, focus, blur and click callbacks are observed.
- :15 existing fine/coarse/fine assertions check the default showcase switches
  between text and native time input. New controlled recipe assertions commit
  and clear on both surfaces. This proves routing to the OS-owned input, not an
  opened physical OS picker or its device behavior.
- :16 new controlled Constrained recipe assertions accept inclusive 17:00/22:00,
  clear, reject 16:59/22:01 without committing, and compare native min/max. The
  original title, label, description and custom placeholder remain unchanged.

Local verification: direct rustfmt check, Node syntax checks for both browser
suites, evidence JSON parse and `git diff --check`. No Cargo, Chrome, runtime
suite, background service, manual device check or screen-reader speech test ran.
Runtime assertions above are declared coverage, not passing execution evidence;
the coordinator must run the suites. No CSS, generated stylesheet, checklist,
queue plan or parent closure changed.

**BLOCKED :15–:16 pinned appearance:** prerequisite is reproducible captures of
both recipes from the pinned upstream, with viewport, browser, locale, fonts,
theme and capture procedure, followed by an executable raster comparison against
Rust output. No such reference captures are available; DOM assertions do not
prove visual parity.

**BLOCKED :16 coarse constrained presentation:** the pinned Constrained source
uses `adaptive-bottom-sheet`, which this port does not implement. Prerequisites
are the upstream-owned shared wheel at `src/date_input/wheel.rs` and registration
in `src/date_input/mod.rs` (outside this assignment's allowlist), or explicit
approval to change that ownership boundary, then TimeInput sheet integration and
executable sheet/window assertions. No substitute or placeholder was added.
Actual open OS-picker verification for :15 additionally requires a suitable
device/browser and recorded observations; pointer emulation alone is not that
check.

## Closure assignment TimeInput-closure-09 (tests added; partial, blocked)

### Integration repair

Reviewed checkpoint `4a5834c06bc831c278a236faabc7e4f84a77ce80`'s supplied
check log without merging it. The coordinator reported both focused Rust suites
and browser `time_input` passing; browser `time_input_closure` timed out waiting
for the unreadable rejection after the fallback fixture's blur commit. Its helper
focused and blurred in the same JavaScript task without checking document focus.
The repaired browser suite brings its own target to the foreground, waits for
`document.hasFocus()`, focuses before editing, lets focus-triggered renders settle,
and asserts `activeElement` before and after a separate blur commit. Exact error
payload, message, styling, ARIA and callback-log comparisons remain unchanged.
No production code changed. Local Node syntax, evidence JSON parsing, and
`git diff --check` passed; no Cargo, Chrome, service, or runtime suite was run
for this repair. Coordinator rerun is required to confirm the timeout is fixed.

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verification only), recovery notes, current implementation, and pinned
upstream `TimeInput.tsx` / `useTypedTime.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Cached sources match the pinned
Git tree blobs `9af114b38e0f90812530bcfe23134235a063471d` and
`5131b0d31eaf73c8d4f00a7005a271dc7e21ddf3`. Existing production behavior
was retained; only tests and showcase test probes changed.

Declared executable suites for coordinator execution:

- Rust `time_input_closure`: new
  `caller_status_severity_optional_message_and_placement_preserve_accessibility`
  crosses warning/error/success, message present/absent, attached/detached and
  the existing tooltip adapter. Asserts severity selector, error-only
  `aria-invalid`, message association, tooltip role and default attached layout.
- Rust library unit test
  `time_input::typed_time::tests::twelve_hour_completeness_covers_every_hour_and_seconds_precision`
  checks all 24 hours with/without seconds, AM/PM completeness, unreadable hour
  and empty text. This is a library unit test, not a tracked integration suite;
  it is retained as assertion evidence but is not listed in the JSON `rust`
  suite array. The executable integration suites are `time_input` and
  `time_input_closure`; library unit tests require the coordinator's full suite.
- Browser `time_input_closure`: added `TimeInputEntryProbe` fixtures assert
  fallback Complete, nearest nested provider, own policy precedence in both
  directions, immediate complete range errors, deferred unreadable errors,
  Enter/blur retention, accepted/empty clearing, unchanged reports through a
  still-wrong edit, exact rejection payloads and duplicate suppression.
  Dynamic constraints, external value, disable and unmount/remount compare the
  exact callback log including null. Native rejection verifies deferred message,
  invalid selector/ARIA and withheld value without any typed callback.
  A MutationObserver compares live-region writes: no invalid-time announcement
  during a deferred edit, then the invalid-time message after Enter. This tests
  DOM announcement delivery, not screen-reader speech.
- Existing browser `time_input` covers Complete native bounds and blur
  restoration, typed Complete range errors and unreadable Enter rejection.

Local checks: direct rustfmt, Node syntax, evidence JSON parse and
`git diff --check`. Cargo, Chrome, all runtime suites and shared checks were
**not run**, as requested. No service, manual device check or spoken-output
claim. Coordinator must execute the declared suites; these assertions are not
reported as passing runtime evidence.

**BLOCKED TimeInput:09 API:** `FieldStatusPlacement` in
`src/field/component.rs` has no Tooltip variant; the allowlisted TimeInput uses
`has_status_tooltip` instead. Exact `status_variant: Tooltip` requires coordinator
permission to extend that shared enum and update exhaustive matches outside this
assignment's paths. No breaking API substitute was introduced.

**BLOCKED TimeInput:12 sheet clause:** the port lacks sheet presentation and
upstream-owned `DateInput/Wheel`; prerequisite implementation/permission is
`src/date_input/wheel.rs` and `src/date_input/mod.rs` outside this allowlist,
followed by executable sheet non-reporting tests.

**BLOCKED pinned appearance:** reproducible pinned-upstream captures, capture
environment metadata, and an executable raster comparison reference are missing.
The status DOM assertions do not establish visual parity. No CSS or generated
stylesheet changed. Checklist, queue plans and parent closure remain untouched.

## Closure assignment TimeInput-closure-05

Reviewed saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast
verification only), recovery notes, and pinned `TimeInput.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; verified the cached source's Git
blob hash is `9af114b38e0f90812530bcfe23134235a063471d`. Assigned :05–:08
behavior already exists; production code is unchanged.

Extended executable suites `time_input_closure` (Rust and browser) and
`time_input` (browser). Rust asserts sizes/default flags, seconds precision,
optional precedence/conflict diagnostic, hidden label marker, clock/spinner,
clear and grouped prefix/timezone content. Browser adds default minute stepping,
min/max arrow rejection, unchanged fractional steps, disabled hover explanation,
and a caller-released async probe comparing exact onChange/action order,
optimistic value versus uncommitted controlled value, pending spinner, mutation
lock, completion and clearing to None. The probe uses no timers or services.
Existing suites cover configured integer steps, typed/native range rejection,
form ISO precision, status content, disabled focus and caller-controlled loading.
The Dioxus adapter remains a scoped task with optimistic state, not React's
literal transition API.

Local verification: direct rustfmt, both Node syntax checks, JSON parse and
`git diff --check`. Cargo and browser execution deliberately deferred to the
coordinator, per assignment; no Chrome or background service started. Declared
coordinator suites: Rust `time_input`, `time_input_closure`; browser `time_input`,
`time_input_closure`. No manual device or spoken-output claims.

**BLOCKED pinned appearance:** reproducible reference captures from the pinned
upstream, with capture environment and an executable raster comparison, are
missing. DOM/content assertions above do not prove visual parity. Parent closure
and checklist remain untouched.

## Closure assignment TimeInput-closure-01 (partial; blocked)

Reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
`docs/queue-recovery.md` before changes. That saved tip changes only Stack Toast
verification, not TimeInput. Re-read pinned `TimeInput.tsx`, `TouchTimeField.tsx`,
`TimeWheels.tsx`, and `utils/timeFormat.ts` from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production TimeInput code was unchanged: typed/popover alias, forced native,
adaptive-native exceptions, legacy mapping/explicit priority, provider hour-cycle
preferences, and fixed-format native overlays already exist.

Added `tests/time_input_closure.rs` assertions
`explicit_presentations_override_every_legacy_selector` (all three legacy
selectors crossed with text/popover/native, native seconds/custom increment,
SSR adaptive typed default and no dialog) and
`provider_hour_cycle_preferences_and_fixed_formats_control_closed_text`
(preference overrides in both directions, explicit formats, ISO native values
and closed overlay text). Existing `tests/time_input.rs` also verifies the
omitted/default selector and posted ISO values.

Added a showcase contract section and executable
`tests/time_input_closure.browser.mjs`: fine/coarse/fine surface transitions,
legacy precedence, forced native with seconds and increment, adaptive seconds
and increment exceptions, popover alias without a dialog, and provider/fixed
closed values (including native overlay text). The browser expectation preserves
Intl's lowercase `pm` for en-GB; SSR currently uses English `PM`.

Verification here: direct rustfmt check, Node syntax check, actual locale.js
execution with a mocked Dioxus receive boundary for both preference tags, and
`git diff --check`. Cargo, Chrome, and shared suites were not run, per assignment.
Declared coordinator suites: Rust `time_input`, `time_input_closure`; browser
`time_input`, `time_input_closure` against the showcase mount using `SHOWCASE_URL`.

**BLOCKED TimeInput:01–02:** neither sheet presentation is in the current enum.
Upstream `TouchTimeField` and `TimeWheels` both import `DateInput/Wheel`. Completion
requires the shared wheel primitive at `src/date_input/wheel.rs` and its
`src/date_input/mod.rs` registration, or explicit approval to change upstream
ownership boundaries. Those paths are outside this assignment's allowlist.
No substitute sheet or misleading enum-only implementation was added.

**Unverified TimeInput:04 device clause:** the closed native overlay is covered
by assertions, not an opened OS picker. Showing that the open picker follows
device locale requires a real native-picker-capable device/browser with known
locale and recorded observations for a conflicting fixed closed format; no such
check was performed. No manual device or spoken-output claim is made. There are
no reproducible pinned TimeInput image captures or raster comparisons in this
contribution; DOM assertions do not establish appearance parity. Parent closure
remains with the coordinator.

## Queue follow-up: validation and locale

Reviewed the saved typed/adaptive implementation against
`476a3153417dbf75c565f7df05b0784e94ddd59e`, including `TimeInput.tsx`,
`useTypedTime.ts`, `TouchTimeField.tsx`, `TimeWheels.tsx`, `DateInput/Wheel.tsx`,
`DateInput/datePickerTouch.ts`, the shared time utilities, and the five CLI
examples. The typed, popover-alias, native and adaptive-native paths stayed in
place.

- Typed bounds and arrows now compare at the same precision as the emitted ISO
  value. Native range rejection uses one parse for feedback and commit, clears
  when constraints admit the rejected time, and restores the controlled value on
  blur without reporting a typed error.
- Locale handling now recognizes different hour/minute and minute/second
  separators and strips localized edge words with boundary checks. Closed
  twelve-hour text uses the sampled period for the displayed hour rather than a
  single AM or PM sample. This does not add full Unicode digit folding or Intl
  on SSR.
- Kept all five named examples; made the default States field controlled and
  clarified the Formats example. Constrained still demonstrates the bounds on
  the existing adaptive-native surface pending wheel support.

**Verification only:** Added focused Rust tests for parsing, precision, hour
cycle preferences, presentation priority, and SSR accessibility; extended the
browser suite for typed and native rejection, arrow steps, disabled focus, and
coarse-pointer adaptation. `rustfmt --check` on touched Rust files, Node syntax
and Intl smoke checks, and `git diff --check` passed. No Rust builds or tests,
browser runs, generated CSS, or shared checks were run in this worktree.
Physical OS pickers, visual parity, and spoken announcements remain unverified.

**Blocked implementation:** TimeInput:01–02 and the coarse variant of :16 need
DateInput's shared wheel primitive for both desktop `Wheel` and touch
`TimeWheels`. The upstream touch entry point re-exports TimeInput's `TimeWheels`,
which still depends on `DateInput/Wheel`. The prerequisite Rust paths are
`src/date_input/wheel.rs` (new) and `src/date_input/mod.rs`; no substitute was
added under TimeInput. For :09, a `Tooltip` value on the existing `status_variant`
needs the shared enum in `src/field/component.rs`; TimeInput retains its existing
`has_status_tooltip` adapter rather than breaking callers. Checklist unchanged.

## Typed and adaptive follow-up

Compared the implementation and the five CLI template metadata/source pairs with
revision `476a3153417dbf75c565f7df05b0784e94ddd59e`, including `TimeInput.tsx`,
`useTypedTime.ts`, `TouchTimeField.tsx`, `utils/timeFormat.ts`,
`utils/timeParser.ts` and `DateTimeInput/NativeTimeSegment.tsx`.

- `text-input` and `popover` render the typed field. The default switches to the
  OS picker on coarse pointers except with seconds or a custom increment.
  Explicit `native` forces the native control, including seconds. The deprecated
  selector maps to the requested presentations; explicit presentation wins.
  Unlike the pinned source's legacy `always` exception, the Rust `Always` mapping
  follows the requested forced-native mapping.
- Typed text and native edits share bounds checks; typed drafts report unreadable
  and out-of-range errors according to the explicit or inherited timing policy.
  Native rejections display feedback but don't enter the typed-error callback.
  The port retains its earlier overnight range behavior. Forms post ISO values.
  As with TextInput, `has_status_tooltip` selects the control-owned tooltip;
  `status_variant` retains the existing attached/detached Field API.
- Browser `Intl` resolves locale hour cycle (including `-u-hc-`), display digits,
  separators, and day periods for the closed value, independently of the OS picker.
  SSR uses a limited hour-cycle fallback and ASCII/English time text; complete
  locale-parser parity (all edge literals, flexible day periods, alternate input
  digit sets) remains open. The Rust async adapter uses a scoped task and optimistic
  signal rather than a React transition.
- The showcase has all five titles and arrangements. Constrained demonstrates
  the same reservation window but uses the default adaptive-native surface rather
  than the source's adaptive-bottom-sheet. The existing native form example remains
  available alongside the named patterns.

**Remaining implementation:** `bottom-sheet` and `adaptive-bottom-sheet` and their
live hour/minute/second/day-period wheel behavior (including bounds and the Save
close flow). The source uses `DateInput/Wheel` and `DateInput/datePickerTouch`'s
`TimeWheels`; the Rust port has neither upstream-owned wheel primitive. They were
not duplicated under TimeInput. The Constrained example's coarse-pointer sheet
therefore also remains open. Existing Field status layout and tooltip behavior
have not been compared visually. Rust builds, application/browser interactions,
actual OS picker behavior, and screen-reader announcements were not run in this
follow-up; the checklist remains open.

## Native range commit follow-up

The supplied TimeInput source and spec blob IDs below were verified against
upstream's tree at the pinned commit. TimeInput passes `min` and `max` to
`NativeTimeSegment`, which checks the range before committing (FR6). The Rust
native control now also withholds `on_change` for nonempty out-of-range edits
instead of relying on native form validation to stop a callback. Bounds are
inclusive, omitted seconds compare as zero, and an empty edit still reports
`None`. Unlike the upstream linear range check, the port preserves HTML's
overnight range when `min` is later than `max`.

Focused Rust tests exercise the callback decision for ordinary and one-sided
bounds, mixed precision, clearing, and overnight ranges. Native picker and
form validation remain browser-owned; this follow-up does not implement
FR13–FR15 rejection messages, announcements, or blur restoration, and did not
rerun browser checks. The checklist remains open.

## Earlier checkpoints

`src/time_input/` pairs Field with a native time input. Caller-supplied status can be attached or detached and is linked alongside the field description. An error sets `aria-invalid` without changing native time constraints. The browser owns editing and constraint validation. Values and bounds are local times without a date or time zone. By default the field accepts `HH:MM`; enabling seconds also accepts `HH:MM:SS` and reports changes with second precision. Clearing the field reports `None` on native change.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TimeInput/TimeInput.tsx` (`9af114b38e0f90812530bcfe23134235a063471d`), its spec (`ccbb5e61220861ca01a54d3a0f0d016ce7e8e1a1`), and the Time showcase (`8334d58b3b06f7808919c4a57eaa57f3a6d4b140`). The adapted example keeps the label and empty initial value but uses the native picker presentation and adds bounds.

All five Rust checks and three Chrome suites passed. Chrome verified label and description association, bounds and step validation, minute and second precision in form data, disabled form exclusion, and the callback using dispatched change events. The status follow-up passed the CSS bundle check, all five Rust checks, and the Time Input, Date Input, Date Time Input, Field, and showcase-navigation Chrome suites. The added Review time example uses a fixed lunch-break error; the component does not enforce that scheduling rule. Chrome verified detached placement, the accessible description, and unchanged native validity. The clear-action follow-up reuses Field’s InputClearButton. It appears only for a populated, enabled field when `has_clear` is set and requests `None`. It deliberately does not focus the native time control, matching upstream’s precaution against reopening the iOS picker. Chrome verified keyboard clearing, removal of the clear button, and no input, change, or focus event on the time control. The CSS bundle check, all five Rust checks, and five Chrome suites passed. The loading follow-up adds caller-controlled `is_loading`, exposing `aria-busy` and a decorative spinner before Clear without locking the native input. This follows the busy-state behavior of the pinned `DateTimeInput/NativeTimeSegment.tsx` (`648db20f8f8def045a768b540b651b86f7cba516`). Chrome verified retained focus, change handling and form data while busy, and clearing without refocusing the input. The CSS bundle check, all five Rust checks, and the TimeInput, DateInput, DateTimeInput, InputClearButton, and showcase-navigation Chrome suites passed. The system picker, Spinner motion, and spoken feedback were not tested. Custom presentation, hour-format controls, tooltip status, visual parity, and remaining catalog arrangements stay open.
