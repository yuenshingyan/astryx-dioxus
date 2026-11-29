# Date and Time Input: native picker checkpoint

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

**Remaining:** The Rust DateInput and TimeInput modules do not yet expose the
upstream shared typed-entry hooks, and the provider has no locale/hour-cycle or
calendar accessor. Without duplicating those owners, this slice does not implement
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
