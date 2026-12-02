# useTruncation closure handoff

Closure 01 addressed `useTruncation:01`–`:04` and restored the saved Text
showcase fixture. Closure 05 covers `useTruncation:05`–`:06` below. Neither
assignment closes the parent hook or claims appearance parity.

## Pinned behavior and ownership

Reviewed Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/Text/useTruncation.ts`, its docs and tests, the shared resize
and mutation observers, and the CLI `Text/useTruncationHookUsage` template. The
reviewed files were checked against the pin's Git tree blob hashes.

The hook remains owned by Text (`src/text/use_truncation.rs`,
`src/text/use_truncation.js`); the shared observers remain in `src/utils/`.
Rust requires `max_lines` and takes an explicit `is_expanded` flag (`false` for
normal clamped measurement). The caller binds `onmounted` and the matching
`data-astryx-truncation-id` to the measured element. The result signals expose
width overflow for one line and Range height versus clamped `offsetHeight` for
multiple lines. While expanded, the hook keeps the last clamped answer (it does
not measure a box first mounted expanded). Resize and text or child mutations
refresh both signals in clamped mode, and reattachment removes the old
registrations. No production hook changes were made.

## Saved work and baseline diagnosis

`f8e2af308` only changes the Stack Toast verifier mapping; it has none of the
saved hook fixture. The recovery notes point to `e4f10771`, which has the fixture
and focused suites but does not mount the fixture in `TextExamples`. The saved
verifier timed out looking for `#tx-status`. Both `showcase` and `text_patterns`
now pick up the recovered fixture through `examples/showcase/text.rs`.

Against the unchanged `21c1927e` baseline source, the old assertion in
`tests/text.browser.mjs` checks exactly what the old `HookCell` renders: a native
`title` with the full path when clipped. It would reject the recovered fixture's
intentional absence of `title`. The next assertion counted every tooltip node
under `#text-examples`, which would also count the two explicit closed Tooltip
siblings that the recovered fixture composes after measuring. The updated test
asserts the two closed tooltips by anchor ID, their full path and description,
and the fitting path's lack of recovery affordances. Only those two explicit
fixtures are excluded from the original no-eager-Text-tooltip census. This is a
source diagnosis; neither baseline nor updated Text suite was run in Chrome.

The status fixture exercises two text swaps with identical offset dimensions
and the same measured span. It can also wrap the full message without clipping
while retaining the last clamped result. The browser suite checks that the
expanded box fits its content, the hook still reports truncation and the tooltip
still contains the measured full text, then checks that clamping resumes
observation. The offline `use_truncation_closure` browser suite checks 24
clamped cells share the same observer instances and that directly reattaching
one clamped ref releases both registrations for its still-connected old root
without affecting its peers. These are behavioral assertions, not visual
reference comparisons.

## Integration repair

The verifier reported passing `text`, `text_truncation`, and the focused Rust
suites, then failed `use_truncation` on expanded status geometry: the answer
and anchor were retained, but the text still overflowed horizontally and the
box was no taller. Dioxus 0.7.10 restores omitted inline declarations when
updating `style`, so the saved fixture kept `white-space:nowrap` and
`overflow:hidden` after expansion. Each fixture style now explicitly overrides
the previous clamp. The browser test checks computed wrapping, overflow and
ellipsis through expansion and reclamping, alongside the original geometry and
retained-answer assertions. The SSR test checks the explicit unclamped styles.
An offline Node probe using the installed Dioxus interpreter with stub CSSOM
storage reproduced the saved fixture's stale clamp and checked that the repair
sets and restores all three declarations. Focused formatting, syntax, JSON and
diff checks passed. No production hook code changed; the coordinator still
needs to rerun the Rust and browser suites.

## Content feedback (`useTruncation:05`–`:06`)

The pinned `Text/useTruncation.doc.mjs` recommends applying a matching clamp
at the call site and passing measured `fullText` to a Tooltip enabled only
by `isTruncated`. `useTruncationHookUsage.tsx` uses a one-line path, a
two-line path and a fitting path. Its `1` and `2` are example values, not
style presets: `0` is off, `1` checks horizontal overflow and any value
above `1` measures multiline clipping. The recovered fixture is already
mounted in `TextExamples`; no showcase or production hook change was needed.

- Use `Text` or `Heading` for built-in clamping and on-interest tooltip
  feedback. The `text` browser suite checks keyboard reveal of the full
  clipped Text, and `heading` checks pointer reveal of the full clipped
  Heading and its also-measured multiline case.
- Use the hook directly when the caller owns the rendering, as in the path
  table and custom live status. The `use_truncation` browser suite checks
  computed clamps and actual overflow, absence of a Tooltip for fitting
  content, and that a DOM-only path edit updates the Tooltip even though
  the caller prop is unchanged. The Rust rendering test checks arbitrary
  multiline clamp counts (4 and 17) and no pre-layout Tooltip.

These are behavioral checks. No pinned table or Tooltip image comparison
is claimed. Such a comparison needs a reproducible capture of the pinned
React/StyleX example in matching states and a rendered-output comparator.
Cargo and Chrome execution are deferred to the coordinator.

## Remaining blockers from closure 01

- **01:** Zero clears both outputs in clamped mode, but changing to zero while
  expanded keeps the old answer because the expanded branch wins. Full closure
  needs permission to edit `src/text/use_truncation.js` so zero takes precedence.
- **04:** The pinned hook and tests intentionally wait for the ResizeObserver's
  first post-layout notification on fresh roots. Only already-observed roots
  get a guarded microtask; without ResizeObserver the first read is synchronous.
  The pinned hook docs instead describe a postcommit microtask, as does the
  assignment. Full closure needs a decision on whether to retain the pinned
  behavior or implement literal microtask batching. The latter needs permission
  to edit `src/text/use_truncation.js`, update its API notes in
  `src/text/use_truncation.rs`, and update `tests/text_truncation.browser.mjs`,
  which explicitly asserts the current scheduling contract.

An offline Node probe of the unchanged production scripts with stub observers
reproduced both blockers. Ran focused `rustfmt`, JavaScript syntax checks and
`git diff --check`. Cargo and Chrome were not run as requested; the declared
suites are for the coordinator. No pinned visual parity is claimed. A separate
appearance claim would require reproducible renders of the pinned example and
an actual capture comparison, not these DOM assertions.
