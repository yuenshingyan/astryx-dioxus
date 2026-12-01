# useOutlineFromDOM port

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Outline/useOutlineFromDOM.ts`, `Outline/useOutlineFromDOM.doc.mjs`, `Outline/index.ts`, and the CLI's `Outline/useOutlineFromDOMHookUsage` template and docs.

## Implementation

- **01–02:** The Outline-owned hook is exported as `astryx_dioxus::use_outline_from_dom`. Pass a `ReadSignal<Option<MountedEvent>>` populated from the article's `onmounted`; the article itself needs no ID. A null ref or renderer without a browser DOM returns no items. The existing collector reads descendant h1–h6 in document order, uses the heading's unmodified ID and trimmed text, and filters missing IDs or text. The hook has no visual variants.
- **03:** The observer is scoped to the mounted article and reacts to child, text and ID mutations. It never assigns IDs. It disconnects when the ref changes or the hook unmounts. Clear the signal when removing an article if the hook's caller remains mounted.
- **04:** The existing **useOutlineFromDOM — Article** showcase now passes the same mounted article ref to the public hook and Outline for scrolling. **Add section** appends an ordinary article heading; no Markdown string is involved. Use the parser-aware companion for Markdown source so the parser and the renderer agree on heading IDs.

## Verification pending

- `cargo test --locked --test use_outline_from_dom` covers an empty null-ref result in SSR even when article headings are rendered.
- `node tests/use_outline_from_dom.browser.mjs` covers the mounted article without a lookup ID, all six levels in document order, trimming and filtering, exclusion of external headings, no generated IDs, additions/removals, text node and ID changes, and **Add section** navigation.
- Neither suite was run here. Manually verify live ref replacement/clearing and observer cleanup, and compare the Article layout with the pinned template. The checklist remains open.

## Blocked separately

The parser-aware Markdown companion is not available in this worktree. Its shared parser, heading-ID and finality dependencies in `src/markdown/parser.rs`, `src/markdown/component.rs` and `src/markdown/mod.rs` are outside this assignment; see the [Markdown outline audit](use-outline-from-markdown-port.md). No DOM fallback for Markdown source was added.
