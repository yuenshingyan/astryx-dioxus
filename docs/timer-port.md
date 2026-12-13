# Timer checkpoint

`src/timer/` ports elapsed and clock formats using Text for typography and native `<time datetime="…">` for the duration. Server rendering starts at zero. In the browser, the timer bridge updates the existing text node and duration attribute at display boundaries without scheduling Dioxus renders. It reads wall time on every tick, switches compact elapsed output to minute precision after an hour, and cancels the pending timeout on unmount. It does not create a live region.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Timer.tsx` (Git blob `141a7d65f04b0c814a70ada5005a04f3efa31786`), `Timer.spec.md` (`a52d290b7b90acd5d2819647505eb7da8fcda624`), and all four catalog examples.

All five standard Rust checks passed. The deterministic scheduler test covered display boundaries, delayed ticks, future starts, and cancellation. Chrome verified native duration updates, stable DOM node identity across format changes, and unmount; Thumbnail and showcase navigation regressions passed. Published screenshot parity, other browsers, and manual assistive technology were not verified. The migration checklist remains open.

## Timing and cleanup follow-up

Against the pinned source and spec (FR4, FR9, PR2), the Timer bridge now keeps its pending boundary when it receives the same effective origin and format twice. Previously, the mount callback and initial reactive effect could schedule the same configuration twice, canceling and recreating the timeout even though nothing changed. If the mount lookup misses, the bridge now falls through to Dioxus's evaluator channel close instead of returning before it.

The deterministic scheduler test checks one pending timeout, unchanged configuration without new scheduling or writes, origin and format changes, reuse of the mount origin, future-start timing, cancellation, and the missing-node close path. This is not live renderer evidence: the integrator still needs to run the browser regression for mounted prop updates and unmount. Published visual comparisons and manual assistive-technology checks remain open; no checklist items were promoted.

```sh
node tests/timer_scheduler.mjs
SHOWCASE_URL=http://127.0.0.1:8132 node tests/timer.browser.mjs
```

## Named examples follow-up

Compared `Timer.tsx`, `Timer.doc.mjs`, `Timer.spec.md`, and the four template
sources and metadata at the pinned revision. Timer:01–05 already match the
requested duration formatting, start origin, Text typography, and quiet,
non-rendering update model; no runtime or style changes were needed. The
showcase now includes the five separately named inline examples (Timer:06–10)
and all four named templates (Timer:11–14). The templates’ horizontal rows
center their contents, the Formats pair shares one origin, the Inline template
inherits body/primary status text, and Typography contrasts the default with
an `xl` override. The separate Prominent elapsed time example uses `lg`.

### Verification-only (Timer:01–14)

The queue re-read the pinned component, spec, docs, and templates and found the
saved timing fixes and named examples already integrated. It left Timer runtime
and CSS unchanged.

- **Timer:01, :02, :05:** `node --test tests/timer_scheduler.mjs` passed all four
  tests, including clock minute/hour rollovers. The showcase now lets the live
  regression switch between explicit and mount origins on the same Timer. Run
  the live regression for origin/format changes, semantic duration, stable DOM
  identity, and unmount behavior.
- **Timer:03–04:** The SSR regression now covers all documented typography
  props, the default wrapper, and quiet-by-default output with caller ARIA
  passthrough. Run `cargo test --locked --test timer` and verify the computed
  typography, including inline inheritance, in the live showcase.
- **Timer:06–14:** All nine examples already exist. The live regression now
  checks each by name rather than counting timers. Render and compare them
  against the pinned examples; published visual parity, cross-browser behavior,
  and manual assistive-technology checks remain open.

The browser script passed `node --check`, the changed Rust files passed
`rustfmt --check`, and `git diff --check` passed. Browser, Rust build/tests, and
shared checks were not run in this queue.

### Blocked items

The earlier verification-only pass had no implementation blockers. Visual
closure is still open; see the Timer-closure-01 evidence below.

## Timer-closure-01: assigned API verification

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and pinned `Timer.tsx`, `Timer.doc.mjs`, and
`Timer.spec.md` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The downloaded
component/spec Git blob hashes match the source references above. Existing
production behavior satisfies the assigned format, origin, and typography
surface; no runtime, showcase, or CSS changes were made.

- **Timer:01:** `timer_scheduler` asserts the exact labels, ISO durations, and
  next-change delays at second/minute/hour transitions. Clock retains seconds
  after an hour; elapsed represents only whole minutes there. `timer` asserts
  omitted format renders `0s` and explicit clock renders `0:00`.
- **Timer:02:** Extended `timer_scheduler` with “Unix millisecond origins measure
  duration across calendar and timezone boundaries”: two real Unix-millisecond
  origins crossing DST/year boundaries both produce `27h 02m` / `PT97320S` and
  `27:02:03` / `PT97323S`. Switching to omission restores the retained mount
  origin and the next tick becomes `0:01` / `PT1S`. This is deterministic clock
  arithmetic coverage, not a device/timezone browser audit.
- **Timer:03–04:** Strengthened `timer`'s
  `typography_options_are_forwarded_to_the_text_wrapper` to assert literal
  documented names for every type, size, color, and weight rather than deriving
  expected strings from the same enum conversion used by production. The
  default-wrapper assertions cover supporting/secondary and no explicit size or
  weight. These are API/markup assertions, not visual parity evidence.

Checks run here: `node --test tests/timer_scheduler.mjs` (5 passed),
`node --check tests/timer.browser.mjs`,
`rustfmt --edition 2024 --check tests/timer.rs`, and `git diff --check` passed.
Cargo and Chrome were not run, as instructed. The coordinator must run
`cargo test --locked --test timer` and the existing `timer.browser` suite
against its mounted showcase; all shared suites are deferred to it.

**BLOCKED (pinned appearance only):** No reproducible pinned Timer reference
captures or pixel-comparison fixture are available in the assigned files.
Typography markup and the existing browser computed-inheritance assertions do
not establish visual parity. Prerequisite: pinned upstream Timer captures with
fixed clock, font, theme, viewport, and engine settings plus a test comparing
actual rendered output against those captures. Capture/comparison execution
must be performed by the coordinator because this assignment prohibits Chrome.
No visual, manual-device, or spoken-output verification is claimed; parent
closure remains with the coordinator.

## Timer-closure-05: semantic cadence and named examples

Reviewed `AGENTS.md`, recovery notes, saved Timer files at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and pinned component/spec/docs.
The cached upstream component and spec match Git blobs `141a7d65f04b0c814a70ada5005a04f3efa31786`
and `a52d290b7b90acd5d2819647505eb7da8fcda624` respectively. Runtime and named
examples already implement Timer:05–08; production, showcase, and CSS are unchanged.

- Added `timer_scheduler` test “elapsed ticks write synchronized duration only
  at visible second or minute boundaries”. It compares exact text/duration
  pairs, second deadlines, the hour transition, and a full minute deadline with
  no intervening writes or replacement timeout. All six scheduler tests passed.
  The bridge directly owns text/dateTime writes; isolated scheduler coverage is
  not a live Dioxus render-count measurement.
- Added `timer` test
  `initial_duration_is_single_and_quiet_for_both_formats_and_explicit_origins`:
  exactly one time, PT0S, selected-format zero text, no role or aria-live.
  Existing tests cover caller opt-in live semantics and default typography.
- Existing `timer.browser` checks the three named examples, explicit prior
  origin, native duration updates, quiet ancestry and stable DOM/text identity.
  These assertions are behavioral evidence, not appearance comparisons.

Checks run: `node --test tests/timer_scheduler.mjs` (6 passed),
`node --check tests/timer.browser.mjs`,
`rustfmt --edition 2024 --check tests/timer.rs`, and `git diff --check` passed.
Cargo and Chrome were not run as instructed. The coordinator must execute the
`timer` Rust suite and `timer.browser` live suite, plus shared checks.

**BLOCKED (pinned appearance):** Timer:06–08 lack reproducible pinned reference
captures and an actual rendered-output comparison test. Prerequisite: upstream
captures with fixed clock, fonts, theme, viewport and browser engine, and a test
comparing the Dioxus output against those captures. Capture/browser execution is
reserved for the coordinator. No visual parity, manual device checks or spoken
output is claimed. Parent closure remains with the coordinator; evidence is in
`docs/closure-evidence/Timer-closure-05.json`.

## Timer-closure-09: inline, prominent, showcase and formats

Reviewed `AGENTS.md`, recovery notes, saved Timer implementation/showcase at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and upstream component, spec,
docs, `TimerShowcase` and `TimerFormats` source/metadata at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The assigned behavior already
exists. Runtime, showcase and CSS remain unchanged.

- **Timer:09:** Added `timer` test
  `match_surrounding_text_keeps_copy_and_timer_in_inline_text_wrappers`, asserting
  surrounding copy, nested spans, inherit type/color, no explicit size/weight,
  and elapsed zero text. Extended `timer.browser` to compare computed color,
  font size/weight/family and line height against the surrounding copy for the
  actual **Match surrounding text** example, and require inline display on both
  the Timer wrapper and native time. Previously computed inheritance was tested
  only on the separate Inline template.
- **Timer:10:** Added `timer` test
  `prominent_elapsed_time_combines_body_large_primary_and_semibold`, asserting
  all four overrides together on the wrapper and elapsed `0s`/`PT0S`. The live
  suite also asserts the named example's body/lg/primary/semibold tuple.
- **Timer:11–12:** Existing examples match pinned template composition; both
  readings receive the same `long` origin, derived once from baseline minus
  3,753,000ms. The live suite already checks named elapsed/clock output and their
  represented-duration difference (allowing an asynchronous minute boundary).
  Extended it to assert both Timer showcase readings are body/xl/primary/semibold
  and both Formats readings are body/primary without size/weight overrides.
  Source review establishes the shared origin; the tolerant live comparison
  alone does not prove identical origins.

Checks: `node --test tests/timer_scheduler.mjs` passed all six tests;
`node --check tests/timer.browser.mjs`,
`rustfmt --edition 2024 --check tests/timer.rs`, and `git diff --check` passed
after correcting formatting.
Cargo, Chrome, and the full shared suites were not run as instructed. Coordinator:
run `cargo test --locked --test timer` and the existing `timer.browser` suite
against the mounted showcase. No manual device or spoken-output checks claimed.

**BLOCKED (pinned appearance, Timer:09–12):** Reproducible upstream reference
captures and an actual rendered-output comparison fixture are missing. Exact
prerequisite: captures of these four pinned examples with controlled clock,
fonts, theme, viewport and browser engine, plus a test comparing the rendered
Dioxus output against them. The coordinator must perform browser capture and
comparison execution; Chrome is prohibited in this assignment. DOM/computed
style assertions above are behavioral checks, not visual parity evidence.
Parent closure remains with the coordinator; see
`docs/closure-evidence/Timer-closure-09.json`.

## Timer-closure-13: inherited status copy and typography contrast

Read `AGENTS.md`, recovery notes, saved Timer implementation/showcase at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and the pinned
`TimerInline.tsx`, `TimerInline.doc.mjs`, `TimerTypography.tsx`, and
`TimerTypography.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Both named examples already match their source composition; production,
showcase, and CSS are unchanged.

