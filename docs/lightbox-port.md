# Lightbox implementation checkpoint

## Rust-only dismiss exit and return

The private stage gesture owner now samples dismissal velocity through the existing coalesced-pointer adapter and shared velocity filter. A committed drag plays `zoomMedia.dismiss.dismissPositionSpring` through the photo's `ZoomCore` animator with the exit crossfade role. Its endpoint clears the screen even when the stage is short or has moved without resizing. A rejected or cancelled drag returns on the scoped settle spring from its release velocity. The stage remains unclipped only while this owned motion needs it.

The close request waits for motion completion, then checks its generation and the actual current media before delivery. The viewer's answered render restores fitted identity if the caller refuses closure. Changing zoom availability cannot strand an exit; media replacement and unmount invalidate stale completion. A mouse click does not stop and strand an unzoomed touch return.

`tests/lightbox_dismiss.browser.mjs` covers native spring samples/velocity, exit and return endpoints, delayed close, controlled refusal, zoom-availability changes, replacement before mutation-observer delivery, removal, cancellation, short/moved stages, tempo and reduced-motion exit. It observes the compositor's moving interval separately from its deliberate end hold, without rounding poses or weakening criteria. Existing Lightbox, closure and coast assertions/cases/tolerances remain unchanged. Trusted wheel verification uses host device scale 1 to match the existing CDP CSS-pixel inputs.

Public props, dependencies and established dismissal thresholds are unchanged. Drag shrinking, chrome/backdrop choreography, the source's projected commit decision and full device/AT acceptance remain outside this bounded repair. No inventory entry closes.

## Rust-only zoom-motion owner

`src/lightbox/use_zoom_core.rs` now owns the photo's compositor animator, current presentation, target, zoom state, resize handling and cleanup. Pure geometry lives with the pinned `zoomStage.ts` owner at `src/lightbox/zoom_stage.rs`; the existing gesture owner calls the core rather than running a frame-integrated momentum loop. No public API or dependency changed.

Touch coast uses the canonical decay projection and bounded coast curves, including the edge spring and scoped theme tempo. It remains direct-manipulation momentum under reduced motion. New contacts freeze the presented photo; undragged catch release, keyboard/coast takeover, superseded callbacks, outgoing image styles, and zoom attributes have bounded regression coverage. The image uses the pin's fitted box and top-left transform origin.

The existing browser assertions, cases and tolerances remain intact. Test-side helpers compose individual CSS properties into the existing centre-relative pose and wait for actual native completion before endpoint assertions. Their arithmetic avoids Chromium's float32 `DOMMatrix.translate()` observer path without rounding or snapping residuals. The six geometry tests, focused rendering tests, existing Lightbox/closure browser suites and new native-coast suite passed during this follow-up; current lint/build results are reported separately at delivery.

This is not full Lightbox migration acceptance. The established +/- toggle wording, exactly-2× double tap and dismissal threshold remain unchanged. Adaptive double-tap zoom, the full pinch-limit/velocity gesture port, full dismissal chrome/backdrop choreography, all-context source appearance, device engines and spoken output remain separate gates. No inventory entry closes here.

## Lightbox-closure-13: Zoom recipe verification

Reviewed the saved implementation, showcase, tests and port notes at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md` before
extending the existing `lightbox` browser suite. Re-read revision-pinned raw
upstream `LightboxZoom.tsx`, `Lightbox.doc.mjs` and `useZoomStage.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The Zoom recipe already supplies
`has_zoom`, the coastline media/caption and caller-owned visibility through the
library hook. Production code and showcase are unchanged.

For **Lightbox:13**, the existing CDP mouse sequence asserts off-center double-click
zooms to 2x with negative horizontal translation, and drag increases translation.
Added assertions that dragging preserves scale and modal visibility; the second
double-click restores the complete affine matrix to `[1, 0, 0, 1, 0, 0]` (not just
the pressed flag). The test now closes directly while mouse-zoomed, waits for no
modal and restored thumbnail focus, and reopens to assert an identity transform
and unpressed zoom surface. The existing executable Rust `lightbox` suite covers
configured image zoom markup and closed-viewer media absence; runtime interactions
remain browser assertions, not SSR claims.

