# useFocusTrap

Sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook and focus-region logic](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useFocusTrap.ts), [public behavior](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useFocusTrap.doc.mjs), and [Quick Edit Panel](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useFocusTrapHookUsage.tsx). The hook has no styling or tokens; the example composes existing Card, Button, TextInput, Text and Stack primitives.

## Implemented

- **01:** Set the required `UseFocusTrapOptions::is_active` and attach `container_ref` to `onmounted`. Call `focus_first()` after attaching, when opening a dialog. Activation records the current focus but does not move it. The SSR binding leaves caller markup unchanged.
- **02:** Tab and Shift+Tab wrap from inside the active region; interior Tab navigation is native. Tab starting outside and Tab handled by a child control are left alone.
- **03:** Optional `on_escape` receives unhandled Escape while focus is inside. It is a close request, not an automatic change to the caller's active state.
- **04:** Deactivation or hook unmount restores the recorded opener if focus had entered and is still inside or lost. A deliberate move to another control is preserved. An open popup whose focus stays on its combobox trigger does not restore after blur.
- **05:** Outside pointer events are not canceled or redirected by the trap. The caller owns light dismissal and modal semantics, including any background inertness. Do not use this hook to implement ordinary dropdowns or tooltips.

The browser binding is owned by `src/hooks/use_focus_trap/`. It handles Escape in the container's document; package-wide upstream layer-stack arbitration, compatibility exports and internal restore overrides are not part of the scoped hook contract.

## Verification only (open)

- `cargo test --locked --test use_focus_trap`: SSR preserves the caller's roles and tab indices, `focus_first()` without a browser returns false, and Quick Edit starts closed with a named trigger.
- `node tests/use_focus_trap.browser.mjs` against the project's existing Chromium CDP harness: active/inactive state, explicit first focus, bidirectional native Tab and wrap, an interleaved tab stop outside the region, optional Escape, content-owned Tab, outside clicks, focus restoration after deactivation/removal, and trigger-focused combobox blur/re-entry. `USE_FOCUS_TRAP_SHOWCASE_URL` additionally checks the mounted Dioxus example's focus, Escape, Save and Cancel paths once registered.
- Manually compare open and closed Quick Edit visuals with upstream and check keyboard focus indicators and focus return in Safari/Firefox. No Rust build or live browser check was run for this contribution.

## Blocked integration

Quick Edit Panel is implemented in `examples/showcase/use_focus_trap.rs`; registering it in the shared showcase requires `examples/showcase.rs`, outside the assignment. The example's live Dioxus browser test and visual comparison are pending that registration.
