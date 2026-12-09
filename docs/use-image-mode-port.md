# useImageMode port

Source audit: Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/hooks/useImageMode.{ts,doc.mjs,test.ts}` and `packages/cli/assets/templates/blocks/components/Hooks/useImageModeHookUsage.{tsx,doc.mjs}`. No existing hook or saved port was found. The current `MediaTheme` already handles explicit dark and light modes; that behavior was not changed.

## Implemented

- **01–03:** `use_image_mode` takes `Option<&str>` and `UseImageModeOptions`, returning `Option<ImageMode>`. The default result while loading, server-rendering, or on failure is `None`; callers can choose `Dark` or `Light`. The default region is the full image and the default threshold is `0.5` (strictly above is light; equality is dark, as in the upstream source). Invalid normalized rectangles or thresholds and crops that round to zero pixels also use the fallback.
- **04:** The browser bridge decodes an image into an `ImageBitmap`, averages the RGB channels of the upstream 10×10 `OffscreenCanvas` sample, and applies APCA's sRGB conversion and lightness power curve. It does not attach a canvas to the page or read layout. This is off-DOM sampling, not a worker implementation or a guarantee of frame timing.
- **05:** URL, region value, and threshold changes trigger fresh analysis. Changing only the fallback changes unresolved output without another request. Replacing or unmounting the hook's request cancels the task and aborts an in-flight fetch; late results cannot replace the current image's mode. Fetch uses CORS; inaccessible, non-successful, or undecodable images leave the fallback in place. The hook is for changing still images, not rapidly changing video frames.
- **useImageMode — Photo Caption:** The showcase component samples the top 30% at threshold `0.4`, retains the dark fallback while switching, and passes the detected side explicitly to `MediaTheme`. It uses the checked-in beach image and a dark-forest substitute for the upstream mountain-at-night photo.

## Verification only (not run here)

- `cargo test --locked --test use_image_mode`: option defaults and SSR fallback with no, empty, and present sources; both explicit fallback sides.
- `node tests/use_image_mode.browser.mjs`: real browser decode and OffscreenCanvas for whole-image and offset-region sampling, saturated colors, custom threshold and equality, CORS fetch mode and simulated rejection, HTTP and decode failure, cancellation and late replies, and no canvas inserted in the DOM.
- With `USE_IMAGE_MODE_SHOWCASE_URL` set after wiring the example, the same browser file also exercises the actual hook: fallback while a photo fetch is held, cancellation on source replacement, and `MediaTheme` switching to match the decoded photo.
- Manual checks remain open: compare the caption placement, crop, and foreground contrast to the catalog on narrow and wide viewports; check the first client frame and switching in other browser engines. The checklist remains open.

## Closure assignment useImageMode-closure-01

Re-audited the pinned hook, hook docs, and upstream tests at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, plus the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md`.
The saved hook, browser suite, and port notes match the current baseline. No
production changes were needed for requirements 01–04.

Focused assertions added:

- `server_render_preserves_every_fallback_for_absent_and_pending_sources` tests
  all three fallback choices against absent, empty, whitespace, and present
  sources. Rust `None` represents both JavaScript null and undefined source.
  This is SSR evidence, not a mounted loading/error test.
- `node tests/use_image_mode_closure.browser.mjs` decodes generated offline PNGs
  and compares 64 RGB/threshold outcomes with the pinned APCA formula. It checks
  whole-image and rounded normalized crop draw arguments on a non-square bitmap,
  regional versus whole-image results, RGB averaging before APCA, and zero-pixel
  crop failure. Guards reject DOM creation/insertion and common layout reads
  during analysis. The existing browser suite separately checks null results on
  HTTP, CORS and decode failure; Rust maps those unresolved results to the chosen
  fallback. Its optional showcase case verifies mounted dark fallback while a
  request is held, but requires `USE_IMAGE_MODE_SHOWCASE_URL`.

Local checks: `node --check` on both browser suites and `git diff --check`.
Cargo and browser execution were deliberately **not run**, per assignment; the
coordinator must execute the declared suites. No manual device, spoken-output,
frame-timing, or visual-parity claim is made. These requirements concern a
non-rendering hook: the numeric reference comparison is not an appearance
comparison and does not close photo-caption appearance or other requirements.

## Closure assignment useImageMode-closure-05

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and the hook/docs at pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The production hook, bridge,
and showcase implementation are unchanged from the saved tree. Requirement
`useImageMode:05` already exists: request equality includes source, region and
threshold; replacing the request cancels analysis; bridge failures send null;
Rust applies the caller fallback. The public hook docs recommend `MediaTheme`
and explicitly exclude rapidly changing video frames. No production edit needed.

Extended focused evidence:

- `use_image_mode` browser suite now asserts `disconnected: null` separately
  from `blocked: null` for simulated network and CORS fetch rejection, alongside
  existing HTTP/decode failure and CORS-mode assertions. These mocks exercise
  rejection handling, not an actual cross-origin server's response headers.
- Its mounted showcase case asserts a new fetch for each photo switch, fallback
  while pending, `MediaTheme` light after analysis, dark after processed network
  and CORS errors, and light after a later successful source. It waits for the
  Eval acknowledgement (the request signal becomes aborted) before asserting
  error fallback, so loading alone cannot satisfy those assertions.
- `unresolved_image_fallback_pairs_with_explicit_media_theme` in the Rust
  `use_image_mode_closure` suite asserts dark/light/off MediaTheme attributes and
  retained caption content for all three fallback choices and absent/first/
  replacement sources on SSR. This is not mounted fetch-error evidence.

Local checks passed: `node --check tests/use_image_mode.browser.mjs`,
`node --check tests/use_image_mode_closure.browser.mjs`,
`rustfmt --edition 2024 --check tests/use_image_mode_closure.rs`, and
`git diff --check`. Cargo and Chrome were not run, as instructed. Coordinator
commands: `cargo test --locked --test use_image_mode --test use_image_mode_closure`
and `node tests/use_image_mode.browser.mjs`; set `USE_IMAGE_MODE_SHOWCASE_URL`
to a coordinator-served showcase containing the registered example to run the
mounted integration assertions. Without it that part is skipped explicitly.

BLOCKED: the mounted source-change/error-to-MediaTheme evidence requires
registration and rendering of `UseImageModeExamples` in `examples/showcase.rs`
(outside this assignment's allowed paths), a served build, and
`USE_IMAGE_MODE_SHOWCASE_URL` pointing to it. The base bridge suite remains
executable independently. No device, speech, visual parity, or video-performance
claim is made; this non-rendering hook requirement does not close photo-caption
appearance, and DOM attributes are not a visual comparison.

## Blocked / separately owned

- `examples/showcase.rs` is outside the assignment. Register `examples/showcase/use_image_mode.rs` and render `UseImageModeExamples` there to expose the named example and enable its browser integration case.
- The pinned night image is not checked in. Exact photo parity would need `tests/fixtures/media-theme/moody-scene-horizontal-1.png`, outside the assigned paths. The example intentionally uses an existing offline substitute rather than a remote image.
