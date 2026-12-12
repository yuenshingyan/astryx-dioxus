# useFocusTrap

Sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: [hook and focus-region logic](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useFocusTrap.ts), [public behavior](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useFocusTrap.doc.mjs), and [Quick Edit Panel](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useFocusTrapHookUsage.tsx). The hook has no styling or tokens; the example composes existing Card, Button, TextInput, Text and Stack primitives.

## Implemented

- **01:** Set the required `UseFocusTrapOptions::is_active` and attach `container_ref` to `onmounted`. Call `focus_first()` after attaching, when opening a dialog. Activation records the current focus but does not move it. The SSR binding leaves caller markup unchanged.
- **02:** Tab and Shift+Tab wrap from inside the active region; interior Tab navigation is native. Tab starting outside and Tab handled by a child control are left alone.
- **03:** Optional `on_escape` receives unhandled Escape while focus is inside. It is a close request, not an automatic change to the caller's active state.
- **04:** Deactivation or hook unmount restores the recorded opener if focus had entered and is still inside or lost. A deliberate move to another control is preserved. An open popup whose focus stays on its combobox trigger does not restore after blur.
- **05:** Outside pointer events are not canceled or redirected by the trap. The caller owns light dismissal and modal semantics, including any background inertness. Do not use this hook to implement ordinary dropdowns or tooltips.

The browser binding is owned by `src/hooks/use_focus_trap/`. It handles Escape in the container's document; package-wide upstream layer-stack arbitration, compatibility exports and internal restore overrides are not part of the scoped hook contract.

## Behavioral verification for 01–04

- `cargo test --locked --test use_focus_trap`: SSR preserves the caller's roles and tab indices, `focus_first()` without a browser returns false, and Quick Edit starts closed with a named trigger.
- `node tests/use_focus_trap.browser.mjs` uses native tabbing via the project's Chromium CDP harness. It checks explicit entry, both wraps, Tab and Shift+Tab starting outside, and that an interleaved page stop is reachable when inactive but not a final focus destination while active. Escape closes only with a callback, and a child can consume Escape first. Deactivation while mounted restores the latest opener and stops handling keys. Cleanup after removing the panel restores lost focus, while deliberate outside focus and combobox blur/re-entry are preserved.
- These checks cover the DOM controller directly. The removal case invokes the same controller deactivation as the Rust drop handler; it does not exercise the live Dioxus bridge. Cargo and Chrome runs are deferred to the coordinator.

## Behavioral verification for 05

- `node tests/use_focus_trap.browser.mjs` uses Chromium mouse input to assert that `pointerdown`, `mousedown`, `pointerup`, `mouseup`, and `click` reach the page uncanceled. The outside button receives the click and native focus without invoking `on_escape`; Tab still wraps when focus returns to the panel, proving the click did not deactivate the trap.
- A separate caller-owned document click handler ignores inside clicks and closes on an outside click without taking focus from the clicked button or invoking `on_escape`. Use the trap for modal/dialog focus management, not ordinary dropdowns or tooltips; any light dismissal or background inertness belongs to the caller. Chrome execution is deferred to the coordinator.

## Blocked integration

The live Quick Edit assertions (initial focus, Escape, Save and Cancel) require registering `examples/showcase/use_focus_trap.rs` in `examples/showcase.rs` and supplying the mounted page via `USE_FOCUS_TRAP_SHOWCASE_URL`. The shared registration is outside this assignment. The hook has no visual output; these focus assertions do not establish Quick Edit appearance parity or cover manual device or screen-reader checks.