Local checks: `node --check tests/lightbox.browser.mjs`, evidence JSON parsing and
`git diff --check`. Cargo, Chrome, background services, manual devices and spoken
output were not run; executable suites are declared for coordinator execution.
This assignment verifies behavior only, not pinned appearance. No reproducible
upstream raster reference or screenshot comparison is supplied or claimed.
Parent closure remains coordinator-owned.

## Lightbox-closure-09: named recipe verification

Reviewed the saved component, showcase, browser coverage and notes at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, the recovery notes, and the current
implementation before extending tests. Re-read the revision-pinned raw sources in
Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/Lightbox/{Lightbox.tsx,Lightbox.doc.mjs,useLightbox.tsx}` and
`packages/cli/assets/templates/blocks/components/Lightbox/{LightboxGallery,LightboxHookUsage,LightboxShowcase,LightboxVideo}.tsx`.
All four requested recipes already exist; production code and showcase are unchanged.
The Gallery uses explicit caller-owned state rather than upstream's hook; the
Gallery Grid now uses the public library hook (not the older saved local adapter).

Extended the existing executable `lightbox_closure` browser suite:

- **Lightbox:09:** iterate all four thumbnails, compare loaded image alt and exact
  counter with the selected index, then browse to a neighbour. A retained dialog
  marker and zero native close events assert that browsing keeps the modal session.
- **Lightbox:10:** compare all six triggers' alt, role, tab index, popup type and
  initial visibility. Each chosen index opens via click, Enter or Space; an
  unrelated key leaves it closed. Exact image/counter and all six `aria-expanded`
  values identify the selected item. Escape restores focus and clears visibility.
- **Lightbox:11:** compare the dialog rectangle with `[0, 0, innerWidth, innerHeight]`,
  and assert the loaded image's exact alt and caller caption text. This is a
  fullscreen/content contract, **not** a visual comparison.
- **Lightbox:12:** with zoom requested for video, assert native controls/inline
  playback, disabled image zoom, unclaimed keyboard/wheel/double-click events,
  unchanged transform after synthetic mouse drag, and no zoom pressed state.
  Synthetic events are not native-control scrubbing or device evidence.

Existing `lightbox` Rust tests assert controlled gallery index/counter, plain-text
caption rendering and native video controls even with zoom requested. Existing
`lightbox` browser coverage also checks actual video playback time advancement,
paused/no-autoplay defaults, fullscreen bounds, Gallery Grid keys, and gallery
button/key/swipe browsing. These suites are declared for coordinator execution.

Local checks: Node syntax for `tests/lightbox{,_closure}.browser.mjs`, evidence JSON
parsing, and `git diff --check`. Cargo, Chrome, services, physical devices and spoken
output were not run. No pinned appearance claim is made: there are no reproducible
upstream reference captures or pixel comparisons for these recipes in this change.
Presentation limits recorded below remain open; parent closure is coordinator-owned.

## Lightbox-closure-05 verification follow-up

Integration repair after the reported `2.33333 != 3` scale assertion failure:
CDP `touchMove` does not release an omitted contact. The fixture had left both
pointers in the pinch recognizer, so its supposed pan changed the pinch span.
The repaired test records the real second DOM pointer ID and explicitly dispatches
its `pointerup` before continuing CDP moves. It retains the exact unchanged-scale,
translation, post-release momentum, and non-dismissal assertions at both viewport
sizes, and adds an unchanged-scale assertion immediately after selective release.
This transition is **synthetic pointer coverage**, not native selective-contact
release or physical-device evidence. CDP still supplies the pinch, subsequent
moves and final all-contact release. Production code is unchanged. Node syntax,
evidence JSON parsing and diff checks passed; Cargo and Chrome were not run.
Coordinator runtime rerun is required.

Reviewed the saved Lightbox implementation, browser/SSR suites, and port notes at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, plus `docs/queue-recovery.md`, before
extending tests. Re-read upstream `Lightbox.tsx`, `Lightbox.doc.mjs`, and
`useZoomStage.ts` at `476a3153417dbf75c565f7df05b0784e94ddd59e` via revision-pinned
raw GitHub URLs. The requested dismissal, navigation, zoom and pan behaviors already
exist; no production code was changed.

`lightbox.browser` now repeats both-direction swipes, outside tap, off-center
double-tap zoom in/back, exact centered 2x keyboard toggles, reset, pinch-to-single-
finger continuation, post-release momentum, short-drag rejection and fitted-photo
downward dismissal at 390×844 and 820×1180 with mobile/touch emulation. Momentum
asserts translation continues after release; event timestamps fix the input velocity
independently of CDP latency. The selective lift uses the synthetic pointerup bridge
described above because CDP cannot express that lift with an omitted move contact.
Existing assertions exercise close/Escape, buttons and
arrows, pointer-anchored double-click, ctrl-wheel, mouse drag and wheel/arrow pan.
`lightbox_closure.browser` additionally asserts no interactive descendants inside
the configured caller caption text and verifies the active image's alt text.
`lightbox` already checks required supplied alt rendering and escaping an anchor
caption as text. These are executable suites declared for coordinator execution,
not locally passed browser/Rust results.

Local verification: Node syntax checks of both browser suites, evidence JSON parse,
and `git diff --check`. Cargo, Chrome, services and device checks were not run.
No screenshot comparison or pinned appearance claim is made for these behavioral
requirements. Parent closure remains coordinator-owned.

**BLOCKED for full Lightbox:08 caption enforcement across both public APIs:**
`LightboxMedia.caption: Option<Element>` still permits interactive children. Enforcing
plain text there needs explicit approval to break that compatibility API (or an
approved backwards-compatible caption policy). `LightboxItem.caption: Option<String>`
already prevents interactive caller content. Both item types require an `alt` field;
this is not a claim that arbitrary empty or unhelpful caller descriptions are validated.

## Lightbox-closure-01 verification follow-up

Integration repair: annotated the State ownership showcase's `on_open_change`
closure parameter as `bool` to resolve E0282 reported at checkpoint
`4109f8df216a9ac4c97b36110910c6a319233a24`. This preserves the existing
close-request behavior. Direct rustfmt, browser-suite syntax, evidence JSON parsing,
and diff whitespace checks passed; compilation and browser execution remain
coordinator-owned and were not run for this repair.

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(including its existing Lightbox tests and port notes) and `docs/queue-recovery.md`.
Re-read `Lightbox.tsx` and `Lightbox.doc.mjs` from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`: required visibility/callback/media,
image/video types, controlled/uncontrolled index, and zoom/autoplay defaults match
the existing configured API. No production implementation changes were needed.

