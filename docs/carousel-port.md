# Carousel: native scrolling checkpoint

`src/carousel/` renders a named region with keyed, named slides, optional CSS snapping, and optional logical previous/next buttons. The scroller enters the tab order only on overflow. When a focused edge button disappears, focus moves to the scroller. Button scrolling respects reduced motion.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Carousel/Carousel.tsx` (`571b92e0125c6986f2be3f2d3e94e5829518ecfe`), its spec (`5674ed79f4ee201e1aae20dbf767d579a41ef692`), and the Workflow steps showcase (`77085094b1df4356ffe6fda46ce5aa6719b12ab5`). The adapted showcase retains the five workflow cards and buttonless snap arrangement, and adds an RTL navigation example.

After bringing the earlier local checkpoint forward to the split CSS layout, the CSS bundle check, all five Rust checks, and the Carousel, ScrollableArea, and showcase-navigation Chrome suites passed. The focused suite verified accessible region and slide names, keyboard scrolling, RTL edge controls, focus handoff, and removal of the scroller tab stop when the content fits. The edge-fade follow-up uses the same overflow detection for navigation buttons and masks. It fades only edges that have more content, mirrors in RTL, and can be disabled with `has_edge_fade: false`. Forced colors omit the mask; the scroller’s keyboard focus outline is drawn outside the mask. The bundle check, all five Rust checks, and the same three Chrome suites passed. Chrome checked computed masks at the start, middle, and end, on resize, with the opt-out, and under forced colors. Looping, imperative navigation, iOS snap paging, and visual parity remain open. The checklist remains open.

## Shift+wheel follow-up

The existing Carousel scroller owns a non-passive wheel listener only while its content overflows, using the same greater-than-1px threshold as its tab stop. It removes the listener when content fits again or the controller is torn down. Following the non-paging path in pinned `Carousel.tsx`, it leaves already-handled events, unshifted wheel input, horizontal trackpad input, and zero vertical deltas alone. For Shift+wheel with only a vertical delta, it prevents the native default without stopping propagation and passes the raw `deltaY` to horizontal `scrollBy({behavior: 'auto'})`. It does not reverse the physical delta in RTL or release the event at an edge while the row still overflows. The browser handles clamping and any existing CSS snap; the existing scroll observer still updates fades, buttons, and edge focus behavior.

`node tests/carousel_wheel.mjs` passed against the production controller with simulated DOM and observer boundaries. It covers listener registration/removal as overflow changes and on teardown, input filtering, raw deltas, and consumption at exhausted edges. The showcase points to existing non-snapping LTR and RTL rows for manual comparison. Formatting, CSS bundle verification, the renderer-independent library check and Clippy, and the wasm showcase type check also passed.

No preview, browser test, or full suite ran for this follow-up. Real wheel/trackpad defaults, native snap settling, and edge focus during wheel scrolling remain unverified in browsers. The scroller CSS was left unchanged, so `auto` follows the port's existing scroll behavior rather than importing upstream's smooth CSS default. Looping, touch parity, snap paging, imperative control, and broader visual parity remain open.

## Button navigation step

Previous and Next now request the larger of one first-slide width or one viewport minus half that slide's width, matching the non-paging path in pinned `Carousel.tsx`. With narrow slides, the requested step leaves some overlap between views; with a wide first slide it can exceed one viewport. The browser still handles clamping and any snap settling. RTL, reduced motion, and the existing edge and focus behavior are unchanged. The focused Node controller check verifies the requested steps; browser settling was not checked.

## Looping and imperative control

Use `CarouselWithControls { carousel: props, has_loop: true, on_ready: move |handle| { /* store handle */ } }` to opt in. It renders the same carousel and accepts the existing `CarouselProps` unchanged, so existing struct literals and `has_snap: bool` remain valid. Looping defaults to off. With looping enabled and content overflowing, both edge buttons and fades remain available, as in the pinned implementation; Previous at the start wraps to the end and Next at the end wraps to the start. Neither navigation nor fades appear when the row fits.

`on_ready` is optional and supplies a `CarouselHandle` once the mounted scroll controller is listening. `scroll_next()` and `scroll_prev()` use the button navigation path, including RTL, looping, and reduced motion. `scroll_to(index)` takes a zero-based index, clamps to the last slide, and scrolls only the carousel to the slide's padded start (subject to the browser's scroll range and native snap). `can_scroll_next().await` and `can_scroll_prev().await` read live layout through Dioxus's document bridge. An unmounted handle sends no commands and answers `false`.

The default gap is now step `1`; the existing shared `SpacingStep` type remains accepted by `CarouselProps`. Padding applies inline, with matching inline scroll padding. The region defaults to “Carousel” and slides to “Slide N of M”; callers can still provide their own names. Keep critical content outside the carousel; it never rotates automatically.

## Named arrangements

Compared the four template metadata files and implementations, Carousel's docs, spec and implementation, and the separately owned SnapPaging sources against the Git blob IDs in `/tmp/astryx-next/tree.json` for `476a3153417dbf75c565f7df05b0784e94ddd59e`.

| Pinned template | Showcase behavior |
| --- | --- |
| `CarouselCards` | Five feature cards use native start snapping and the existing overflow-driven buttons and fades. |
| `CarouselShowcase` | The existing workflow row retains its five steps and buttonless native snap. |
| `CarouselSnap` | Five named team cards with large Avatars and role Badges use native start snapping and the existing overflow-driven buttons. |
| `CarouselSnapPaging` | **useSnapPaging — Onboarding Pages** uses the opt-in `CarouselWithSnapPaging` companion and switches between one view and one card per flick. See [the paging port notes](use-snap-paging-port.md). |

## Verification-only requirements

The integrated checkpoint already implements `Carousel:01`–`:03`, native snap in `:04`, the handle in `:05`, and the semantics and input behavior in `:06`–`:07`. The public gap prop accepts all documented steps and remains typed as the existing shared `SpacingStep` (a superset of those steps). No controller behavior was reimplemented.

The existing three native examples cover `Carousel:08`–`:10`. The workflow row now uses the pinned card layout (minimum width and a stack with supporting text); it stays buttonless as in the template source. The separate looping example uses matching padding and scroll padding and exposes an imperative jump for end-to-end verification without changing the named arrangements.

`node tests/carousel_wheel.mjs` passed, including the production request bridge with simulated DOM boundaries: both directions in LTR and RTL, live edge queries, indexed padded alignment with index clamping, overflow-only looping, and teardown. Rustfmt, browser script syntax, and `git diff --check` passed. The added SSR tests and expanded browser suite were not run. Browser checks cover the named rows, native snap stops and the padded jump, edge buttons at both wrap points, default accessible names and Tab access. Still verify both-direction handle lifecycle in a mounted renderer, physical Shift+wheel and trackpad input, and visual parity against the pinned catalog. Shared Rust and CSS checks are deferred to the coordinator.

## Carousel-closure-01 verification

Reviewed the saved checkpoint at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the tip itself changes Stack Toast verification), `docs/queue-recovery.md`, and
pinned `Carousel.tsx` and `Carousel.spec.md` fetched from Meta Astryx revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Requirements `Carousel:01`–`:03`
already exist; this assignment changes no production code or paging recipe.

- `tests/carousel.rs`: `projects_spacing_steps_to_their_shared_tokens` asserts
  all seven gap and eleven padding token mappings;
  `defaults_to_named_region_with_named_slides_and_no_snap_or_loop` asserts gap 1,
  padding 0, enabled fade/buttons and absent loop; `native_snap_allows_disabling_buttons_and_edge_fades`
  asserts both opt-outs.
- `tests/carousel.browser.mjs`: added computed gap and horizontal sibling geometry
  comparisons for all seven gaps; both inline padding and scroll-padding values
  for all eleven paddings in LTR/RTL; off-stop native scroll requests must settle
  with the second slide at the padded start (within 1px). Existing checks assert
  wrap in both directions, retained edge buttons, computed fade masks, and
  disappearing buttons/masks when a non-looping row fits.
- `tests/carousel_wheel.mjs`: added exact button-visibility and fade-state arrays
  at start/middle/end in LTR/RTL, with and without loop, and no actionable
  overflow at 0px/1px excess width. Existing requests verify actual wrap deltas.

Executed here: `node tests/carousel_wheel.mjs`, browser script syntax check, and
`git diff --check` passed. Cargo and Chrome were deliberately not run; the
coordinator must run the declared Rust/browser suites on the combined commit.
No device or spoken-output checks are claimed.

Pinned appearance is **BLOCKED**: no reproducible captures of the pinned original
Carousel states and no corresponding image-comparison baseline are available in
this worktree. Closing visual parity requires those reference captures (with
viewport, theme, font and state setup) and a raster comparison of rendered port
captures against them. The geometry/mask assertions above are not visual parity.
Hook-valued paging and the onboarding recipe remain outside this assignment.

## Carousel-closure-01 integration repair

Coordinator checkpoint `cf0ec86c2292d8e43d0c86561c0074a3ea6377c1` passed
all three `carousel` SSR tests but failed the browser padding `0.5` alignment
assertion. The padding loop reused the preceding selected snap stop and issued
`scrollBy`, an intended-direction request that can exclude the current stop from
snap selection. The repaired test resets to inline start for each padding and
uses an absolute off-stop `scrollTo` target (intended end position). It retains
the real native-snap alignment comparison within 1px for all eleven steps in
both directions; no production code or tolerances changed.

Local repair checks: `node --check tests/carousel.browser.mjs`,
`node tests/carousel_wheel.mjs`, JSON parsing and `git diff --check` passed.
Cargo and Chrome were not run as instructed; coordinator execution of the
repaired browser suite is still required. The pinned visual-reference blocker
above remains unchanged. No integration checkpoint was merged.

## Carousel-closure-05 verification

Read `AGENTS.md`, these port notes and `docs/queue-recovery.md`; reviewed saved
checkpoint `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and its existing Carousel
implementation/tests before extending coverage. Fetched and inspected the pinned
`Carousel.tsx` and specification (blob IDs above), plus `CarouselCards.doc.mjs`
(`1cf85ce22265352fd822b5da2efa75718d22026d`) and `CarouselCards.tsx`
(`bd895b81502f1c3cc9528f0a64f5a4b2c06b4c24`) from revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Requirements `Carousel:05`–`:08` already have production implementations; no
production Rust/JS/CSS was changed. The added showcase controls exercise the
public Rust handle rather than bypassing it with DOM requests. They expose
next/previous/indexed commands, live availability queries with completed-response
counters, and removal while retaining the old handle. An outside-carousel note
warns against placing essential content only inside horizontal scrolling.

