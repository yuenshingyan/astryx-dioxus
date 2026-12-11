# Outline checkpoint

`src/outline/` renders a named table-of-contents landmark with native fragment links and an automatic or caller-controlled current location. It preserves document order, percent-encodes heading IDs, inherits the shared link renderer, and uses logical indentation at both densities.

## Pinned comparison

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e` and matched the cached Git blob hashes against the recursive tree:

| Source | Blob |
| --- | --- |
| `Outline.tsx` | `70646fea84e431aacb1d25e1f58b7393048472c1` |
| `Outline.spec.md` | `4a6b29a13ae78eeb7c91cc47bddb1ec6aab9ddbb` |
| `Outline.doc.mjs` | `de8d5b1f38aab9fd5c53342e74ec6fd7d85552b6` |
| `Outline.test.tsx` | `e2281153cdd2128ca70c7593bcbcd52f6fd4b678` |
| `useScrollSpy.ts` | `4f5bb389d576c14a133c6c58b8786b31c0cd2fce` |
| `utils/scrollingAncestor.ts` | `3d90ba283cc92e663f43a19356558d01a187dbf1` |
| `utils/scrollView.ts` | `370a01c654c86ee207d623dd30cb2d165a58dd69` |
| `OutlineShowcase.tsx` | `e3f3a5ca2fdfc15247358cf7d88a2e973c8e4fc5` |
| `OutlineDeepNesting.tsx` | `c034897582daff706c42405fe18760d68d2d4bd1` |
| `OutlineDensity.tsx` | `6a43c6aca11cbe3c52c58a1957b33ce7c3f9a60f` |
| `OutlineControlled.tsx` | `2185cb89ac03b5852fc3da6d39e15264d8a26a0c` |

| `useOutlineFromDOM.ts` | `ee133e2a801c56ede4755cae34af48aa73a93746` |
| `useOutlineFromDOMHookUsage.tsx` | `f0dcfa87b0025e0ec2f9684d7d40b6d5ed131f00` |
| `useOutlineFromMarkdown.ts` | `7d96fc2c10ae7ac294fece0b536f7edb1f48a233` |
| `useOutlineFromMarkdownHookUsage.tsx` | `f8aa1202d6aa1db0e744856c50b2ae13b550e32e` |
| `Markdown/plugins/headingLinks.ts` | `40e02017bdedb37dbe8332e167e5f9e40ae5cf67` |

## Implementation

- **01–02, 05, 09, 17:** Retains the SSR marker, token-derived indicator geometry, compact/default rows, and flat native anchors. Levels 1–6 use the pinned four indents (1–2 and 5–6 share an indent). Both density examples now update from the same selection to demonstrate the marker moving. Links remain in the normal Tab order; Space uses the same activation path as native Enter.
- **03, 08, 10, 14:** Controlled state disables the spy and receives link selections without mutating caller state. The Controlled showcase uses that callback and retains Previous/Next and status. Basic shows an uncontrolled sticky outline with a scrollable article and reports spy changes. Tracking uses live positions, choosing the last heading past the activation line, with first/last fallbacks at the bounds.
- **04, 06–07, 12–13:** The mounted web panel ref overrides nearest-ancestor detection. Both activation and landing use the scrollport top plus the offset and the heading's own `scroll-margin-top`. Managed navigation moves only the resolved root, including at zero offset (unlike upstream's zero-offset `scrollIntoView`, which can move outer roots). It updates the fragment and focuses the heading without an extra scroll. `has_scroll_on_click: false` leaves scrolling to the caller and resolves immediately. Reduced motion uses an instant jump. `on_navigate_end` means resolution, including wheel/touch/key interruption, supersession, or timeout; it does not imply arrival or fire on unmount. The sibling panel example clears and replays a heading flash with these callbacks.
- **18:** The Article example uses the public `use_outline_from_dom` hook with the mounted article ref; Add section appends a heading and the observer derives its link from the DOM. See the [hook verification notes](use-outline-from-dom-port.md).

Reused the preserved mounted-ref navigation and DOM observer contributions (`704e381`, `9c89b50`) as the starting point. The checklist remains open.

## Verification only

- Focused SSR assertions cover the six-level flat list and named examples. Existing SSR assertions cover density, marker markup, and pinned arrangement. Run `tests/outline.rs` with the coordinator's Rust checks.
- `tests/outline.browser.mjs` covers Tab/Enter/Space and heading focus, indicator height/alignment and movement at both densities, controlled link updates without scrolling, automatic/explicit pane tracking, wheel interruption and instant resolution, and the appended DOM heading link. This browser coverage is authored, not run. Published visual parity, forced colors, assistive technology, and browser listener cleanup are not verified. The upstream spec's coarse-pointer cross-fade is not part of this jump-instantly implementation.

## Outline-closure-01 review

Reviewed the preserved contribution at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(including `971df8a0`, `704e381a`, and the subsequent SSR correction), the recovery
notes, and freshly fetched pinned `Outline.tsx`, `useScrollSpy.ts`, and
`Outline.spec.md`. The implementation and existing Outline suites at the saved
result are unchanged at this task's starting point. The two implementation blobs
match the hashes above. No replacement production code is necessary for 01–04.

- **Outline:01:** `indicator_uses_the_visible_row_and_stays_hidden_without_a_match`
  checks the default/compact markers and active-row index. `outline.browser`
  compares row versus indicator height/top at both densities, then waits for a
  transition and verifies alignment after selection. These are geometry checks,
  **not a pinned appearance comparison**.
- **Outline:02:** `renders_all_heading_levels_in_one_ordered_tab_sequence` checks
  one flat list, six links in input order, matching IDs, labels, levels, the
  pinned `[1, 1, 2, 3, 4, 4]` indent mapping, and absence of tree/expansion roles.
  The showcase test checks links against unique document fragment targets.
- **Outline:03:** `outline.browser` checks spy scroll changes and callback text;
  it now also lets an uncontrolled link's default smooth scroll settle and
  checks its current link, fragment, and callback text. Controlled selection is
  checked via callback-driven status and current link; viewport scrolling and
  resize must not replace the controlled selection.
- **Outline:04:** `outline.browser` now records the uncontrolled pane's actual
  `scrollTo` behavior (`smooth` with the prop omitted). For caller-owned scrolling
  it asserts no `scrollTo`, `scrollBy`, or `scrollIntoView` calls on window or
  elements, unchanged viewport position, and updated hash/current/status.

Local checks: JavaScript syntax, direct rustfmt check of `tests/outline.rs`, JSON
parsing, and whitespace checks only. Cargo and browser execution are deliberately
left to the coordinator. No device or spoken-output checks were performed.
Pinned appearance remains **BLOCKED**: obtain a reproducible upstream Outline
reference capture at the pinned revision (with viewport, fonts, theme, density,
and active state specified) and run an image comparison against matching port
captures. There is no such reference/comparison in this contribution; geometry
assertions must not be reported as visual parity. Parent closure stays open.

## Outline-closure-05 review

Reviewed the saved Outline contribution at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, its preserved `704e381a` and
`971df8a0` navigation work, recovery notes, and current implementation before
editing. Read cached pinned `Outline.tsx`, `useScrollSpy.ts`, and
`Outline.spec.md`; their Git blob hashes match the recursive tree for
`476a3153417dbf75c565f7df05b0784e94ddd59e` and the table above. Production
behavior already exists; no production code or showcase replacement was needed.

Extended the existing executable `outline` browser suite
(`tests/outline.browser.mjs`), retaining the existing `outline` Rust suite:

- **Outline:05:** Existing SSR assertions check the default named nav and flat
  native Tab sequence. Browser assertions inspect the named navigation AX node,
  successive Tab focus and exit, and Enter fragment/heading focus. Space now also
  exercises managed reduced-motion navigation, in addition to caller-owned
  controlled selection. This does not claim spoken output.
- **Outline:06:** Compare current links with headings positioned 4px before and
  after their activation lines, including reverse scrolling. The Basic pane
  omits offset (0); the explicit sibling pane uses 40px. Landing comparisons use
  each heading's computed scroll margin, scrollport border, and offset. Assert
  the explicit pane is not the Outline's ancestor and viewport scroll stays
  unchanged for pane navigation.
- **Outline:07:** Exact callback log comparisons cover wheel interruption and
  instant navigation, with a remaining-distance assertion proving interrupted
  end does not imply arrival. Record reduced-motion `scrollTo` behavior and
  position synchronously: it must request `instant` and already be at the target
  when the call returns. An explicitly simulated non-arriving external
  `scrollTo` starts a second navigation synchronously inside the first request,
  guaranteeing supersession before fallback can run. Assert the ordered paired
  log, timeout resolution without movement, resumed tracking, and no duplicate
  ends after late scrollend/wheel and another timeout interval.
- **Outline:08:** The unchanged Basic example is uncontrolled. Browser assertions
  check initial Introduction, Installation after crossing the activation line,
  Introduction on reverse scroll, and matching change-notification text. The
  existing smooth link selection checks current/hash/callback for Reference.

Local checks: `node --check tests/outline.browser.mjs`, JSON parsing/evidence
shape, pinned source blob comparisons, and `git diff --check`. Cargo and Chrome
were not run, no background service was started, and browser/SSR execution is
left to the coordinator. No device or assistive-technology checks are claimed.
Parent closure remains open. Pinned visual parity remains **BLOCKED** pending
reproducible upstream Basic reference captures at the pinned revision with
viewport, fonts, theme, and active/scroll state specified, matching port captures,
and an executable image comparison; these geometry assertions are not that
comparison.

## Outline-closure-09 review

Reviewed `AGENTS.md`, the recovery notes, saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
and preserved Outline commits `704e381a` and `971df8a0` before editing. The saved
result itself changes Stack Toast verification, not Outline; its Outline component
blob matches the current component. The earlier closure-09 queue record contains
only worker exit 143, not a replacement patch to recover. Read pinned Outline,
scroll-spy and spec sources; freshly fetched Density, Controlled, heading-links
plugin and Markdown hook sources and matched their Git blobs to the pinned tree.

No production changes are needed for 09, 10 or 12. Extended the existing executable
`outline` suites (`tests/outline.rs` and `tests/outline.browser.mjs`):

- **09:** Compare all five density rows' destinations/order, labels, levels,
  indentation and typography. Assert reduced block padding explains the measured
  row-height reduction. Retain marker alignment/movement assertions. These are
  geometry checks, not pinned appearance evidence.
- **10:** `controlled_id_is_authoritative_including_empty_and_unmatched_values`
  asserts explicit, empty and unmatched caller IDs versus the uncontrolled first
  item fallback. Browser assertion checks a caller that does not accept selections:
  navigating to Tokens leaves Theming current. Existing callback-driven selection,
  caller buttons and scroll/resize assertions remain.
- **11 — BLOCKED:** Current Markdown still lacks the canonical heading-links
  plugin/projection, namespace and streaming finality API; the source-derived hook
  cannot be supplied correctly within this assignment's allowed files. Integrate
  that Markdown dependency (or authorize edits under `src/markdown/`) before
  testing shared heading identity, namespace isolation and streaming finality.
  DOM extraction is not a substitute. See the hook audit linked above.
- **12:** Retain explicit sibling panel ref, 40px fixed-header activation/landing,
  heading margin and unchanged viewport assertions. Add independent-pane isolation:
  scrolling Basic to Introduction cannot replace the panel's Reference selection.

Local checks: direct `rustfmt --edition 2024` on the changed Rust test, JavaScript
syntax, JSON parsing/evidence shape, pinned Git blob comparisons and whitespace.
Cargo, browser execution, and shared suites are left to the coordinator, as
requested; no service was started. No manual device or spoken-output checks.
**Pinned compact appearance remains BLOCKED:** provide reproducible upstream
captures at the pinned revision (viewport, fonts, theme, density and active state),
matching port captures and an executable image comparison. No DOM/geometry check
here establishes visual parity. Parent closure remains with the coordinator.

## Outline-closure-13 review

Read `AGENTS.md`, recovery notes, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and preserved contributions
`704e381a`/`971df8a0` before adding tests. The saved result's component and
showcase match the current versions. Read cached pinned `Outline.tsx`,
`useScrollSpy.ts`, `Outline.spec.md`, and `OutlineControlled.tsx`; their Git
blob hashes match the pinned recursive tree and the table above. Both assigned
behaviors already exist, so production code, CSS and showcase remain unchanged.

- **Outline:13:** New executable `outline_closure` browser suite seeds a real
  reduced-motion arrival and compares the landing against offset plus heading
  margin. It then holds the external smooth-scroll boundary open, observes the
  previous effect cleared after start, interrupts with wheel, and checks exactly
  one effect on the resolved heading. Repeating the same heading must remove the
  old node and create a fresh animation node. Exact paired callback logs and node
  identity must remain unchanged after late scrollend/wheel and the fallback
  interval. Existing `outline` also checks supersession/timeout callback pairing.
- **Outline:14:** Added
  `controlled_showcase_renders_previous_next_status_and_four_destinations` to
  `outline`: checks the Controlled title, initial Details status, two ordered
  buttons, four ordered destinations, and the unique current link. New browser
  coverage exercises both caller buttons, both endpoint clamps, and link-driven
  selections in both directions, comparing status, current link and fragment.

Local checks: direct rustfmt, JavaScript syntax, evidence JSON parsing and
whitespace checks. Cargo, Chrome, SSR execution and shared suites were not run;
coordinator must execute the declared `outline` Rust and `outline` plus
`outline_closure` browser suites. No service was started. These assertions do not
establish pinned visual parity, manual device behavior or spoken output. No
appearance reference was added or claimed; the separate pinned-appearance
prerequisite documented above remains open. Parent closure stays with the
coordinator.

## Outline-closure-17 review

Reviewed `AGENTS.md`, recovery notes, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and the preserved `971df8a0`
Outline contribution before editing. Component and showcase still match that saved
result; the earlier closure-17 record contains only worker exit 143, no patch.
Fetched the pinned `OutlineShowcase.tsx`, `useOutlineFromDOMHookUsage.tsx` and
`useOutlineFromMarkdownHookUsage.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e` and verified all three Git blob hashes
against the pinned recursive tree and table above. Inspected current component,
DOM hook/observer, showcase and existing suites. No production changes needed for
17/18; retained their implementation unchanged.

- **17:** Added `showcase_primary_outline_preserves_pinned_arrangement_and_current_marker`
  in the executable `outline` Rust suite: 240px wrapper, five ordered labels,
  destinations, levels and indents, default density, unique Theming current link,
  visible decorative indicator and row index 2. Extended executable `outline`
  browser suite to seek each real marker transition to start/middle/end at both
  densities and assert positive duration, strictly intermediate geometry, and
  final row alignment. Existing transition and row-height assertions remain.
  **Pinned appearance is BLOCKED:** provide reproducible upstream captures of
  OutlineShowcase at the pinned revision with viewport, fonts, theme, density and
  active state specified, matching port captures, and an executable image
  comparison. These SSR/geometry checks are not visual parity evidence.
- **18:** Extended `outline` browser with `assertArticleLinks`: compare all live
  article headings with all derived links by ID, label, level and order initially
  and after two Add section clicks; require unique fragment targets. Activating
  the second appended link must update the hash and focus its article heading
  without moving the outer viewport. No production replacement was needed.
- **19 — BLOCKED:** The source-derived hook and Docs Article example remain
  absent. First integrate the shared Markdown heading projection, renderer IDs,
  heading-links/plugin and finality dependency (or authorize edits under
  `src/markdown/`). The current renderer emits no generated heading IDs. See
  [the source audit](use-outline-from-markdown-port.md). A DOM-based example or
  separate slugger would not establish source/renderer synchronization.

Local checks: JavaScript syntax, direct rustfmt, evidence JSON parsing and
whitespace checks. Cargo, Chrome, SSR/browser execution and shared checks were
not run, per assignment; coordinator must execute declared `outline` Rust and
browser suites. No service started, manual device checks or spoken-output claims.
Parent closure remains with the coordinator.

## Blocked

- **11, 19:** `src/markdown/component.rs` and `src/markdown/mod.rs` lack the shared heading-links extension and streaming finality API. The renderer and `use_outline_from_markdown` need the same namespaced, depth-first heading IDs and finality, including IDs consumed by nested headings that Outline does not list. Do not substitute a separate slugger or hand-maintained destinations.

Formatting, JavaScript syntax, and `git diff --check` passed. A Node mock exercised the composed landing line, wheel interruption, reduced-motion Space activation, caller-owned scrolling, and DOM observer updates and cleanup. It is not browser evidence. No Rust build, SSR run, browser, or generated CSS update was started; these are coordinator checks.
