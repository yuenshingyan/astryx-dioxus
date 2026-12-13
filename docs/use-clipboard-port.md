# useClipboard port

Source: [`useClipboard.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useClipboard.ts), its API docs and tests at the same revision. This is a behavior hook, with no style options or independent design tokens.

## Implemented

- `use_clipboard(anchor_id, options)` returns a handle with reactive `is_copied()` and `copy(text)` (a future resolving to a `bool`). Pass a stable caller-rendered anchor ID for the existing polite announcer, including native-dialog routing. Pass the localized confirmation as `announce`; omit it for silence. The default copied window is 2000 ms and `reset_after_ms` configures it.
- Clipboard writes attempt the async API unless it is unavailable or prohibited by the document's permissions policy. A `NotAllowedError` can also fall back while the click or key gesture is still active. The copy command must both succeed and deliver a writable copy event; it adds no elements and does not move focus or selection. Other failures are silent and leave the copied window unchanged.
- Each successful result replaces the reset task. The task belongs to the hook's owner and cancels the browser timer on replacement or unmount. A write that settles after unmount reports the browser result without updating feedback.

## Usage and verification-only items

The pinned hook API document has no named inline showcase examples. However, the pinned repository does contain an associated CLI template: `packages/cli/assets/templates/blocks/components/Hooks/useClipboardHookUsage.doc.mjs` declares `exampleFor: 'useClipboard'` and names “useClipboard — Share Link”. This contradicts the assignment's “no associated templates” premise; template scope needs coordinator clarification. A ghost `IconButton` can keep its `Copy` tooltip while changing the icon and accessible name according to `is_copied()`. A text button or interactive value chip can use that flag for its text instead. A menu item can start the copy in its selection handler; keep the hook and its announcement anchor in a stable owner if the menu closes on selection. These are composition patterns, not additional variants.

`tests/use_clipboard.rs` covers the default options, unsupported-renderer result, initial idle state, and absence of server-rendered confirmation. `tests/use_clipboard.browser.mjs` loads the production JS bridges and covers a real sandbox policy refusal under trusted mouse and keyboard input, text supplied to the native copy event, focus and selection preservation, async success, permission rejection, false results, listener cleanup, and timer expiry/replacement/disposal using a controlled clock. The browser suite tests the JS bridges rather than rendering a Rust clipboard control.

Open verification: the coordinator must run the Rust and Chrome suites. Exercise the Rust hook in a mounted copy control to confirm successful copy feedback, rapid recopy/unmount, failure during an existing copied window, and the optional localized polite live-region message versus omission. No spoken output or manual device verification is claimed. Check clipboard paste/readback and cross-browser fallback behavior separately; the browser bridge test checks the native command's result and exact event payload, not OS clipboard readback. No visual comparison has been run. The hook has no independent appearance contract; DOM/bridge assertions do not establish visual parity.

## Closure follow-up: useClipboard-closure-01

Reviewed `AGENTS.md`, recovery notes, the saved `useClipboard` result in `f8e2af30` (commit `b57dfcbdeb98ad1e4cccfbe9443d8ef4bd5e8dd3`), and the pinned upstream implementation, API docs, and tests. The assigned behavior already exists; production files are unchanged.

- `tests/use_clipboard_closure.rs`: `failed_copies_start_immediately_and_never_schedule_confirmation` checks the production hook starts its write bridge before polling, returns false on unsupported writes twice, stays idle, schedules no reset bridge, and renders no confirmation or duration styling with localized or omitted announcement options. `copy_after_owner_unmount_returns_false_without_starting_browser_work` checks a retained handle cannot initiate another write after owner disposal.
- `tests/use_clipboard_closure.browser.mjs` is an executable Node boundary suite (`node --test tests/use_clipboard_closure.browser.mjs`), not a mounted browser UI test. Its five named tests assert async success without command invocation; command/event conjunction, exact Unicode payload, and listener disposal for both policy APIs; permission-refusal fallback only during active gestures; silent non-permission rejection; and reset deadlines/cleanup under a controlled clock. These tests execute the production bridge sources with mocked external boundaries. Cancellation is explicitly sent by the test; this does not prove Rust sends it on unmount.
- Local checks: all five Node tests passed; `rustfmt --edition 2024 --check tests/use_clipboard_closure.rs` and `git diff --check` passed. Cargo and Chrome were not run, as instructed. The existing `use_clipboard` Rust/Chrome suites and new `use_clipboard_closure` suites are declared in the evidence file for coordinator execution.

Remaining verification blocker for requirements 01/02/04: success-path reactive state, optional polite message versus silence, failure preserving a live copied window, and actual Rust-task cancellation on unmount are not exercised by the bridge suites. Prerequisite: permission to register and mount a clipboard fixture through `examples/showcase.rs` (outside the assigned paths), or approval to add `serde_json` as a direct dev-dependency in `Cargo.toml` for a native `Document`/`Evaluator` boundary mock. The current dependencies do not expose the JSON value type needed to implement that mock. Do not close the parent based on bridge coverage alone.

### Integration test repair

The coordinator's focused Rust run failed the immediate-write assertion because the fixture registered the legacy `DocumentContext` alias (`Arc<dyn Document>`). Dioxus 0.7.10's `document()` actually looks up `Rc<dyn Document>`, so eval used the no-op provider instead of recording the write. Both closure fixtures now register `Rc<dyn Document>`; the original immediate-write count and no-reset assertions remain intact. Production code is unchanged. Rechecked the pinned upstream source and saved result during repair.

Repair checks: five Node boundary tests passed; direct rustfmt and `git diff --check` passed. Cargo and Chrome remain unrun by instruction; the coordinator must rerun the focused Rust suites. The success-path coverage blockers above remain unchanged.

## Blocked by assigned paths

Upstream CodeBlock and Timestamp both use the private `useClipboardCopy` extension; it preserves failure feedback separately from the public hook's silent failure. The Dioxus consumers already have clipboard controls and independent feedback handling. Switching them to the shared implementation while preserving their failure contracts requires edits to `src/code_block/component.rs` and `src/timestamp/timestamp_hover_card.rs`, plus retiring their duplicate bridges in `src/code_block/copy_code.js` and `src/timestamp/copy_timestamp.js`. These paths are outside this assignment; the consumers and checklist remain unchanged.

## Closure follow-up: useClipboard-closure-05

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, including the original hook contribution `b57dfcbdeb98ad1e4cccfbe9443d8ef4bd5e8dd3`, and `docs/queue-recovery.md`. Re-fetched the implementation, hook docs, CodeBlock, TimestampHoverCard, Storybook story, template metadata, and recursive repository tree from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`.

The hook already supports caller-owned controls; no production change was made. The existing Node boundary suite passed all five tests, including `async_success_returns_true_without_copy_command` (true result and exact payload, no copy command) and `reset_bridge_replacement_waits_full_window_and_disposal_clears_timer` (replacement deadline and timer cleanup). These assertions do not verify a mounted ghost IconButton's constant tooltip or icon change, menu/text-button/value-chip interactions, or consumer sharing. Existing Rust SSR tests likewise do not cover successful mounted compositions. No new test is presented as closing those gaps.

Requirement 05 remains **BLOCKED**:

- Both pinned consumers call `useClipboardCopy`, including failure feedback. Current Rust consumers instead own separate state and JS bridges. CodeBlock already keeps its original tooltip on success and changes its glyph; Timestamp changes its tooltip to the copied label. Neither consumer calls `use_clipboard`. Permission to edit the four consumer/bridge paths listed above is required to share behavior while retaining their failure contracts.
- The associated Share Link template contradicts the assignment premise. The coordinator must explicitly exclude it or assign its migration before the “no associated templates” claim can be accepted. The hook doc itself has no named inline examples; Storybook separately defines `CopyIconButton`, `CopyTextButton`, and `NoAnnounce`.
- Successful mounted pattern tests and reproducible pinned reference captures with an actual image comparison remain unimplemented. No reference capture or visual comparison is claimed; DOM/bridge assertions cannot establish appearance parity. Coordinator browser execution is required for any mounted/capture suite (Cargo and Chrome are prohibited for this worker).

Checks run: `node --test tests/use_clipboard_closure.browser.mjs` (5 passed), JSON parsing of this assignment's evidence, and `git diff --check`. Cargo, Chrome, all other shared suites, manual devices, and spoken-output checks were not run. Parent closure remains with the coordinator.