- `carousel_closure` SSR: `custom_names_preserve_carousel_and_slide_semantics`
  checks custom region, button and slide names, wrapper count and rendered order;
  `empty_carousel_has_a_region_but_no_numbered_slides` rejects fictitious numbering.
  Existing `carousel` SSR checks default APG names and attributes.
- `carousel_closure` browser: invokes all five handle methods in LTR/RTL, compares
  padded index alignment within 1px, verifies index clamping without page movement,
  start/middle/end/fit availability and safe retained-handle use after unmount.
  CDP horizontal-wheel and Shift+vertical-wheel inputs must actually scroll both
  writing directions. Cards assertions compare all five pinned title/description
  strings, native snap settling, automatic button/fade edge states and fit
  suppression, and an unchanged scroll position over a bounded 1200ms idle period.
- Existing `carousel` browser retains actual Tab/arrow-key checks and accessibility
  tree assertions. `carousel_wheel` executes production controller/request scripts
  with simulated DOM boundaries, asserting input filtering, raw wheel deltas,
  live queries, navigation/loop deltas, fit gating and teardown.

Local checks passed: `node tests/carousel_wheel.mjs`, syntax checks for both
Carousel browser scripts, standalone rustfmt on changed Rust files, JSON parsing,
upstream Git-blob digest comparison and `git diff --check`. Cargo, Chrome and all
shared suites were deliberately not run; the coordinator must run the declared
Rust and browser suites on the combined commit. No service was started. No manual
device or spoken-output verification is claimed.