For **Lightbox:01–04**, `tests/lightbox.rs` already asserts image/video attributes,
plain-text escaping, single/gallery navigation markup, controlled-index precedence,
zero/supplied default index, zoom/autoplay flags, and closed media absence. Added
single-item array/empty-gallery and image-with-autoplay regression assertions.
`tests/lightbox_closure.browser.mjs` uses the new State ownership showcase to assert
that rejected index/close requests leave caller-controlled state unchanged, accepting
requests updates it, and uncontrolled Previous/Next changes both the media and
counter while notifying the caller. It also asserts fresh-mount default index,
bounded navigation, literal caption text, video autoplay/native controls, and
unclaimed video zoom input with zoom requested. Existing `lightbox.browser` covers
single-image dismissal, controlled gallery navigation, default paused native video,
and actual image zoom/pan interactions.

Local checks: direct rustfmt check, Node syntax check, and git diff whitespace
check. Cargo and Chrome were not run, as instructed; the declared Rust and browser
suites require coordinator execution. These are behavioral assertions, not visual
comparisons or spoken-output/device evidence. No pinned appearance claim is made;
there is no reproducible upstream screenshot comparison in this assignment.
The legacy rich-caption compatibility API and broader presentation limits below
remain unchanged; parent checklist closure belongs to the coordinator.

