# useClipboard port

Source: [`useClipboard.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useClipboard.ts), its API docs and tests at the same revision. This is a behavior hook, with no style options or independent design tokens.

## Implemented

- `use_clipboard(anchor_id, options)` returns a handle with reactive `is_copied()` and `copy(text)` (a future resolving to a `bool`). Pass a stable caller-rendered anchor ID for the existing polite announcer, including native-dialog routing. Pass the localized confirmation as `announce`; omit it for silence. The default copied window is 2000 ms and `reset_after_ms` configures it.
- Clipboard writes attempt the async API unless it is unavailable or prohibited by the document's permissions policy. A `NotAllowedError` can also fall back while the click or key gesture is still active. The copy command must both succeed and deliver a writable copy event; it adds no elements and does not move focus or selection. Other failures are silent and leave the copied window unchanged.
- Each successful result replaces the reset task. The task belongs to the hook's owner and cancels the browser timer on replacement or unmount. A write that settles after unmount reports the browser result without updating feedback.

## Usage and verification-only items

The pinned API has no named inline showcase examples or associated templates. A ghost `IconButton` can keep its `Copy` tooltip while changing the icon and accessible name according to `is_copied()`. A text button or interactive value chip can use that flag for its text instead. A menu item can start the copy in its selection handler; keep the hook and its announcement anchor in a stable owner if the menu closes on selection. These are composition patterns, not additional variants.

`tests/use_clipboard.rs` covers the default options, unsupported-renderer result, initial idle state, and absence of server-rendered confirmation. `tests/use_clipboard.browser.mjs` loads the production JS bridges and covers a real sandbox policy refusal under trusted mouse and keyboard input, text supplied to the native copy event, focus and selection preservation, async success, permission rejection, false results, listener cleanup, and timer expiry/replacement/disposal using a controlled clock. The browser suite tests the JS bridges rather than rendering a Rust clipboard control.

Open verification: run the focused suites; exercise the Rust hook in a mounted copy control to confirm the visible copy/check swap with the unchanged tooltip, rapid recopy and unmount, and the optional localized announcement (including repeated announcements) with a screen reader. Check clipboard paste/readback and cross-browser fallback behavior manually; the browser bridge test checks the native command's result and exact event payload, not OS clipboard readback. No visual comparison has been run.

## Blocked by assigned paths

Upstream CodeBlock and Timestamp both use the private `useClipboardCopy` extension; it preserves failure feedback separately from the public hook's silent failure. The Dioxus consumers already have clipboard controls and independent feedback handling. Switching them to the shared implementation while preserving their failure contracts requires edits to `src/code_block/component.rs` and `src/timestamp/timestamp_hover_card.rs`, plus retiring their duplicate bridges in `src/code_block/copy_code.js` and `src/timestamp/copy_timestamp.js`. These paths are outside this assignment; the consumers and checklist remain unchanged.
