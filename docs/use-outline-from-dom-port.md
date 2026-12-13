# useOutlineFromDOM port

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Outline/useOutlineFromDOM.ts`, `Outline/useOutlineFromDOM.doc.mjs`, `Outline/index.ts`, both CLI Outline hook templates, and `Outline/useOutlineFromMarkdown.ts`. The saved result at `f8e2af30` changes only Stack Toast suite routing. The DOM hook and Article example from `d3e417cf` are already present, so the closure follow-up changes no production code.

## Implementation

- **01–02:** The Outline-owned hook is exported as `astryx_dioxus::use_outline_from_dom`. Pass a `ReadSignal<Option<MountedEvent>>` populated from the article's `onmounted`; the article itself needs no ID. A null ref or renderer without a browser DOM returns no items. The existing collector reads descendant h1–h6 in document order, uses the heading's unmodified ID and trimmed text, and filters missing IDs or text. The hook has no visual variants.
- **03:** The observer is scoped to the mounted article and reacts to child, text and ID mutations. It never assigns IDs. It disconnects when the ref changes or the hook unmounts. Clear the signal when removing an article if the hook's caller remains mounted.
- **04:** The existing **useOutlineFromDOM — Article** showcase passes the same mounted article ref to the public hook and Outline for scrolling. **Add section** appends an ordinary article heading; no Markdown string is involved. For Markdown source, the pinned example uses `useOutlineFromMarkdown` on the same source passed to `Markdown`. Use the parser-aware companion with the renderer's plugin list and parse finality so both agree on heading IDs; do not fall back to DOM scanning for that example.

## Verification pending

- `cargo test --locked --test use_outline_from_dom` covers an empty null-ref result in SSR even when article headings are rendered.
- `node tests/use_outline_from_dom.browser.mjs` compares exact rendered link labels (without trimming in the test), decoded fragments and levels in mixed document order. It checks that absent and empty IDs are unchanged, blank-text and outside headings are excluded, and adding/removing a heading, renaming its text node or changing its ID updates the list. Before and after **Add section**, the test compares links with native `article > section > h2` targets and checks that activation focuses the new article heading and updates the fragment.
- Neither suite was run here; both are declared for the coordinator. The hook itself has no visual output. These assertions do not verify the parent Outline example's appearance or live ref replacement/cleanup.

## Blocked separately

**Article appearance:** A visual comparison for the parent Outline example needs reproducible captures of the original `useOutlineFromDOMHookUsage.tsx` rendered from the pinned revision, initially and after one **Add section** activation. Record the upstream build, browser version, viewport, device scale, theme and fonts, then compare screenshots of the Rust example under the same conditions. The Rust example uses a native `<article>` and grid instead of upstream ScrollableArea and stacks; no screenshot comparison was made.

**Markdown companion:** The parser-aware Markdown companion is not available in this worktree. Its shared parser, heading-ID and finality dependencies in `src/markdown/parser.rs`, `src/markdown/component.rs` and `src/markdown/mod.rs` are outside this assignment; see the [Markdown outline audit](use-outline-from-markdown-port.md). No DOM fallback for Markdown source was added.
