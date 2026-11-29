# Time Input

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
