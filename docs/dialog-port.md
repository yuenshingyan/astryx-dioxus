# Dialog queue evidence (agent-03)

Later prerequisite: [approved automatic title naming and optional-label API](dialog-naming-port.md).
The historical evidence below does not establish full Dialog completion.

Compared the existing native Dialog and saved work in `d352d68` with the
[Dialog source and English API](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Dialog)
and the [seven templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Dialog)
at Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implemented

- **Dialog:04–05:** Standard surfaces clamp to their containing width and the
  dynamic viewport's spacing-token gutters. The existing `400px` and `75dvh`
  defaults are retained. Fullscreen uses a fade and a safe-area fallback when
  neither the caller nor the theme overrides padding. Padding uses the existing
  spacing scale; `None` leaves the choice to the theme, including for a direct
  Layout, while zero is an explicit override.
- **Dialog:06:** The Dialog renderer accepts a `DialogPosition` with optional
  logical `start`/`end` and block `top`/`bottom` fields. CSS handles direction;
  no position centers the native modal. Fullscreen and inline ignore offsets.
  The named export is blocked below.
- **Dialog:07:** Caller-marked autofocus takes precedence over the DialogHeader
  title. Dialog owns focus for its composed header (including suppressing its
  mount focus in inline mode). Initial and returned programmatic focus account
  for input modality without blurring text-entry controls. Reduced-motion
  touch uses a 200 ms fade; mouse uses no animation. Native `showModal()` still
  owns page inertness.
- **Dialog:08–12, 14:** The showcase adds opt-in adaptive profile editing,
  irreversible confirmation, inline/modal form editing, fullscreen documentation,
  scrollable terms, and required ownership transfer. The adaptive example uses
  BottomSheet only by opt-in at `max-width: 1024px`, coarse primary pointer, and
  no hover, or by explicit override. Standard Dialog and AlertDialog do not
  adopt the adaptive policy. The examples use the existing controlled API.

## Verification only

- **Dialog:01, :02, :03 (controlled and inline), :13:** The standard/fullscreen
  variants, purpose options, controlled native modal and inline preview, and
  basic header/body/close showcase already existed. Dismissal policy is
  unchanged: the English table says Form protects after interaction; the
  pinned implementation allows backdrop dismissal only for Info, so Form
  also protects before any interaction. Required consumes Escape and backdrop.
- The SSR and Chrome tests were added or extended but not run. Verify modal
  focus rings and restoration across engines, RTL placement, safe areas on
  devices that report them, sizing/scrolling, reduced motion, adaptive media
  and override, and visual parity of the seven examples during integration.
- Ran focused `rustfmt`, JS syntax parsing, and `git diff --check`. Rust builds,
  browsers and the generated CSS bundle are deferred to the coordinator.

## Blocked

- **Dialog:03 (imperative):** `src/lib.rs` is outside the assignment and its
  `dialog` module is private. The saved implementation in
  `d352d68:src/dialog/use_imperative_dialog.rs` needs to be integrated with a
  root export before callers can render the hook's element; no unused hook or
  substitute API was committed.
- **Dialog:06 (named public type):** `src/lib.rs` needs to re-export
  `DialogPosition` alongside the existing Dialog API after the type is exposed
  from `src/dialog/mod.rs`.

## Dialog-closure-05: remaining contracts (05–08)

Read AGENTS, both Dialog port notes, and `docs/queue-recovery.md`. Reviewed
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it only changes Stack Toast queue
verification, so contains no Dialog patch to recover. Fetched and read
`packages/core/src/Dialog/Dialog.tsx`, `Dialog.doc.mjs`, and
`packages/cli/assets/templates/blocks/components/Dialog/DialogAdaptivePresentation.doc.mjs`
from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production behavior was retained; changes are tests and evidence only.

### Own-prop contract reviewed

