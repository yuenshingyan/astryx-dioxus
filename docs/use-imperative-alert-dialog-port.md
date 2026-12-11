# useImperativeAlertDialog closure 09

## Reference and recovery review

Read `AGENTS.md`, `docs/alert-dialog-port.md`, and `docs/queue-recovery.md`.
Reviewed saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only
Stack Toast verification routing, not this hook. There is no hook recovery patch
in that commit to replay.

Fetched and read the following raw sources from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/AlertDialog/useImperativeAlertDialog.tsx`
- `packages/core/src/AlertDialog/useImperativeAlertDialog.doc.mjs`
- `packages/core/src/AlertDialog/AlertDialog.tsx`
- `packages/core/src/AlertDialog/useAlertMotion.ts`

The unnamed example is the hook's doc-comment TSX example, not the named
AlertDialog Delete preview. Its Delete trigger supplies title, description,
actionLabel and an asynchronous action; that action awaits deletion before hide.
The existing named Delete preview is intentionally unchanged.

## Changes and executable assertions

The initial contribution changed no library implementation or CSS. The existing hook delegates dismissal,
action layout, scrolling, tracking and motion to AlertDialog.

- `tests/alert_dialog.browser.mjs` already asserts ignored backdrop clicks,
  Escape/focus return, horizontal/wrappable actions at 641px, destructive-first
  DOM order and full-width actions at 640px, and actual body scrolling. It also
  asserts touch highlight transfer, release on the current action, off-action
  release doing nothing, native mouse/Enter/pointerless activation, entrance
  scale/opacity, blocked touch click tails, inert exit and blocked activation,
  and opacity-only reduced-motion frames. Added pen highlight transfer and
  off-both release assertions (request count remains six, modal remains open).
- `tests/use_imperative_alert_dialog_closure.browser.mjs` exercises the actual
  hook-owned example: title/description/action text, ignored backdrop, Escape
  and Cancel without deletion, focus return, 641/640px actions, constrained body
  scrolling, theme mouse entrance and no WAAPI touch motion on mouse close.
  It holds the caller's deletion promise, asserts `Deleting` while the modal
  remains open, explicitly resolves it, then asserts `Deleted` and focus return.
  This verifies await-before-hide rather than sleeping for a timer.
- `tests/use_imperative_alert_dialog_closure.rs` mounts the actual showcase
  component through dioxus-ssr and checks the Delete trigger, Ready status, and
  absence of an initial modal. Its second test checks initial closed state,
  retained caller strings, destructive defaults, and caller callback execution.
- `examples/showcase/use_imperative_alert_dialog.rs`, mounted by the existing
  AlertDialog showcase, ports the unnamed example using the existing options
  constructor and callbacks. A local async deletion stand-in avoids networking;
  unmount sends cancellation and the JavaScript finally block clears its timer.

## Integration repair

The coordinator's checkpoint `6ec469805e90f38e79c01370e0f793a437f68bfe`
passed both declared Rust suites (four tests) but stopped in
`alert_dialog.browser` waiting for `Requests: 2` after Enter. The CDP `press`
helper sent key codes without Enter's text, so it did not request Chromium's
native button activation. Added `text: '\r'` on Enter keyDown, matching the
existing Button browser helper; keyUp and Escape remain text-free. Kept the
request-count assertions and production implementation unchanged.

For this repair, Node syntax checks, a mocked-CDP helper assertion (Enter
keyDown carries carriage return; Enter keyUp and both Escape events omit text),
and `git diff --check` passed. Cargo and Chrome were not run; the coordinator
must rerun both declared browser suites to verify the repair end to end.

### Repeated Escape repair

Checkpoint `a49bb5fd07a98e80fd0443b0f44b822cf1b38fa1` passed the four
focused Rust tests, then failed `alert_dialog.browser` at the assertion that
the modal remains open after the second Escape during the paused exit (line 191).
The earlier Enter activation assertions were reached successfully.

The touch runtime now captures Escape keydown while the closing dialog is still
modal, before Chromium's close watcher can issue another request. Repeated native
close requests can become uncancelable; preventing only `cancel` is insufficient.
The guard also works after inert content loses focus. It does not block entry-time
Escape, other keys, or keys when the dialog is no longer modal. The browser suite
now counts native `cancel` events: the initial Escape must emit exactly one, and
the exit-time Escape must leave that count at one, the modal open, and Requests at
six until the held animation finishes. Production CSS and Dialog are unchanged.

Node syntax checks and an isolated execution of the actual keydown-listener source
passed: repeated exit Escape calls both preventDefault and stopImmediatePropagation;
entry Escape, Enter and Escape after modal removal remain untouched. Listener
registration uses capture and the component's cleanup signal. `git diff --check`
also passed. This isolated check is not browser verification. Cargo and Chrome
were not run; both declared browser suites still require coordinator execution.

## Verification and blockers

Ran standalone rustfmt on the new Rust files, Node syntax checks on both browser
suites, and `git diff --check`. Cargo and Chrome were not run, per assignment;
compilation, SSR and browser execution are coordinator checks. Existing executable
suites declared in evidence: `alert_dialog` (Rust and browser).

**BLOCKED for full closure:** no reproducible pinned rendered reference captures
or runnable reference fixture for this hook were supplied. The geometry and
keyframe assertions are behavioral tests, not pixel comparisons. Pinned visual
parity requires coordinator-supplied captures/reference rendering at documented
viewports/theme/font/motion state and an actual output comparison.

The raised-toast part of requirement 11 is also unverified: neither suite raises
an interactive toast during the held exit. A coordinator-owned raised-toast
fixture/outlet that remains interactive above the native modal is required (or
approval for shared Toast/Layer changes outside this assignment's allowed paths).
The current Toast viewport raises a popover and routes announcements but does not
move its renderer-owned controls into the native modal. Do not infer interactive
eligibility from top-layer paint order or live-region routing. No hardware-device,
spoken-output, or manual AT verification is claimed. Parent closure remains with
the coordinator.
