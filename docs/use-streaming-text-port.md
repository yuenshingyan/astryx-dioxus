# useStreamingText port

The source is pinned to Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Reviewed and hash-checked `packages/core/src/hooks/useStreamingText.{ts,test.ts,doc.mjs}`, `packages/core/src/theme/useTheme.ts`, `apps/storybook/stories/useStreamingText.stories.tsx`, and `packages/cli/assets/templates/blocks/components/Hooks/useStreamingTextHookUsage.{tsx,doc.mjs}` against the pinned tree.

## Hook and examples

Call `use_streaming_text(&target_text, is_streaming, None)` with the accumulated AI/chat response, not its latest chunk. The transport remains caller-owned. Clear the target for a new response and set `is_streaming` to `false` when the transport finishes to publish the exact final text without waiting for the clock. Render the returned string as plain text or pass it to `Markdown { source: displayed }`; the hook does not change Markdown parsing, styling, or HTML safety. Render static content directly instead of using the hook.

Pass `Some(UseStreamingTextOptions { speed: StreamingTextSpeed::Fast })` for faster catch-up, or use `StreamingTextSpeed::Instant` for a nonanimated surface. The browser also follows `prefers-reduced-motion` as soon as the media query resolves and on subsequent changes. Instant and finished streams return the full current target during render; so does an active stream while reduced motion is in effect. SSR/native has no frame clock and renders an empty prefix for active animated streams, but returns the full instant or completed target.

- **01–02:** Natural (the default) budgets two UTF-16 code units per eligible frame. Fast starts at four and adds up to twelve based on the backlog. The budget accumulates only while a complete reveal unit is waiting, so large words or Markdown constructs can appear together rather than being sliced at the budget boundary.
- **03:** Arrival can arm the browser's `requestAnimationFrame` clock but does not advance it. Ordinary words need a following whitespace delimiter; common Markdown forms such as emphasis, code spans, fenced code, task markers, and inline links/images are grouped. An unterminated trailing word or construct can stay hidden while streaming and is always included when the stream finishes. This is a prefix heuristic, not a CommonMark parser or a guarantee against all changes to the Markdown tree (for example, a later table delimiter can reinterpret an earlier line). The pinned TypeScript actually reveals fixed UTF-16 counts snapped to grapheme boundaries (10 natural / 4 fast); this port follows the checklist and upstream **doc** for pacing and boundaries rather than claiming a literal port of that implementation.
- **04:** The nearest declared `--duration-fast-min` from `ThemeName::use_theme()` sets the frame gate: one-tenth for natural or one-twentieth for fast, rounded with a 4 ms minimum. An unavailable or invalid token falls back to 50 ms natural / 8 ms fast as in the pin. This uses runtime theme values, not stylesheet-only overrides.

`examples/markdown_patterns.rs` renders **useStreamingText — Streaming Response**, **Natural**, **Fast**, **Instant**, **Bursty chunks (large backlog)**, and **Slow trickle** from `examples/showcase/use_streaming_text.rs`, plus a Markdown composition. The offline demo transport can be replayed without a service or network.

## Verification still open

- Native tests: default speed, token duration conversion and fallback, SSR outputs, and named example markup.
- Browser tests: deterministic frame pacing and backlog, split words and syntax, emoji/combining text within words, completion, restart/resume, and RAF cancellation. Set `USE_STREAMING_TEXT_EXAMPLE_URL` to the served `markdown_patterns` example to also test real Dioxus DOM updates, Markdown output, and a live reduced-motion change. Neither the Rust nor the browser suite was run for this change.
- Manual/visual: compare the five stories and the response card with upstream, including restart/slow trickle and the completion snap; check live provider timing versus fallback, Markdown reflow, and perceived pacing in another browser engine.

## Blocked / out of scope

No hook item depends on a file outside the assignment. Registering the examples in the main showcase instead of the standalone `markdown_patterns` example would require `examples/showcase.rs`, which was not changed. The shared checklist remains open.
