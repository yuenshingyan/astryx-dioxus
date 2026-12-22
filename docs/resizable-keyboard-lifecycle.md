# Resizable keyboard gesture lifecycle

A bounded correction after #538, without a new public API, dependency, storage
format, Eval format or CSS change. No requirement/checklist/hold/inventory closes.

## Pinned behavior and scope

Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Resizable/resizeGesture.ts::step/keyDown/adjacentSnapPoint` and
`createResizable.ts::model.move/end/closeOnStep`.

The handled arrows and Home/configured End now follow start→move→end. A snap
endpoint is a zero-distance **step**, not a missing interaction: it still reports
its bounded size and performs the source's final save. Shift traverses two snap
points or the last remaining one. An unbounded End is still no step/no save.

Move callbacks report the bounded/snapped size before the ending step decides
collapse from its raw target. The collapse request then reports before size0,
and expansion restores the selection from before the key step. Controlled
ownership remains with the caller. Temporary gesture persistence stays blocked
until the step ends; the final write occurs after its callbacks.

Collapsed shrink arrows remain no step/no write. Home while collapsed below the
threshold is different: a step with no move report and one final save. Enter
continues to call the region's direct collapse/expand: its persistence precedes
its callbacks. The new fixture asserts these orderings separately.

Both legacy and configured regions use this adapter. Existing axis-only key
handling, modifier filtering, focus/tab-stop policy and public API remain
unchanged. This is not full cross-axis/default-prevention/keyboard parity.

## Verification

- 1969 Rust/rustdoc cases, 0 failures/ignored, including endpoint and Shift helper
 tests and the existing configuration/selection/gesture unions.
- Eight compiled browser suites: keyboard lifecycle, gesture basis, single config,
 selection, sizing, basis, ResizeHandle and LayoutPanel. The new fixture checks15
 trusted keys, exact public callback records and real localStorage write counts,
 source snap/Home/End/Shift behavior, move-before-collapse, restoration, no-op
 distinctions and direct Enter ordering. Synchronous **synthetic application
 callback markers** observe callback timing; they are not presented as trusted
 input. Keyboard input is separately checked as trusted CDP events.
- Eleven cases replay pinned `keyDown`/helper bodies with a spy model boundary,
 using existing Node built-in type stripping. This records source dispatch
 operations only, not original factory/DOM/React/velocity/motion/callback/storage
 execution. Provenance and explicit limits remain in
 `tests/fixtures/resizable-keyboard/source.json`.
- 51 runner/54 planning tests; strict native all-target/WASM Clippy, no-default
 library and WASM examples; styles/runtime bundles, format/index/queue checks.
 Independent static review found no scoped blocker, not independent execution.
 Full fresh exact-head push and PR CI remain required before merge.

No JavaScript/TypeScript package, compiler, dependency, suppression, comparator,
assertion tolerance, retry policy or capture/CI budget change was introduced.

## Remaining work

Full pointer/velocity/snap-carry/rubber-band/cursor, caller refs/multi-region,
pane/motion/observation, source warning/ARIA/snap-order, full-parent/visual/
physical-device/speech/hydration gates remain open. Pinned physical coordinate
selection is not silently changed into writing-mode-aware pointer motion.
Historical outcomes, existing TopNav failure and queue holds are untouched.
Inventory remains221/261 with2221 open details and68 bounded accepted details.