`Lightbox` and the original `LightboxMedia` struct remain source-compatible. The new `LightboxWithOptions` takes a `LightboxItem` or a gallery (`Vec` or array). Items require `alt` and accept plain-text `caption`; `LightboxItem::image` selects the default image type. Videos use native inline controls and opt-in autoplay (subject to the browser's autoplay policy). The viewer does not run zoom and pan gestures on videos or intercept their control keys.

Both entry points share the fullscreen native Dialog and its close request and focus behavior. In `LightboxWithOptions`, `index` is caller-controlled when supplied. Otherwise `default_index` initializes local state at mount (zero by default). The active position is bounded to the current gallery; navigation requests do not wrap. Close, Escape, tapping beside the media, or a downward touch drag on a fitted photo request dismissal without changing caller-owned visibility. The stage uses the active media only and resets zoom on media change or close. Previous/next, direction-aware arrows, and horizontal touch swipes navigate; a zoomed image uses arrows, drag, or trackpad scroll to pan instead. Ctrl-wheel and pinch zoom continuously; double-click/double-tap zoom about the pointer, Enter/Space on the zoom surface and +/- toggle 2× about the center, and 0 fits the image. Touch panning carries canonical scroll-view coast and edge bounce even under reduced motion, because it continues the user's own manipulation.

## Pinned source comparison

Compared with `packages/core/src/Lightbox/{Lightbox.doc.mjs,Lightbox.tsx,useZoomStage.ts,useLightbox.tsx}` and the five `Lightbox/` showcase templates at Meta Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`. The port follows the source's bounded navigation, defaults, RTL navigation versus physical panning, and separation of video controls from image interactions. The Rust keyboard implementation follows the checklist's +/- toggle wording; upstream uses + to zoom in and - to return to fit. The original caption disclosure and its two-line measurement remain in use. The disclosure still occupies a separate row instead of the upstream inline placement.

The five templates are present in `examples/showcase/lightbox.rs`: `LightboxGallery`, `LightboxHookUsage`, `LightboxShowcase`, `LightboxVideo`, and `LightboxZoom`. Offline media are the pinned coastline image and resized JPEG/transcoded video copies of the templates' `apps/docsite/public/template-assets` files. The separate long-caption demo retains the original API as a compatibility example.

## Checklist follow-up (agent-02)

### Implementation changes

- **Lightbox:06:** Touch gallery swipes can start on the video picture as well as beside it. The bottom 48px are reserved for native controls as in the pinned source; ordinary taps remain native, and a recognized drag does not become a playback click.
- **Lightbox:07–08:** After a pinch, the remaining finger can keep panning a zoomed photo and release with momentum. It cannot become a fitted-photo swipe or dismissal midway through the same gesture.
- **Lightbox:10–11:** The showcase-local hook supplies the Gallery Grid's role, tab stop, popup type, visibility and click/keyboard handlers. The primary fullscreen example now demonstrates the configured API with a plain-text caption.

### Verification only

- **Lightbox:01–04:** Added SSR assertions for open/closed media, plain-text escaping, single vs. gallery mode, controlled index precedence, uncontrolled initial index, native video attributes, and zoom/autoplay defaults. Runtime uncontrolled navigation and autoplay policy still need verification.
- **Lightbox:05–13:** Extended the Chrome integration script to cover gallery navigation, emulated touch swipe and dismissal, outside taps, Gallery Grid activation and focus return, native playback, and desktop and emulated touch zoom/pan. Physical phone/tablet and trackpad checks still need to verify video swipe versus control scrubbing, touch double-tap, pinch-to-pan and momentum.
- The pinned implementation, docs, hook and five template files were matched against the pinned tree's blob hashes. Focused rustfmt, JS syntax and diff checks passed. An offline pointer-event mock verified the video control exclusion, swipe and native tap, pinch-to-pan continuation, momentum and teardown. It is not a browser or device test. Rust/SSR/WASM builds and browser execution were deferred to the coordinator.

### Blocked or outside this assignment

- **Lightbox:02, :08:** The configured API enforces plain-text captions. Enforcing the same on `LightboxMedia.caption: Option<Element>` would break the original `Lightbox` API and requires approval.
- **Lightbox:10 (subsequent useLightbox assignment):** The Gallery Grid now uses the standalone library `use_lightbox` re-exported from the library root. Video and Zoom also exercise the hook. See [useLightbox port notes](use-lightbox-port.md) for the API adaptation and declared, not locally executed, hook suites.

The checklist remains open. Full upstream presentation parity is not claimed: the native Dialog adapter and existing caption geometry remain in place instead of the upstream layer stack, shared caption band, and animated pager/dismissal chrome.