| Prop | Values | Default |
| --- | --- | --- |
| `padding` | `0`, `0.5`, `1`, `1.5`, `2`, `3`, `4`, `5`, `6`, `8`, `10` (`SpacingStep`) | Omitted: theme-selected, not a fixed numeric prop default |
| `position` | Optional `DialogPosition` offsets: `start`, `end`, `top`, `bottom`; pixels or CSS values | Omitted: centered |

- **05:** `every_documented_padding_step_is_an_explicit_token_override` renders
  every public spacing alternative and asserts its exact explicit padding token.
  Existing `modal_defaults_render_closed_until_the_browser_can_open_it` asserts
  omission of the explicit padding property. These are SSR contracts, not paint.
- **06:** New private unit test
  `position_is_omitted_for_centering_and_ignored_for_inline_or_fullscreen` renders
  the actual Dialog and asserts margin/offset emission only for positioned
  standard modals, including CSS strings and negative pixels. Existing unit
  tests assert logical property mapping, unset `auto` and invalid-value errors.
  **BLOCKED:** `DialogPosition` is not exported from `src/dialog/mod.rs` or
  `src/lib.rs`. The coordinator must permit/edit the root export (outside this
  allowlist) and export the type through both boundaries. A consumer fixture
  and browser geometry assertions for LTR/RTL start/end and top/bottom must then
  verify public positioning; string assertions alone do not prove mirroring.
- **07:** Existing executable `dialog` browser suite asserts blocked outside
  focus, explicit form-input focus over header, keyboard/pointer title and
  returned opener focus-visible states, immediate reduced-motion mouse opening,
  and coarse reduced-motion fade. Extended it with real CDP touch opening and
  comparison of animation keyframes: opacity 0 to 1, every transform `none`.
  The test pauses on animationstart to inspect the 200 ms animation without a
  timing race, then finishes it. Keyboard Enter now supplies carriage-return
  text, following the saved DialogHeader input repair.
- **08:** Existing opt-in showcase wrapper accepts all three touch policies
  and deterministic overrides, owns/cleans its media listener, and does not
  alter ordinary Dialog or AlertDialog. Existing browser assertions exercise
  all three overrides; extensions exercise overrides on coarse 1024px, the
  1025px exclusion boundary and fine-pointer 1024px exclusion. Ordinary Dialog
  remains standard on the same coarse viewport. These do not claim a manual
  device check or exhaustive hover-capable hardware coverage.

Local verification: focused `rustfmt`, `node --check tests/dialog.browser.mjs`,
JSON parsing and `git diff --check`. Cargo and Chrome were not run by instruction;
coordinator must run Rust `dialog`, the Dialog private unit tests (library suite),
and browser `dialog`. No runtime pass is claimed here.

**BLOCKED — pinned appearance:** no reproducible upstream raster references for
these Dialog states/adaptive recipe are available in the repository. Required:
pinned React reference captures with recorded viewport, DPR, theme/tokens,
Figtree font and renderer version, an approved reference-image directory (none
is allowed for this assignment), then an executable output-image comparison.
The animation-keyframe comparison tests motion only, not raster parity. No
manual device or spoken-output claim is made. Parent closure stays with the
coordinator.

### Integration status-selector repair

Reviewed checkpoint `2b0796e8e9a91767b9a2a97829bf6595fdf57f1a` without merging
it. Its four focused Rust tests passed; browser `dialog` reached Delete, then
failed because `#dialog-examples [role="status"]` selects the first status in
the entire showcase. TextInput and TextArea also render status regions, so that
selector does not identify the deletion result. The confirmation recipe now
names its result `dialog-deletion-status`. Browser `dialog` asserts that Cancel
leaves that result absent, waits for the named result after Delete, and compares
its exact `status` role and full deletion message. No production component or
CSS changed. Re-read recovery notes, the saved Stack Toast-only result and pinned
Dialog source/API/adaptive recipe before repair.

Local repair checks: Node syntax, evidence JSON parsing, and `git diff --check`.
Cargo and Chrome were not run by instruction; coordinator runtime verification
is still required. Existing public-position export and pinned-raster-reference
blockers remain unchanged.

