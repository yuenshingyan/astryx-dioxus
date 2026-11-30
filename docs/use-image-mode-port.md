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

## Blocked / separately owned

- `examples/showcase.rs` is outside the assignment. Register `examples/showcase/use_image_mode.rs` and render `UseImageModeExamples` there to expose the named example and enable its browser integration case.
- The pinned night image is not checked in. Exact photo parity would need `tests/fixtures/media-theme/moody-scene-horizontal-1.png`, outside the assigned paths. The example intentionally uses an existing offline substitute rather than a remote image.
