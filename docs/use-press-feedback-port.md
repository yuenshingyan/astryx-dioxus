# usePressFeedback port

Source pin: [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Compared `hooks/usePressFeedback.{ts,doc.mjs}`, `utils/{pressFeedback,pressGesture,interactionOverlay.stylex}.ts`, and the `Hooks/usePressFeedbackHookUsage` template and metadata.

## Implemented

- **01–02:** `use_press_feedback()` takes no options. Spread `attributes` and bind `on_mounted` to the same paint-owning element. The additional private ID is the Dioxus-to-DOM lifetime bridge. Load `INTERACTION_OVERLAY_CSS` once alongside `astryx.css`, and compose one class on that element:

  | Upstream composition | Class |
  | --- | --- |
  | `backgroundColor` (system hover and press) | `astryx-interaction-overlay--background-color` |
  | `backgroundImage` (same, with the surface's base background color intact) | `astryx-interaction-overlay--background-image` |
  | `pressedBackgroundColor` (caller-owned hover) | `astryx-interaction-overlay--pressed-background-color` |

  Press paint uses `--color-overlay-pressed`. The controller paint reserves `background-image` and the release animation on these surfaces; do not layer an independent active rule on top.
- **03–05:** Local surfaces join the existing document controller, not a second press router. The hook has mount bookkeeping, not reactive press state, and no per-surface pointer or key listeners. Fine-pointer CSS owns `:active`; a coarse primary pointer delegates mouse/trackpad and native Space presses too. The shared contact path retains the 150 ms scroller delay, 100 ms lift flash, and theme-clock fade. Local cancellation clears paint without synthesizing or suppressing activation. The innermost marked surface wins, including a disabled one (which does not paint).
- **06 / named example:** `examples/showcase/use_press_feedback.rs` implements **usePressFeedback — Pressable Card**. It opts a non-interactive `Card` surface into the image overlay, adds the tokenized focus outline, and owns its accessible toggle and flip behavior. No built-in interactive control opts into the local recipe. Coarse Space paint is for native button-like controls; the template's `role="button"` Card handles Enter/Space itself, as upstream does.

## Verification-only / open

- `tests/use_press_feedback.rs`: SSR marker and distinct binding IDs, unmodified native semantics, and the named Card's paint-owner attributes and initial toggle state. A virtual DOM test checks that the marked Card root receives all three listeners (mount, click, and keydown).
- `tests/use_press_feedback.browser.mjs`: real DOM layout/computed styles, fine mouse `:active`, coarse mouse and Space, caller-cancelled Space, immediate touch, scroller lift flash and hold, fade interpolation, cancellation and no flick paint, nested ownership, and shared install/dispose via the production JS bridge. The test supplies the renderer channel and touch events; it does not exercise real hardware momentum or the WASM mount path.
- Built-in Button already carries its marker; ClickableCard already uses its dedicated container-press marker. Their existing paint rules were left alone. The Rust and browser tests are pending coordinator execution. Manual checks remain for the named example (click/tap/Enter/Space flip, keyboard focus visibility, side-by-side art and theme appearance), native iOS/Android scrolling/flicks, and a physical mouse or trackpad on a coarse-primary device.

## Blocked by file scope

- `examples/showcase.rs` must register the example for the shared showcase; this assignment can supply only its module and SSR coverage.
- Literal built-in marker parity, if required as part of closing 06, is outside this assignment: `src/clickable_card/clickable_card.rs` uses its internal controller marker rather than the upstream spelling, and `src/item/component.rs` currently implements only the presentational Item, not upstream's interactive variants. No marker should be added to the static Item.

## Closure follow-up: requirements 01–04

Reviewed the saved Git tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`. The hook/controller and focused tests at that saved
result are unchanged in the current tree. No production changes were needed.
Re-read the pinned hook, hook documentation, `pressFeedback.ts`,
`pressGesture.ts`, and `interactionOverlay.stylex.ts` from upstream.

The existing Rust suite `use_press_feedback` verifies the zero-argument public
call, marker spreading without extra semantics, and that the Card paint owner
receives the marker and mount listener. The existing browser suite
`use_press_feedback.browser.mjs` verifies desktop CSS active paint without a
controller attribute, coarse CSS active suppression, immediate coarse mouse and
Space paint, immediate touch outside a scroller, lift flash, hold, fade
interpolation, scroll cancellation without animation, and zero flick paint writes.
It now additionally asserts that a scroller hold remains `on` beyond the onset
and flash clocks and becomes `fading` only when lifted.

### Reproducible isolated overlay captures

The browser suite now captures and compares decoded PNG pixels for **30 cases**:
three compositions × fine/coarse primary pointer × rest/hover/active/on/half-fade.
`tests/fixtures/use-press-feedback-closure/reference.css` is an independent CSS
transcription of the three upstream StyleX compositions, not an import of the
production rules. Source:
`https://raw.githubusercontent.com/meta/astryx/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/utils/interactionOverlay.stylex.ts`
(SHA-256 `0f6d6d1413e3e15cbbd9292e2c433f4581e82110179d76f4ec78bb5b95c8a8f8`).
The fixture retains the upstream overlay tokens, image composition, coarse media
arm, and independently registered strength/keyframes. Both surfaces use the same 96×48
integer clip at device coordinates (16, 16), DPR 1, identical translucent tokens
and backing, no text/fonts, and paused releases at 120 ms of a 240 ms linear clock.
Only one surface is visible per capture; the suite asserts identical bounds and
exclusive visibility before comparing PNGs. Each actual clip must match its independently rendered reference clip within
one 8-bit RGB quantization step per channel per pixel; dimensions and alpha must
match exactly. This narrowly bounds independent gradient dithering, rather than
comparing compressed PNG byte streams. `on` and half-fade references must also
differ from rest beyond that bound, guarding against empty captures.
These are source-derived reference captures generated reproducibly in the test,
not captures of the published React showcase or proof of complete Card appearance.

Coordinator execution against an existing Chromium CDP endpoint:

```sh
cargo test --locked --test use_press_feedback
CDP_URL=http://127.0.0.1:9222 node tests/use_press_feedback.browser.mjs
```

This worker ran only `node --check tests/use_press_feedback.browser.mjs`, JSON
validation, and `git diff --check`; Cargo and Chrome were intentionally not run.
Integration checkpoint `78595e7ccc153d8cc94ed77b233d0edcddf01ec3` reported
three passing Rust tests and a browser PNG mismatch at fine/background-color/on.
The initial repair placed both clips at identical device coordinates, but exact
PNG byte equality still conflates paint with independent gradient quantization
and PNG encoding. The comparison now decodes RGB/RGBA PNGs (all five row filters)
and checks every pixel with a maximum one-step RGB difference, exact alpha, and
exact dimensions. It does not retry, average regions, or ignore differing pixels.
The nonempty-paint guard uses the same comparator, so encoding differences or
one-step noise cannot masquerade as a visible press.

`node --test tests/fixtures/use-press-feedback-closure/compare-png.test.mjs`
verifies all row filters and differing compression levels, accepts one-step RGB
noise, and rejects two-step errors, missing overlays, alpha changes, and geometry
changes. That suite, browser/helper syntax checks, JSON parsing, and whitespace
checks passed locally. Production code and the independent reference CSS are
unchanged. No Cargo or Chrome was run; the coordinator must rerun the browser
suite to confirm the repair against actual captures.

Hardware scrolling, connected-device checks, spoken output, and full named Card
visual parity are not claimed. Requirements 05–06 and parent closure remain with
the coordinator. The checklist remains open.

## Closure follow-up: requirements 05–06

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, the
recovery notes, and the pinned upstream hook, hook documentation and delegated
controller. Fresh downloads of the pinned hook and controller matched the saved
upstream sources byte-for-byte. Production behavior already exists; production
code, the custom Card recipe, and styles were left unchanged.

Extended `use_press_feedback.browser.mjs` to observe actual listener registrations
during production bridge mounts. Assertions require a nonempty first set attached
only to document/window with live cleanup signals, no extra listeners on further
mounts, live signals after partial disposal, all signals aborted after final
disposal, and exactly one replacement set on remount. Existing nested ownership
checks now include a disabled innermost marker: it clears outer paint and paints
neither surface. The suite already covers an unregistered inner marker blocking
ancestor fallthrough. This verifies delegated lifetime rather than inferring it
only from singleton identity. Dioxus keeps mount/config bookkeeping, not reactive
press state; the existing Rust suite asserts the custom paint owner and its
mount/activation listeners.

Requirement 06's local-only usage guidance is implemented and tested by the Card
SSR assertions and the browser's coarse forced-`:active` no-paint assertion.
The existing 30 independent source-derived PNG comparisons remain the visual
comparison, not a DOM-only parity claim. Literal built-in parity is **BLOCKED**:
interactive Item variants are absent from `src/item/component.rs`. The exact
prerequisite is coordinator authorization and a scoped Item implementation/test
assignment outside this worker's allowed files. Do not mark the presentational
Item pressable to work around this. Button is marked; ClickableCard retains its
dedicated container marker. Full Card visual parity and device checks are not
claimed.

Local checks passed: browser syntax (`node --check`), all three PNG comparator
unit tests (`node --test tests/fixtures/use-press-feedback-closure/compare-png.test.mjs`),
evidence JSON parsing, and `git diff --check`. Cargo and Chrome were not run by
instruction. Coordinator must execute `use_press_feedback` Rust and browser suites;
parent closure remains coordinator-owned.