### Integration required-Escape repair

Reviewed `d0b844eabad32f92b40bb473047baac5a0412e63` and its saved check log
without merging. The four Rust `dialog` tests passed. Browser `dialog` then
failed the required-dialog assertion after Escape and backdrop input. The
native runtime only prevented `cancel`; repeated native Escape requests can
become uncancelable (also documented in the existing AlertDialog motion
runtime). Required Dialog now prevents the Escape key's default action before
the native close watcher runs, while retaining native `cancel` handling for
other close-request sources. Info/Form dismissal behavior is unchanged.

The executable `dialog` browser suite now asserts `defaultPrevented` for each
of three Escape presses, and checks both native `:modal` and controlled
`data-open` after each press, separately from the backdrop check. Transfer must
still close and restore focus to its opener. This is a regression assertion,
not a claimed runtime pass or visual comparison.

Local checks: Node syntax for the browser suite and embedded async Dialog
runtime, evidence JSON parsing, and `git diff --check`. No Cargo, Chrome or
background service was started. Coordinator runtime verification remains
required; public-position exports and pinned raster references remain blocked.

## Dialog-closure-09: confirmation, form, fullscreen and scrollable (09–12)

Read AGENTS, both component port notes and recovery notes. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: only Stack Toast queue verification,
with no Dialog patch to recover. Downloaded and read `Dialog.tsx` and all four
assigned `.doc.mjs` files and corresponding `.tsx` templates from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

The current component and showcase already implement these use cases; production
Rust and CSS are unchanged. Added `dialog_closure` SSR tests that render the
actual showcase rather than a duplicate fixture, and extended the existing
executable `dialog` browser suite:

- **09 Confirmation:** SSR checks protected form purpose, warning/action copy,
  destructive variant, action order and no premature deletion status. Browser
  additionally verifies backdrop protection; existing Cancel/no-status and
  Delete/exact-status assertions remain.
- **10 Form:** SSR checks 480px form surface, named fields, autofocus, actions
  and inline editor. Browser checks backdrop protection before interaction,
  Escape and Cancel discarding drafts, reopening from saved state, Save committing
  both fields, and inline edits seeding the next modal draft.
- **11 Fullscreen:** SSR checks the documentation viewer and all five article
  headings. Browser compares its settled bounds to the viewport, compares the
  rendered headings with the five pinned titles, and verifies Close/focus return
  and Escape after reopening.
- **12 Scrollable:** SSR checks 50dvh cap, scrollable body, all fifteen terms,
  final term and footer outside the body. Browser checks actual overflow/height,
  scrolls to the end, compares header/footer rectangles before and after, verifies
  the last term is visible at the bottom, and exercises both Accept and Decline.

These are use-case and behavior assertions, not faithful-template appearance
claims. Existing adaptations remain: controlled modal launchers replace the
imperative/inline launch recipes; confirmation adds an application-owned deletion
status; form uses an initially empty bio and commits drafts; document copy uses
native strong/p instead of the upstream Text composition; terms use an ordered
list and an additional inner height bound. None is presented as a pixel match.

Local checks: focused `rustfmt`, `node --check tests/dialog.browser.mjs`, evidence
JSON parsing and `git diff --check`. Cargo, Chrome and all runtime suites were
not run by instruction. Coordinator must execute Rust `dialog` / `dialog_closure`
and browser `dialog`; no runtime pass, manual device check or spoken output is
claimed. Parent closure stays with the coordinator.