- **Timer:13:** Added `timer_closure` test
  `inline_status_copy_inherits_body_primary_without_overrides`: body/primary
  outer status copy, nested inherit/inherit Timer without size/weight overrides,
  and native zero duration. Existing `timer.browser` compares inline computed
  color, font size/weight/family and line height to surrounding copy and checks
  inline display. Added `inlineContext` assertion for body/primary context and
  exact `Processing for ` plus current reading (not merely a prefix).
- **Timer:14:** Added `timer_closure` test
  `typography_default_and_emphasis_keep_the_same_initial_duration`: supporting/
  secondary defaults without overrides versus body/xl/primary/semibold, both
  initially `0s`/`PT0S`. Existing browser tuples verify the named example's
  overrides; added `typographyContrast` assertion for Default/Emphasized labels,
  strictly larger computed font size and weight, and minute/second readings.
  These are behavior/typography checks, not screenshot comparisons.

Checks run: `node --test tests/timer_scheduler.mjs` (six passed),
`node --check tests/timer.browser.mjs`, `rustfmt --edition 2024 --check
 tests/timer_closure.rs`, and `git diff --check` passed. Cargo, Chrome and shared
checks were not run per assignment. Coordinator must execute `timer_closure`,
`timer`, and `timer.browser` against the mounted showcase.

**BLOCKED (pinned appearance, Timer:13–14):** No reproducible pinned upstream
reference captures or actual rendered-output comparison fixture are available.
Prerequisite: upstream Inline/Typography captures with controlled clock, fonts,
theme, viewport and browser engine, plus an executable test comparing Dioxus
rendered output against them. Browser capture/comparison execution belongs to
the coordinator because Chrome is prohibited here. No visual parity, manual
device checks or spoken output is claimed. Parent closure remains with the
coordinator; see `docs/closure-evidence/Timer-closure-13.json`.

### Integration repair

The coordinator's `timer` run at integration checkpoint
`44b9519da8bfb4546c6d9afc1fb37039bce656fe` reported five passing tests and a
runtime panic in `match_surrounding_text_keeps_copy_and_timer_in_inline_text_wrappers`.
The nested `Text`/`Timer` fixture was constructed before SSR entered its Dioxus
runtime. It now lives in `MatchSurroundingTextFixture`, rendered as a root
component so nested children are constructed inside the runtime. All original
inline inheritance/copy/markup assertions remain unchanged; no production code
was changed. Cargo and Chrome remain unrun per assignment instructions; the
coordinator must rerun `timer`. Pinned-appearance blockers above remain open.
