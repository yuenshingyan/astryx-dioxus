# AlertDialog

## Saved-work recovery

The coordinator recovered the scoped sizing/dismissal/input assertions from
`f2eafc52`, retaining the already-integrated native Enter repair from `73ac1f5f`.
Existing sizing, backward pen-highlight/off-target, cancel-watcher and exit-guard
assertions remain intact. Additional mouse/keyboard/pointerless and touch-Cancel
cases run in a fresh session, so their three extra confirmations do not replace
the original six-request phase. Exact AX description, token gutters, fixed footer,
asymmetric padding and short coarse viewport assertions passed. No production
implementation, comparator, suite budget or product threshold changed.

The first outer coordinator deadline interrupted the run after native checks and
preview startup. Only its identified preview/Chrome process groups were stopped.
The interrupted browser execution then completed with a sufficient outer command
allowance and the unchanged suite deadline. Current proof is recorded separately
in `saved-contribution-recovery.json`; original failures and independent
source/appearance/device/speech/parent gates remain open.

## Original checkpoint

`src/alert_dialog/` composes the native Dialog and shared Button components. The modal associates the visible title and consequence text with its `alertdialog` role and focuses Cancel on opening. Escape and Cancel request dismissal; backdrop clicks do not. Confirm invokes the caller's action without closing. The inline preview uses a group instead of claiming modal semantics.

Pinned sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `AlertDialog/AlertDialog.tsx` (`1908a17c45312f923759b2f2b59c2be2f770d091`), its spec (`23746408f57df6d6f3950709c9e5ef3fd03d69e4`), and Delete Confirmation (`d8ff8dedfc161cea88815795de1959cc3813d740`). The standalone controlled preview counts requests instead of deleting data.

The naming follow-up verified both reference blobs against the pinned commit. For AR1, the visible title still names the modal through `aria-labelledby`; the `aria-label` fallback emitted by the Rust Dialog now uses that same title instead of generic “Dialog”. The consequence remains linked through `aria-describedby`. The focused SSR test in `tests/alert_dialog.rs` verifies the fallback, both ID references, and retention of the Form dismissal policy. Dialog, shared overlay behavior, and the inline preview are unchanged.

At the original checkpoint, five Rust checks and four Chrome suites passed. Chrome verified the alert name and description, initial Cancel focus, blocked backdrop dismissal, caller-owned action, Escape, and focus restoration. The naming follow-up ran the focused SSR test, formatting check, and CSS bundle check; it did not rerun the browser suites.

## Responsive, touch, and imperative follow-up

Compared against the same pinned revision's `AlertDialog.tsx`, `AlertDialog.doc.mjs`, `useAlertMotion.ts`, `useImperativeAlertDialog.tsx`, `hooks/useActionGroupTracking.ts`, `motion/uikit/alert.ts`, touch presentation utilities, `Dialog.tsx`, and both named templates (docs and executable examples).

- The default width follows the pinned default compact definition (`width < 768px` or `height < 500px` under a coarse primary pointer). An explicit width wins. This port has no theme-specific compact breakpoint overrides. CSS clamps both inline previews and native modals, keeps the action row outside the scrolling body, and paints the stacked layout at 640px. A media listener also reorders the keyed buttons in the DOM for tab order.
- The native Dialog continues to own the modal, focus restoration, and Escape. The alert retains the modal through its touch exit, with inert content and controlled close guards. Touch/pen tracking uses native events and exact button bounds. Mouse and keyboard do not enter that tracker. The mouse entrance uses the theme's timing and default vertical origin rather than deriving a direction from the trigger. Reduced-motion touch uses opacity only. Backdrop keyframes provide a fallback for engines without pseudo-element WAAPI.
- The Rust `use_imperative_alert_dialog` returns `show`, `hide`, `is_open`, and an `element` to render. `AlertDialogOptions` delegates content, loading, styling choices, and callbacks to the regular AlertDialog. `show` replaces the options, and confirming does not auto-close.
That follow-up ran formatting, generated CSS consistency, JavaScript syntax, and whitespace checks, but did not run Cargo compilation/tests or browser/device/AT checks.

## Queue agent-01: AlertDialog:05–09

### Implementation

- **05:** Preserve the requested width up to the container width and apply spacing gutters to the viewport cap. Subtract actual start/end padding from the body budget so a long consequence scrolls without pushing the actions out of view, even with asymmetric theme padding.
- **09:** A touch or pen press blocked during entrance must not produce a click after settlement, including a compatibility mouse click with no pointer ID. Mouse and pointerless clicks still work during entrance. Start the backdrop fade from its own onscreen opacity on an interruption, including on the CSS fallback path.
- **Named examples:** The Loading preview stays inline, shows a two-second busy action, then returns to idle; unmount cancels its timer. Delete uses the inline action to open the imperative modal, then closes on confirmation without deleting anything.

### Verification-only / deferred

- **06–08:** Keep existing native focus/dismissal, responsive DOM order, and the shared action-group tracker. Extend the Chrome suite to cover focus and accessibility, wrap and stack at 641/640px, and touch and pen release behavior alongside native mouse/keyboard and a pointerless click. The suite also covers default and constrained sizing, touch motion/input holds, reduced-motion keyframes, and both examples.
- The coordinator runs Cargo/SSR and browser checks and regenerates `assets/astryx.css`. An actual AT/device pass (not emulated by `.click()`), rapid reopen and fallback backdrop behavior across engines, and a visual comparison with the published examples remain unverified.

### Blocked items

None identified in the assigned implementation paths. The checklist remains open.

## Queue closure evidence: AlertDialog:05–08

The AlertDialog source, showcase, and tests at saved snapshot `f8e2af308` matched the starting worktree. The pinned AlertDialog source and documentation, Dialog sizing and dismissal, and action-group tracker already had corresponding behavior in the Rust port. No production changes were needed for this follow-up.

[`AlertDialog-closure-05.json`](closure-evidence/AlertDialog-closure-05.json) maps each requirement to the SSR and browser assertions. The browser suite now checks the viewport gutters against the spacing token and the footer position before and after scrolling the body. It also checks both compact dimensions under a coarse pointer, release outside the actions with touch and pen, release on Cancel, and native mouse, keyboard, and pointerless activation while tracking is active.

Cargo and Chrome execution are deferred to the coordinator. The browser inputs are emulated and the pointerless click exercises the activation path only; there was no device or assistive-technology session. The layout checks measure browser geometry, not pixel parity with the published examples.
