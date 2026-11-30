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

The checklist remains open.