**BLOCKED — pinned appearance for 09–12:** reproducible upstream raster references
are absent. Prerequisites: captures from all four pinned React templates/states,
with recorded viewport, DPR, theme/tokens, Figtree font and renderer version;
approval for a reference-image directory (none is in this assignment's allowlist);
and an executable test comparing the actual Dioxus output images with those
references. The DOM, content and geometry comparisons above do not establish
visual parity. No placeholder or self-generated Dioxus visual baseline was added.

## Dialog-closure-13: basic and required recipes (13–14)

Read AGENTS, both Dialog port notes and queue recovery; reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification only,
no Dialog patch). Read pinned `Dialog.tsx`, `DialogHeader.tsx`, and both
`DialogShowcase` / `DialogWithSubtitle` `.tsx` and `.doc.mjs` files directly from
upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Existing production behavior already implements header/body/close and Required
Escape/backdrop protection. No production component, showcase or CSS changes
were made. Extended the existing executable suites:

- Rust `dialog_closure`: `basic_recipe_composes_a_named_header_body_and_non_submit_close`
  asserts the actual showcase's title reference, native h2, body, header/body
  order, one named non-submit Close and no footer.
  `required_recipe_offers_only_explicit_cancel_and_transfer_actions` asserts
  required purpose/alertdialog role, exact subtitle and body, no header Close,
  two non-submit actions, variants, and header/body/footer/action order.
- Browser `dialog`: basic header Close now runs through native pointer, Enter
  and Space input; each activation must close both native and controlled state
  and restore opener focus. Required retains three separately asserted prevented
  Escape presses and backdrop protection, and adds exact title/subtitle/body,
  AX alertdialog name, exactly Cancel/Transfer without Close, keyboard Cancel
  and pointer Transfer, controlled closure and opener restoration for both.

These verify the existing controlled modal adaptations, not exact catalog
renderings: upstream Basic is inline with Text `Dialog content goes here.`;
our existing basic modal says `Review the workspace details.`. Upstream Required
includes an inline preview launching an imperative modal and quotes the project
name inside Text; our existing example is controlled and uses unquoted plain
body content. No imperative API or recipe rewrite is included in this assignment.

Local checks: focused rustfmt, Node syntax, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, runtime suites and background services were
not run by instruction. Coordinator must run Rust `dialog_closure` (and existing
`dialog`) and browser `dialog`. No runtime pass, manual device check or spoken
output is claimed; parent closure remains with the coordinator.

**BLOCKED — pinned appearance for 13–14:** no reproducible upstream raster
references for these two recipes are present. Required prerequisite: captures
rendered from the pinned React templates with recorded viewport, DPR,
theme/tokens, Figtree font and renderer version, supplied in the allowed
`tests/fixtures/dialog-closure/`, followed by an executable comparison of actual
Dioxus output images against those references. Capture execution must be done
by the coordinator (Chrome is forbidden for this worker). DOM, AX, text and
behavior assertions do not prove visual parity. No placeholder baseline or
comparison that silently skips missing references was committed.

### Integration required-action variant assertion repair

Reviewed checkpoint `ba8c9994f3c92b6f0f6a42d69b2359df2209bc55` and the reported
SSR failure without merging. Re-read AGENTS, recovery notes, the saved Stack
Toast-only result and both port notes; retrieved both assigned pinned `.doc.mjs`
files and `DialogWithSubtitle.tsx` again. The failing test incorrectly required
primary emphasis in the existing controlled recipe. Cancel explicitly selects
Secondary, Transfer omits its variant, and Button defaults to Secondary. The
upstream template explicitly selects Primary for Transfer: this is an existing
appearance difference, not a missing explicit-action/dismissal behavior.

`required_recipe_offers_only_explicit_cancel_and_transfer_actions` now compares
the secondary `data-variant` attribute count to two instead of demanding a primary
class. It retains exact labels/copy, two non-submit buttons, absent Close,
required/alertdialog semantics and slot/action ordering. Production code and
browser assertions are unchanged. Pinned Primary emphasis remains part of the
unresolved appearance comparison, not a claimed parity result.

Local repair checks: focused rustfmt, evidence JSON parsing and `git diff --check`.
Cargo, Chrome and runtime suites were not run by instruction; coordinator must
rerun Rust `dialog` / `dialog_closure` and browser `dialog`. The pinned-reference
appearance prerequisite above remains BLOCKED; parent closure remains with the
coordinator.