Pinned Cards appearance remains **BLOCKED**: supply reproducible captures from
the pinned original with viewport, theme, font and start/middle/end/fit setup,
then run an executable raster comparison against matching port captures. No
such reference/comparison is available here, and the DOM/mask/geometry tests do
not establish visual parity. Hook-valued paging and the onboarding recipe remain
held and were not changed or assessed by this assignment. Evidence is recorded
in `docs/closure-evidence/Carousel-closure-05.json`; parent closure is left to the
coordinator.

## Carousel-closure-05 evidence declaration repair

The integration verifier rejected `carousel_wheel` in the evidence's `browser`
array: it is a standalone Node controller check (`tests/carousel_wheel.mjs`),
not a tracked `*.browser.mjs` suite. Removed only that suite declaration; its
executed assertions remain documented in the requirement summaries. The declared
browser suites remain `carousel` and `carousel_closure`, alongside the same Rust
suites. No production or test behavior changed, and no integration checkpoint was
merged.

Repair checks: staged closure-evidence selection (`--require-closure-evidence
--list`), the standalone Node controller check, and `git diff --check` passed.
Cargo and Chrome were not run. The pinned Cards visual-reference blocker above
remains unchanged.

## Carousel-closure-05 SSR runtime repair

Integration checkpoint `04047c55013fc14cf914d4f52563ede5341cf343` reported a
Dioxus runtime panic in `custom_names_preserve_carousel_and_slide_semantics`.
The test constructed its `slide_label` callback in the outer `rsx!` before
`render_element` established a runtime. Moved that fixture into
`CustomNamedCarousel`, rendered by the SSR runtime. All custom region, navigation
and slide-name assertions, wrapper count, rendered-order and absent-live-region
assertions remain unchanged. No production code changed and no integration
checkpoint was merged.

