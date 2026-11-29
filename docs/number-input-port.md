# NumberInput

The earlier port delegated editing, number validity and step mismatch to `type="number"`. The field now uses a text-backed spinbutton because native number controls will not preserve unreadable drafts or accept locale-formatted text. Typed and pasted text stays a draft until Enter or blur. The component clamps ordinary out-of-range commits, steps on an unmodified vertical arrow or a focused wheel gesture, and calls the existing controlled callback only for changed values (or clear activation). Empty drafts clear only if `has_clear` is enabled. Read-only controls submit their unedited value; disabled controls do not submit. Rejected drafts kept on blur use a hidden form input for the last committed value; editing the text or receiving a new value ends that substitution.

Source comparison: pinned Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, [`NumberInput.tsx`, `numberParser.ts`, `numberInputCommit.ts`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/NumberInput), [`useEntryErrorReport.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Field/useEntryErrorReport.ts), and the [five templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/NumberInput). The implementation follows the pinned draft/commit separation, locale-first grouping resolution, grid/base stepping, status precedence, and blur/form distinction. Browser `Intl.NumberFormat` symbols come from the nearest DOM language or browser default; the non-web fallback uses English punctuation. The scoped `InternationalizationProvider` locale is not exposed to the parser. Both FormLayout policies use the same commit boundaries. Existing label, description, width, clear label and attached/detached status wiring remain available.

The showcase adds Progress, Team Size, and Discount from the pinned templates and labels the existing Quantity and statuses patterns. Quantity retains the existing bounded form demo. The statuses demo deliberately keeps Headcount detached to show that placement.

## Remaining requirements

The existing public `NumberInputProps` shape is preserved. It is constructible and destructurable directly, so adding even an optional Dioxus prop would break those Rust callers. Approval is needed to extend it (or to offer a separately named extensible API). A tooltip variant also needs an API decision: adding a case to the shared `FieldStatusPlacement` enum would break exhaustive matches outside NumberInput.

| Requirement | Remaining behavior or verification |
| --- | --- |
| 01 | Size is inherited (`sm`, `md`, `lg`, fallback `md`); explicit size and tooltip status remain missing. Verify the attached/detached severity matrix. |
| 02 | Existing controlled `Option<f64>` and clear semantics are retained; requiring `on_change` and enforcing a non-null callback type for non-clearable instances need an API decision. |
| 03 | `disabled_message` with focusable, read-only disabled presentation is missing. Verify read-only submission and step/wheel guards. |
| 04 | Explicit `is_optional`, `is_integer_only`, `has_auto_focus` are missing. Existing hidden/required/disabled states and inherited requiredness need verification. |
| 05 | `is_wheel_enabled` opt-out and `has_number_steppers` fine-pointer controls, including mouse/pen hold and one release commit, are missing. Verify default wheel and scroll behavior. |
| 06 | `format_value` and its blurred display and `aria-valuetext` are missing. Verify arbitrary bounds, step, units and placeholder. |
| 07 | Verify draft/Enter/blur, clear, stepping, locale paste and clamping in a browser. Locale follows DOM language rather than a scoped provider. |
| 08 | Fractional rejection requires integer-only configuration. Verify unreadable and empty-range rejection timing, text retention, invalid semantics and announcement. |
| 09 | Per-field `entry_error_behavior` override is missing. Verify identical commit-only behavior under both inherited policies. |
| 10 | `on_entry_error_change` and its payload/deduplicated reporting lifecycle are missing. |
| 11 | Verify caller error message precedence, rejection announcement and invalid state. |
| 12 | `on_focus`, `on_blur`, `on_key_down`, `on_enter`, icon, label tooltip, and control/container styling props are missing. Verify rejected-blur form serialization. |
| 13–14 | Verify Clearable and Range Constrained showcase patterns. |
| 15 | The Quantity showcase still needs upstream `format_value` (`0 items` at rest). |
| 16–17 | Verify Status Variants and With Units showcase patterns. |

Rust formatting, the CSS bundle check, JavaScript syntax checks, and two standalone Rust parser/commit checks passed. The browser regression was updated for text-backed editing; browser, visual, assistive technology and Cargo checks were not run for this change.
