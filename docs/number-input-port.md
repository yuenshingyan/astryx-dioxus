# NumberInput

The earlier port delegated editing, number validity and step mismatch to `type="number"`. The field now uses a text-backed spinbutton because native number controls will not preserve unreadable drafts or accept locale-formatted text. Typed and pasted text stays a draft until Enter or blur. The component clamps ordinary out-of-range commits, steps on an unmodified vertical arrow or a focused wheel gesture, and calls the existing controlled callback only for changed values (or clear activation). Empty drafts clear only if `has_clear` is enabled. Read-only controls submit their unedited value; disabled controls do not submit. Rejected drafts kept on blur use a hidden form input for the last committed value; editing the text or receiving a new value ends that substitution.

Source comparison: pinned Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, [`NumberInput.tsx`, `numberParser.ts`, `numberInputCommit.ts`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/NumberInput), [`useEntryErrorReport.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Field/useEntryErrorReport.ts), and the [five templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/NumberInput).

## Implemented in this pass

- **07:** Browser number symbols now follow the scoped `InternationalizationProvider` and English fallback, rather than the ambient DOM language or browser setting. Non-web parsing still uses English punctuation. Unclamped Enter commits keep the spelling the user entered until blur; clamps show the corrected value immediately. Stepping clears a draft even at a bound, without emitting an unchanged value, and does not step an impossible range.
- **13–17:** Kept the existing Progress, Team Size, and Discount examples. The status examples now use the pinned attached messages and stack gap. The named Quantity example is separate from the bounded form demo and uses the pinned label, placeholder, and initial value; formatting and steppers are still blocked.

## Verification only

- **01–06:** SSR tests cover inherited sizes, default and inherited requiredness versus native `required`, hidden label association, range attributes, units, clear visibility, and read-only/disabled attributes. Browser assertions cover default wheel interception, disabled precedence and read-only value retention and form submission. Attached/detached visual parity and the full severity matrix are unverified.
- **07–09, 11–12:** Browser cases cover commit boundaries under both the inherited `blur-or-enter` policy and the default `complete` policy, locale-formatted text insertion, range clamping, rejection retention, caller-status precedence, and rejected-blur form serialization. The tests assert DOM accessibility state and live-region text, not screen-reader delivery or clipboard behavior.
- **13–17:** SSR assertions cover the named examples' compositions as implemented; no rendered upstream comparison was run.

## Blocked

`NumberInputProps` is public and constructible/destructurable directly. Adding even an optional Dioxus prop breaks Rust struct literals and exhaustive destructuring; changing callback types breaks existing callers. Approval is needed to change the props or add a separate public API (which would also require editing `src/lib.rs`). Adding `Tooltip` to the shared placement enum would break exhaustive matches and require changes in `src/field/component.rs` and its consumers; a NumberInput-only placement API is another option.

| Requirement | Blocked behavior |
| --- | --- |
| 01 | Explicit `size`, tooltip status variant. |
| 02 | Required `on_change` and a number-only callback type when `has_clear` is false. |
| 03 | `disabled_message` and its focusable, read-only disabled presentation. |
| 04 | `is_optional`, `is_integer_only`, `has_auto_focus`. |
| 05 | `is_wheel_enabled` opt-out and fine-pointer steppers with mouse/pen hold and one release commit. |
| 06 | `format_value`, blurred display and `aria-valuetext`. |
| 08 | Fractional rejection with `is_integer_only`. |
| 09 | Per-field `entry_error_behavior` override. |
| 10 | `on_entry_error_change`, including payload and deduplicated lifecycle. |
| 12 | Caller event hooks, icon, label tooltip and control/container styling props. |
| 15 | Quantity rest text (`0 items`) and steppers. |

Local checks passed in the earlier pass: targeted Rust formatting, JavaScript syntax, a Node smoke test of the native `Intl` symbol helper, and `git diff --check`. Browser, Cargo, CSS bundle and visual checks are deferred to the coordinator.

## Closure assignment NumberInput-closure-01

Reviewed recovery notes and saved queue result at `f8e2af30`: NumberInput was
applied as `56344450bac774072103c5ead46594ceabeedffa`, not a missing patch.
Downloaded `NumberInput.tsx` from the pinned revision above and compared it
byte-for-byte with the available upstream source cache. No production changes
were made: the API approval blockers above still apply.

Added `number_input_closure` SSR tests for the six error/warning/success ×
attached/detached combinations (message ID/description, error-only invalidity,
placement and attached-only control icon), and default flags with `None`, zero,
and a fractional controlled value. The existing `number_input` SSR suite covers
all three inherited sizes, required/hidden label flags and disabled precedence.
Extended `number_input.browser` to exercise native text insertion and blur on
the default non-clearable Quantity: a fraction commits, empty text retains the
committed number, and zero remains a real value. Read-only checks now exercise
both vertical arrows and native text insertion in addition to wheel, full
opacity and form submission. Existing clear-button assertions observe `Empty`
and absent `aria-valuenow`/control value through the caller-owned state flow.
These are behavior assertions, not appearance comparisons or spoken-output tests.

Remaining prerequisites for these four requirements:

- **01:** Approval to extend the public props for explicit size and to expose
  tooltip status (shared `src/field/component.rs` is outside this assignment).
  Reproducible upstream captures of the size/severity/placement matrix and an
  executable pixel comparison are missing; no pinned visual parity is claimed.
- **02:** Approval for a breaking required callback and non-clearable number-only
  callback API. Rust `Option<f64>` currently maps both JS null and undefined to
  `None`; it does not distinguish those two empty states.
- **03:** Approval for `disabled_message` public API, plus its tooltip integration.
  Steppers do not exist on this props surface, so read-only stepper prevention
  cannot be certified. Native disabled currently wins, but differs from pinned
  upstream's always-focusable `aria-disabled` input (even without a message).
- **04:** Approval for optionality, integer-only and autofocus props. Optional /
  required exclusivity cannot be tested until that API decision is resolved.

This assignment ran only targeted `rustfmt`, `node --check` and
`git diff --check`. Cargo, Chrome, manual devices and screen readers were not
run; the coordinator must run declared suites. The assignment remains blocked
rather than closing any parent checklist item.

### Closure runtime repair

The coordinator's integration run at `a523cf8d` reported both closure SSR tests
panicking before assertions because their `on_change` handlers were constructed
outside a Dioxus runtime. Both fixtures now construct those handlers inside root
components passed to `VirtualDom::new_with_props`, rebuild the DOM, and render it
with `dioxus_ssr::render`. The severity/placement and controlled-value assertions
are unchanged. No production code changed. Targeted `rustfmt` and
`git diff --check` passed; Cargo and Chrome remain unrun per assignment rules.
The public API and visual-reference blockers above remain unchanged.

## Closure assignment NumberInput-closure-05

Reviewed `AGENTS.md`, the recovery notes, the saved port notes at `f8e2af30`,
and applied NumberInput history (`56344450`, `2cc9927d`, `ac720096`). Retrieved
and read `NumberInput.tsx`, `numberInputCommit.ts`, and `numberParser.ts` directly
from upstream revision `476a3153417dbf75c565f7df05b0784e94ddd59e`.
No component production code or CSS changed: the missing props still require
public API approval, not a repeat of the earlier implementation work.

Added the Fractional Steps showcase fixture and the executable
`number_input_closure` browser suite. Its explicit comparisons verify negative
fractional min, finer max, 0.125 stepping in both directions, units/placeholder,
Enter and blur clamps, unfiltered native text insertion, rejection retention,
valid-edit recovery, immediate wheel/clear changes, and callback counts (including
no duplicate Enter→blur commit or unchanged-bound callback). Modifier and
horizontal-only wheel events remain unconsumed. The new
`number_input_fractional_step_showcase_exposes_bounds_units_and_placeholder`
SSR test checks the fixture's controlled zero, bounds, units, clear label and
placeholder. Existing `number_input` browser coverage verifies default step 1,
German formatted text insertion, and a rejection alert masked by caller error.
Its impossible-range case now also asserts the error message, no committed ARIA
value, rejected re-edit retention, and empty-edit recovery.

Prerequisites still blocking full closure:

- **05:** Approval to extend `NumberInputProps` with `is_wheel_enabled` and
  `has_number_steppers` (or an approved alternative API). Opt-out, fine/coarse
  pointer visibility and mouse/pen repeat/release commits cannot be tested on
  the absent surface.
- **06:** Approval for `format_value` (or an approved alternative API) before
  formatted blurred display, raw focused display and formatted `aria-valuetext`
  can be implemented. Arbitrary bounds/step, units and placeholder are covered
  by behavior/SSR assertions, not visual parity.
- **07:** Existing commit/locale behavior is exercised, not reimplemented.
  CDP native text insertion exercises the pasted text payload but is not a
  real clipboard integration or manual device check.
- **08:** Approval for `is_integer_only` is required for fractional rejection.
  `Unreadable` and `OutOfRange` exist internally; no public rejection-kind
  callback exists (its API approval is recorded separately above). Existing
  tests assert invalidity, retained text, visible status and alert text, not
  spoken output.

No reproducible pinned appearance captures or executable pixel comparison are
available for this assignment; no visual parity is claimed. Those references
and an actual comparison are prerequisites for any appearance closure.
Targeted `rustfmt`, both browser scripts' `node --check`, and `git diff --check`
passed. Cargo, Chrome, browser execution, manual devices and spoken output were
not run. The coordinator must execute `number_input` and `number_input_closure`
Rust/browser suites; parent closure remains with the coordinator.

## Closure assignment NumberInput-closure-09

Read `AGENTS.md`, recovery notes, saved result `f8e2af30` and the pinned
`NumberInput.tsx`, `Field/useEntryErrorReport.ts`, and
`FormLayout/FormLayoutContext.ts`. The current component is byte-identical to
its saved `f8e2af30` version (SHA-256
`0936bf6900c18976a83468392ff2ea08e64f4e42726aafa60079689ce200b413`).
No production component or CSS changes were needed or made.

- **09:** Existing default-complete coverage in `number_input_closure` checks
  no invalid state/status while typing, rejection at Enter and retention on
  blur. Extended `number_input` exercises Enter under inherited blur-or-enter
  in addition to its existing blur case. Both settings share commit-only
  judging in production. Nearest FormLayout/fallback resolution is source
  inspected, not distinguishable from observable number behavior because the
  policies intentionally behave identically. The field override is absent.
- **10:** BLOCKED: the public props have no `on_entry_error_change` or public
  entry-error payload. No callback lifecycle/deduplication assertions can be
  made. Internal rejection recovery is not a substitute for reporting tests.
- **11:** Extended `number_input` covers success and errors with absent/empty
  messages, supplementing its existing warning and caller-error-with-message
  cases. Assertions check own rejection text, invalidity, `data-rejected`,
  status description association and valid correction restoring caller state.
  Existing masked-error assertions check the independent alert text while the
  caller message stays displayed. Added SSR test
  `number_input_message_less_caller_error_keeps_invalidity_without_dangling_status_id`
  checks initial caller invalidity, committed ARIA value, description, no
  dangling status ID/message, and no entry rejection for None/empty messages.
- **12:** Extended `number_input` checks exactly one FormData quantity value
  (`3`) after rejected Enter/blur/refocus/reblur, switching back to edited text
  on another invalid edit, then committed-value substitution again at blur.
  A showcase caller button replaces the value with `7`; assertions check
  rejection removal, visible input naming, hidden-input removal and FormData
  `['7']`. Existing AX/name and description checks remain executable.

Prerequisites: approval to extend/break public `NumberInputProps` (or an
approved alternative public API) for **09** per-field policy, **10** callback
and payload, and **12** focus/blur/keydown/Enter callbacks, start/label icons,
label tooltip and control/container styling. Public API changes cannot be
silently made under the project instructions. No reproducible upstream image
captures or executable image comparison are available; pinned appearance
remains BLOCKED on those references and a comparison test. DOM/AX assertions
are not visual parity or spoken-output evidence.

Ran targeted `rustfmt`, `node --check` on both declared browser suites, and
`git diff --check`; all passed. No Cargo, Chrome/browser execution, background
service, manual device or screen-reader checks were run. Coordinator must run
Rust/browser suites `number_input` and `number_input_closure`. Requirement 10
and the missing surfaces above remain blocked; parent closure is not changed.

### Closure-05 navigation readiness repair

Integration checkpoint `cecd067f` passed both focused Rust suites and the
`number_input` browser suite, then failed before closure behavior assertions:
`waitFor(input)` dereferenced a null fixture root while navigation was still
mounting. The closure browser suite now uses optional chaining only in its
initial readiness predicate. Missing root/input keeps polling; a mounted input
ends the wait. Subsequent behavior assertions remain unchanged and strict.
No production code changed.

`node --check tests/number_input_closure.browser.mjs`, an offline Node/VM
regression evaluating the actual readiness expression against absent-root,
absent-input and mounted-input documents, and `git diff --check` passed.
Cargo and browser execution were not run per assignment; the coordinator must
rerun the declared suites. Existing API approval and visual-reference blockers
remain unchanged.

## Closure assignment NumberInput-closure-13

Read `AGENTS.md`, recovery notes and saved result `f8e2af30`, including its
showcase implementation. Retrieved and read upstream `NumberInput.tsx` and the
four assigned templates directly at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The current component has no diff from the saved result; the four recipes
already exist. No production Rust, showcase or CSS changes were made.

Extended executable browser suite `number_input_closure` for the actual Progress
and Team Size recipes: initial values, units/bounds, clear emptiness/ARIA/button
removal/focus, restored clear action after entry, Enter and blur clamps, helper
ID resolution, and non-clearable range behavior. The same suite now deep-compares
the three status recipes' labels, values, severity, error-only invalidity,
resolved message/units descriptions and attached icons. Added SSR test
`number_input_showcase_status_controls_preserve_values_and_error_only_invalidity`
for values, ARIA values, description IDs, attached variants/icons and error-only
invalidity; extended existing named-pattern SSR coverage for Team Size's exact
placeholder. Existing Quantity browser coverage exercises fractional edits,
empty non-clearable retention, zero and accessible name.

**BLOCKED:** requirement 15 still needs approval to extend public
`NumberInputProps` (or an approved alternative API) for `format_value` and
`has_number_steppers`: the pinned Quantity formats resting text as `0 items`
and exposes steppers. Appearance for 13–16 also remains blocked: reproducible
pinned reference captures and an executable image comparison test are missing.
No DOM assertion here establishes visual parity; no manual device or spoken
output checks are claimed. Parent closure stays with the coordinator.

Ran direct targeted `rustfmt`, `node --check` for the extended browser script,
and `git diff --check`; passed. Cargo, Chrome/browser execution, full checks and
background services were not run per assignment instructions. Coordinator must
run declared Rust/browser suites `number_input` and `number_input_closure`.
Evidence mapping is `docs/closure-evidence/NumberInput-closure-13.json`.

## Closure assignment NumberInput-closure-17

Read `AGENTS.md`, recovery notes and saved result `f8e2af30`; fetched and read
pinned `NumberInputWithUnits.tsx` and `NumberInput.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The existing Discount recipe already
has initial 50, `Enter discount`, `%`, and bounds 0–100, as in the template.
The component is unchanged from the saved result; no production or CSS changes
were made.

Added `number_input_with_units_preserves_discount_suffix_and_range` to the
executable `number_input` SSR suite: exactly one spinbutton, visible/ARIA value,
bounds, placeholder, Discount label association, percent span description ID,
no invalidity and no clear button. Extended executable `number_input_closure`
browser coverage on the actual Discount recipe with initial props, Enter clamp
to 100, blur clamp to 0, arrow saturation at both bounds, fractional 12.5 commit
and non-clearable empty-draft retention. `expectDiscount` compares the retained
percent suffix and resolved description plus absence of invalidity after each
commit. Existing tests had only initial markup coverage for this recipe; status
Completion's percent interaction was not a substitute for Discount coverage.

**BLOCKED:** pinned appearance needs reproducible upstream reference captures
(with capture conditions) and an executable image comparison test. Neither is
available here, so DOM assertions do not establish visual parity. No manual
device or spoken-output checks are claimed. Parent closure remains with the
coordinator. Evidence: `docs/closure-evidence/NumberInput-closure-17.json`.

Targeted `rustfmt`, `node --check tests/number_input_closure.browser.mjs`, JSON
parsing and `git diff --check` passed. Cargo, Chrome/browser execution, full
shared checks and background services were not run per assignment instructions.
Coordinator must execute Rust `number_input` and browser `number_input_closure`.

### Closure-09 message-absence assertion repair

Checkpoint `cebe2dda` failed the message-less caller-error SSR test because its
`class="astryx-field-status` substring also matched the decorative
`astryx-field-status__core-glyph` inside the attached error icon. The test now
checks absence of the message renderer's `data-astryx-field-status` marker and
explicitly checks that the attached status icon remains present. Invalidity,
committed value, description, no dangling message ID and no rejection assertions
remain unchanged; production code is unchanged.

Targeted `rustfmt --check`, an offline regression against the coordinator's
actual failure HTML (including verification of the marker in the FieldStatus
renderer), and `git diff --check` passed. Cargo and Chrome were not run per
assignment rules; the coordinator must rerun the declared suites. Existing
public API approval and visual-reference blockers remain unchanged.
