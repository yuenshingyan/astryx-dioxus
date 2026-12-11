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
