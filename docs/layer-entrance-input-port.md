# Layer entrance input: partial prerequisite

This is an entrance-only prerequisite for native Dialog and the imperative hook.
It does **not** complete Layer, useLayer, inputHold, Dialog or useImperativeDialog.
Inventory remains **209/261 integrated; 52 outside integration**. All existing
queue holds and four applied read-only review results remain intact.

## Ownership and scope

The source pin is `476a3153417dbf75c565f7df05b0784e94ddd59e`.
[The receipt](prerequisite-implementation/layer-entrance-input.json) records source
URLs/SHA-256 values, checked files, failures, checks and remaining gates.

- `src/utils/` owns shared-realm keys, input-stream/history, coarse-pointer,
  flat-tree and node utilities. A private Rust bridge supplies their source.
- `src/layer/` owns `input_hold.js` and `hold_entrance_input.js`. They implement
  viewport/surface presentation holds, not dismissal, focus, inert or hosting.
  Unsupported dismissal/focus options reject before allocation. The private
  Dioxus protocol uses its own versioned keys; it does not join React Core state.
- Existing press feedback, Tooltip and HoverCard consumers acquire scoped shared
  input leases. Document callbacks retain native capture/bubble phases, including
  caller cancellation and precedence of existing Window guards. Window capture
  callbacks use the shared channel; Window bubble and element callbacks stay native.
- Shared native channels retain one cleanup-signal lease across passivity changes.
  Last unsubscribe removes the listener and aborts the lease. Getters create no
  persistent history-only listener. Keyboard input does not erase pointer history.
- Dialog uses **viewport** entrance holds for coarse primary pointers and finite
  running animations. Close, reopen and owner removal release the current hold.
  Already-held input retains its bounded compatibility/stray cleanup tail; new
  free presses remain live. Dialog's metadata listeners end with its owner.
- Drawer, MobileNav and menu guard implementations are unchanged. No public Rust
  component API, dependency, context owner, style token or cascade order changed.

## Runtime evidence

Passed locally with two build jobs, incremental compilation disabled and debug
symbols disabled:

- 95 tests across 19 focused Rust targets, all 77 private library tests and all
  22 rustdoc tests; no-default-feature library and showcase WASM checks.
- Strict focused Clippy, formatting, CSS bundle, diff and queue-plan checks;
  all 14 queue-validator regressions. No queue execution was started.
- 31 focused/shared browser suites, including ten separately named native CDP
  hold cases, actual mounted Dialog entrance/unmount/remount cases and retained
  press-feedback contracts with 30 source-derived PNG comparisons.

Mounted tests pause actual 200ms CSS animations only after production observes
running animations. They retain the duration and use trusted touch/keyboard input:
held taps do not activate content, keyboard replacement remains live, release
allows the next free touch, Escape/reopen cannot reuse an old hold, and removing
an owner during a held touch produces no compatibility click and permits immediate
remount. Existing assertions, tolerances and 75-second suite budgets remain.
The sole existing 120-second TableHeaderCell allowance is unchanged.

The original Dialog coarse/reduced-motion fade assertion still requires exactly
`astryx-dialog-fade`, `0.2s` and no transform. Its setup now establishes trusted
touch history: changing coarse media alone must not erase a remembered mouse.
An additional mouse-then-keyboard assertion verifies that distinction.
The press-feedback harness separately observes one-shot AbortSignal bookkeeping;
its original document/window-only, live-signal, shared-lifetime, last-unmount and
paint assertions remain, with additional cleanup checks.

**ProgressBar did not pass.** Its unchanged idle-trace `UpdateLayoutTree <= 2`
budget failed both here and on untouched main `212adb70bd7d07a3bf18556173b88283afce93a4`.
That main has the same implementation/assets/examples and ProgressBar test as the
review checkpoint `4787be85`. Neither the budget nor the test was changed, and
no successful retry is used to hide the failure. Full local Rust tests and
all-target Clippy were not run; exact-head CI remains a separate publication gate.

## Remaining gates

- Full inputHold dismissal/focus/inert policies, modalOutlet integration, Layer
  renderer/lifecycle/stacking and complete gesture-host integration remain held.
- Read-only review reported a **surface-hold shadow-root retargeting limitation**:
  Window `event.target` can be the host instead of the held inner layer. The
  pinned implementation has the same pattern. This finding was not independently
  runtime-reproduced in this change. The public Dialog wiring uses viewport holds;
  passing flat-tree utilities is not shadow-surface event-delivery evidence.
- Automatic Dialog naming, Layer text/structure/provider resets, original
  MyContent/bash examples and closed-inline compatibility remain incomplete.
- Independently executed upstream-renderer appearance, physical touch/pen,
  cross-engine behavior, SSR/client hydration and parent review remain separate.
  Desktop CDP touch/pen and pinch simulation are not physical-device evidence;
  announcement DOM writes are not speech verification.

Historical review reports, saved work, failures, parent holds and checklist boxes
were not rewritten or cleared. The standalone full implementation/verification
queue drafts remain held; this coordinator recovery does not release them.