Repair checks: standalone rustfmt, `node tests/carousel_wheel.mjs`, JSON parsing
and `git diff --check` passed. Cargo and Chrome were not run as instructed;
coordinator rerun of `carousel` and `carousel_closure` remains required. The
pinned Cards reference-capture/raster-comparison blocker remains unchanged.

## Carousel-closure-09 verification

Reviewed `AGENTS.md`, recovery notes and saved Git checkpoint
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before inspecting the current
implementation. Fetched the Carousel implementation/specification and both
assigned template metadata/TSX files from `facebook/astryx` revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`, verifying their Git blob digests.
`CarouselShowcase.doc.mjs` is `2cb704e8ebcbf3060c368a36284351c41cd83898`;
`CarouselSnap.doc.mjs` is `e3e7bd19ee2b433750259790abd659c418181e1b`.
Their TSX blobs are `77085094b1df4356ffe6fda46ce5aa6719b12ab5` and
`e42e1a5080dfcac764883ad987d3570e740d152c`, respectively.
The existing examples already implement `Carousel:09` and `Carousel:10`;
no production Rust, showcase or CSS was changed. The Workflow source explicitly
sets `hasButtons={false}` despite its metadata's generic reference to arrows.

Extended `carousel_closure` browser assertions to compare all five Workflow
heading/description pairs and all five Team name/role pairs in order, count
Team Avatars and buttons, and check Workflow's lack of buttons. Both rows must
use native mandatory snapping, expose start alignment on every slide, and have
no paging attachment. In LTR and RTL, off-stop absolute scroll targets for each
subsequent card must settle within 1px of its measured start, clamped at the
trailing range where full start alignment would leave empty space. Team Previous
and Next clicks must actually move away from their respective edges, with the
corresponding button visibility transitions. Existing `carousel` browser checks
keyboard browsing and accessible region/slide names; existing `carousel` and
`carousel_closure` SSR suites check semantics.

Passed locally: `node --check tests/carousel_closure.browser.mjs`,
`node tests/carousel_wheel.mjs`, JSON parsing and `git diff --check`.
Cargo, Chrome and shared checks were not run, as instructed. The coordinator must
run declared `carousel` and `carousel_closure` Rust/browser suites. No background
service was started and no manual device or spoken-output checks are claimed.
Hook-valued paging and onboarding were not changed or assessed.

Pinned appearance for both recipes remains **BLOCKED**: provide reproducible
captures of the pinned original Workflow and Team rows, including viewport,
theme, fonts and scroll-state setup, and execute a raster comparison against
matching port captures. No such references/comparison exist here. Geometry and
DOM assertions do not establish visual parity. Evidence is recorded in
`docs/closure-evidence/Carousel-closure-09.json`; parent closure stays with the
coordinator.

## Blocked requirements

`Carousel:04` and `Carousel:11` can use the new `CarouselWithSnapPaging` companion, which preserves `CarouselProps.has_snap: bool`. The exact `Carousel { has_snap: paging }` spelling remains blocked on approval for a public API change. Browser and physical-input verification for the paging companion and example are still open.
