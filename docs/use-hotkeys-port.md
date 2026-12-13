# useHotkeys port

Source reviewed at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/hooks/useHotkeys{.ts,.doc.mjs,.test.ts}`, `packages/core/src/utils/{isApplePlatform,ime}.ts`, and the CLI template `packages/cli/assets/templates/blocks/components/Hooks/useHotkeysHookUsage{.tsx,.doc.mjs}`.

## Implementation

`src/hooks/use_hotkeys/` keeps the app-wide registration policy in its upstream hook owner. `use_hotkeys` accepts individual `Hotkey` entries with a combo, a callback, and optional behavior through `allow_in_inputs` (default false) and `is_disabled` (default false). The eligible first match calls `preventDefault()` and passes the original native `KeyboardEvent` synchronously. Already prevented events and IME keydowns are ignored. Shift matters when explicitly required, and punctuation matches the produced character rather than its physical key.

The browser hook retains one window listener per instance, with the latest registrations held separately from the subscription. Unmount removes the listener. Both the hook and `Kbd` use the existing Apple platform utility. There is no listener or output on the server. Use focus-scoped list/grid behavior for navigation within widgets, not this hook.

`examples/showcase/use_hotkeys.rs` adapts the named **useHotkeys — Search and Help Shortcuts** template: `/` focuses Search, `?` opens help, and a visible switch lets users opt out of the single-character shortcuts. The adjacent example opens a command palette with `mod+k`, shows the same combo with `Kbd`, uses `escape` for help dismissal (even when typing), and updates the current project with `alt+up` / `alt+down`. The app-wide registrations are suspended while an overlay owns the keyboard.

## Closure recovery and verification

Reviewed the failed `useHotkeys` result in `f8e2af30:.pi/agent-queues/agent-09.json`,
`docs/queue-recovery.md`, and saved tip `36bb9961`. The recorded three Rust tests
passed in that historical run; the browser suite failed and the repair worker was
terminated. That is not a passing browser result.

Recovered the saved hook, examples, and tests without changing hook behavior.
`examples/showcase.rs` now declares, imports, and mounts `UseHotkeysExamples`,
resolving the saved integration prerequisite. Re-read the hook, hook docs/tests,
and CLI template/docs directly at the pinned source revision above.

- `tests/use_hotkeys.rs`: `registration_defaults_to_enabled_but_skips_typing_targets`
  and `registrations_keep_independent_keys_and_policies` assert individual keys,
  default policies, independent opt-in and suspend/resume flags.
  `server_render_neither_activates_nor_renders_hotkeys` asserts exact caller-only
  markup. `named_example_exposes_search_and_a_single_key_opt_out` asserts the named
  example, search, opt-out, help/palette labels and Kbd navigation labels.
- `tests/use_hotkeys.browser.mjs`: on simulated macOS and non-Apple platforms,
  asserts matching Command/Control Kbd names, rejects the opposite modifier, opens
  the palette, opens help with `?`, dismisses it with Escape, and cycles projects
  with `alt+up` / `alt+down` (including updated callbacks on successive presses).
  The default policy skips input, textarea, select and nested contenteditable;
  opt-in Escape closes help from each of those four surfaces. Modal suspension
  leaves project/help/palette state unchanged; dismissal resumes navigation and
  help without listener replacement. The user switch suspends and resumes search.
  Existing native-event ordering, IME, punctuation and cleanup checks are retained.

Coordinator commands: `cargo test --locked --test use_hotkeys` and, against the
mounted showcase, `SHOWCASE_URL=<preview> CDP_URL=<endpoint> node tests/use_hotkeys.browser.mjs`.
No Cargo, Chrome, or preview service was run for this recovery, as instructed.
Only JS syntax, focused rustfmt, and diff whitespace checks were run locally;
all runtime assertions above are pending coordinator execution.

## Integration assertion repair

The coordinator run at `7e835b80` passed all four focused Rust tests but failed
at the Search focus-order assertion (`[true, false]` versus `[true, true]`).
The input was active without a new focus event, which can occur when dialog
close restores focus. The browser suite now explicitly blurs Search and asserts
it is not active before dispatching `/`. It then asserts all three observations:
Search is active, a fresh focus event fired, and that event observed the original
keydown already default-prevented. This preserves the ordering assertion instead
of accepting an already-focused input. No production behavior changed.

Local repair checks: `node --check tests/use_hotkeys.browser.mjs` and
`git diff --check`. Cargo and browser execution remain coordinator-owned and were
not run locally; the repaired browser assertions are not yet verified at runtime.

### Background-target focus repair

Checkpoint `24a0ad97` again passed the four Rust tests but returned
`[true, false, false]` for the strengthened focus-order comparison. Blurring alone
does not establish document focus: Chrome can update `activeElement` in a
background CDP target without delivering native focus events. The suite now
explicitly enables `Emulation.setFocusEmulationEnabled` and calls
`Page.bringToFront` after attaching to its new target. Before the ordering probe,
it asserts `document.hasFocus()` is true. The fresh-focus and
prevented-before-focus comparison remains `[true, true, true]`; no assertions
were removed and no production code changed. This repair still requires the
coordinator's browser run; no runtime pass is claimed locally.

## Assigned closure follow-up: useHotkeys-closure-05

Re-reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`'s saved agent-09
result (three historical Rust passes, failed browser run, terminated repair), the
recovery notes, and saved implementation tip `36bb9961`. The saved showcase is
already declared, imported, and mounted in `examples/showcase.rs`; no integration
or production changes were needed. Fetched `useHotkeys.ts` directly from the
pinned upstream revision and compared it byte-for-byte with the saved reference;
reviewed its docs and tests as well.

For requirements 05–07, extended `use_hotkeys.browser` to assert that an earlier
listener on an unrelated focused button can preempt the shortcut (project stays
Atlas), that the same global shortcut otherwise updates the project to Beacon
without moving that button's focus, and that bare ArrowDown remains unhandled.
The button is outside the registering showcase subtree. Added contrasting
punctuation probes: produced `/` with Shift and physical Slash invokes Search,
not Help; produced `?` with physical KeyQ opens Help. These supplement the existing
fresh-focus/default-prevention ordering, latest-callback, listener-count, cleanup,
and exact SSR caller-only-markup assertions. Evidence mapping is in
`docs/closure-evidence/useHotkeys-closure-05.json`.

Local checks: `node --check tests/use_hotkeys.browser.mjs`, JSON parsing, and
`git diff --check`. No Cargo, Chrome, browser runtime suite, background service,
or full shared check suite was run; runtime verification remains coordinator-owned.

The hook has no rendered output or appearance variants. These are behavioral and
DOM assertions, not pinned screenshot comparisons. No visual parity, physical
keyboard/device checks, focus-restoration audit, or spoken-output checks are
claimed; parent closure remains with the coordinator.
