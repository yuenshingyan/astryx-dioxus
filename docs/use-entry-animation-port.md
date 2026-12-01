# useEntryAnimation port

Source: [`useEntryAnimation.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useEntryAnimation.ts), [`useIsHydrating.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useIsHydrating.ts), and the [hook documentation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useEntryAnimation.doc.mjs). No prior hook implementation or saved entry-animation port was found.

## Implementation

- **01:** `EntryAnimationPreset` provides `SlideDown` (default), `SlideUp`, `FadeIn`, and `ScaleIn`. Slides use `--spacing-2`; scale enters from 95%; all four fade from zero opacity.
- **02:** Call `use_entry_animation_scope()` once in the app root (with Astryx `STYLES` loaded) and `use_entry_animation(preset)` inside the conditionally mounted component. The WebAssembly renderer returns `Some(EntryAnimationStyle)` for eligible mounts. Its Web Animations effect uses the mounted element's `--duration-fast-max` and `--ease-standard`, `backwards` fill, and skips motion when reduced motion is requested at mount.
- **03:** The root gate remains closed during the initial client render, including delayed startup hydration. It arms after the first commit and an already-observed paint or a paint opportunity. Each hook snapshots eligibility once, so an initial component keeps returning `None` on rerenders. Native SSR also returns `None`. A DOM marker check separately suppresses playback on SSR-marked nodes that reach `onmounted` after the gate opens.
- **04:** StyleX itself is not used by Dioxus. Compose the optional effect with normal `class`, inline styles, and any other mount logic by calling `entry.apply_on_mount(&event)` in `onmounted`. The effect does not write classes or inline styles and does not hold the final keyframe over the resting style. `examples/showcase/use_entry_animation.rs` shows a validation message, a toast-style notification, and an expanding section; it demonstrates both an idle initial item and all four dynamic presets.

## Verification only (not run here)

- `cargo test --locked --test use_entry_animation` covers default selection, absence of entry style in native SSR, and the initial showcase markup and accessible controls.
- `node tests/use_entry_animation.browser.mjs` uses an existing CDP endpoint. It exercises the real browser bridge without a showcase build: the deferred paint gate and frame cancellation, all four starting effects, token timing and scoped token overrides, reduced motion, hydration-marker suppression, and coexistence with the resting style.
- With the example registered, set `ENTRY_ANIMATION_SHOWCASE_URL` to exercise the Rust hook and all three example interactions in the same browser test. Repeat against a Dioxus SSR page hydrating after an already-visible initial paint. Manually compare preset direction, travel, scale, and settling against upstream and check the three patterns with reduced motion enabled. A live reduced-motion preference change during an already-running effect is not tracked by the Dioxus port.

## Blocked integration

- `examples/showcase.rs` is outside the assignment and needs to register and render `UseEntryAnimationExamples` for the shared showcase. The shared showcase is client-only; an in-repo delayed-hydration fixture also requires enabling the appropriate Dioxus renderer features in `Cargo.toml`, outside the assignment.
- An already-armed scope cannot return `None` at render time for a separately streamed subtree without a renderer hydration snapshot. Its SSR-marked DOM nodes are guarded at mount; the initial app hydration does not need that fallback.
