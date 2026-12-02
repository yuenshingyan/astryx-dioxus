# useInputStatusIcon port

Audited against Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook and tests](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks), the FieldStatus and Icon docs, and the [`Coupon Code Status` template](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useInputStatusIconHookUsage.tsx).

## Implemented

- **01–04:** The public `use_input_status_icon` accepts optional `FieldStatusInput` (error, warning, success), `InputStatusVariant` (attached by default), `is_in_group` (false by default), and `IconSize` (`xsm`, `sm`, `md` by default, `lg`). No status, detached, or grouped returns no affordance. Tooltip without a nonblank message returns a plain glyph.
- **05–06:** The tooltip variant uses a native button with a localized severity name (`@astryx.input.statusButton.*`). The shared tooltip manager handles focus, hover, Escape and outside dismissal, and activation by touch or virtual click can hold the message open. The trigger and input reference the same renderer-owned tooltip, including when it is closed. The hook emits no reference when it emits no tooltip.
- **07:** The caller renders the affordance alongside the native control inside its border and merges the returned ID with its other descriptions. The caller still renders the `Field`/`FieldStatus` message box for attached or detached status; the hook does not own validation or field messaging. The named **useInputStatusIcon — Coupon Code Status** example shows all three variants, `SAVE10` → `SAVE20`, and the switch from a message-box ID to a tooltip ID without dropping the supporting hint ID.

## Verification only

- The existing `FieldStatus` owns attached message text and the detached box's glyph and text. The hook reuses existing severity, size, named artwork, tooltip positioning and dismissal, and announcement infrastructure rather than porting those again.
- `TextInput` already renders a status affordance with its own API and tooltip adapter. Neither that implementation nor other existing inputs were changed by this hook assignment.

## Tests and open checks

- `tests/use_input_status_icon.rs` covers status/size defaults, all severities and sizes, group and detached suppression, empty messages, distinct tooltip IDs, and the example's initial message-box association.
- `tests/use_input_status_icon.browser.mjs` covers the example's variant changes, accessibility-tree names and descriptions while closed, keyboard focus and Escape, pointer hover, virtual click, tap toggle and outside dismissal, message updates, cleanup on removal, and description IDs throughout.
- Recovery registered the coupon example in `examples/showcase.rs`. At recovery, CSS bundle consistency, Rust formatting, the WASM examples build, all six focused Rust tests, and the Chrome suite passed.
- Closure coverage adds assertions for the painted border containing the button and glyph, the browser accessibility-tree roles, the polite live-region text after virtual activation, and both switches from tooltip back to a separate, visible message box with no stale tooltip ID. The Rust probes confirm the hook alone does not render an attached or detached message box. See the [declared suites](closure-evidence/useInputStatusIcon-closure-05.json) for coordinator execution.
- The border assertion is not a visual-parity comparison. Pinned appearance still needs reproducible upstream coupon captures (layout, glyphs, focus ring, and tooltip placement in light/dark and RTL) and a comparison against matching port captures. Emulated touch, the Chromium accessibility tree, and DOM live-region text do not verify touch on mobile Safari or screen-reader speech.
