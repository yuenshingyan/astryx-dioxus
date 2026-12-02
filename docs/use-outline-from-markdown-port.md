# useOutlineFromMarkdown source audit

Compared the current Rust worktree and saved Markdown/Outline work against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Outline/useOutlineFromMarkdown.ts`, `Outline/useOutlineFromMarkdown.doc.mjs`, `Outline/parseOutlineFromMarkdown.ts` and its tests, `Markdown/headingProjection.ts`, `Markdown/plugins/headingLinks.ts`, and the CLI's `Outline/useOutlineFromMarkdownHookUsage.tsx` template.

## Verified by inspection

- **01–04:** The upstream hook memoizes by Markdown string, ordered plugin-list reference, and finality. Its pure counterpart, `parseOutlineFromMarkdown`, defaults to a final parse and consumes the renderer's shared heading projection. The projection returns only root headings, in source order, with plain-text labels and levels 1–6. Code fences don't enter the projection. Without the heading-links plugin only root headings consume generated IDs; with it, nested headings consume IDs in traversal order but still don't enter the outline.
- **05 — upstream multiple-document pattern:** Create one `createMarkdownHeadingLinks({headingIdPrefix: ...})` entry per document. Use a distinct, nonempty prefix for each document, and pass that document's same stable plugin list to both Markdown and the hook. The pinned `headingLinks.ts` adds `<prefix>--` to each projected slug; the pinned hook test checks `first--overview` and `second--overview` when the plugin list changes. For a two-document regression, render `# Overview` in both documents, assert that each outline fragment resolves to exactly one heading in its own document (`guide--overview` and `reference--overview`), and assert that neither ID appears in the other document.
- **06 — documented upstream limitations, not parity blockers:** Pass `isFinal: false` to the hook while Markdown has `isStreaming: true`. Matching finality aligns transforms, not the text being parsed: the hook passes the received string to `parseMarkdownAstInternal`, whereas `Markdown.tsx` parses the gradually revealed string after `trimStreamingArtifacts`. A link may be visible before its heading appears, or the partially revealed heading may have a different ID. Do not rely on fragment agreement until the document is complete. The hook also receives no `sources`, so `# Intro [ref]` can still disagree after completion: Markdown recognizes a known `ref` as a citation, which `markdownAstText` omits from the slug input, yielding `intro`. The hook treats `[ref]` as text, yielding `intro-ref`. This is not a reason to add a second slugger or a citation override to the hook.

## Blocked implementation

| Required file outside this assignment | Missing shared behavior |
| --- | --- |
| `src/markdown/parser.rs` | The renderer's private parser has no ordered plugin or finality input. Outline needs to consume the same parsed/transformed headings and label text, not parse the source a second way. |
| `src/markdown/mod.rs` | Markdown must expose a crate-internal heading projection for Outline and a shared plugin/options API for callers. |
| `src/markdown/component.rs` | Even plugin-free headings currently render without generated IDs. Markdown must use the shared projection when rendering, including namespaced IDs and matching parse finality. |

The queue's saved tip `f8e2af30` only changes Stack Toast suite selection. The earlier hook integration at `8d79019d` records the blocker without adding a hook. The saved Markdown work at `59bbee74` has a partial first-party plugin and streaming implementation, but no shared heading identity or heading-links plugin. The integrated Outline work at `971df8a0` provides managed fragment navigation and a separate DOM-based example, not the source-derived hook.

For closure-05, integrate the shared Markdown heading-links plugin (including prefix support), streaming finality/reveal, and canonical post-transform heading projection used by the renderer and source-derived hook, or authorize changes under `src/markdown/` to supply them. The active Rust renderer emits no generated heading IDs, so its existing tests cannot verify either the two-document fragment contract or the `intro`/`intro-ref` divergence. No hook, example, test, or closure-evidence placeholder was added.

## Verification pending after the dependency lands

- Pure/SSR regression tests: root depth and order, formatted labels, fenced and nested heading exclusion, duplicate IDs (including IDs consumed by nested headings with heading links enabled), matching rendered IDs in plugin-free and distinct-prefix documents, and finality changes. A hook regression should confirm reuse with the same source, finality, and plugin-list reference and recomputation when those inputs change.
- Browser regression for **useOutlineFromMarkdown — Docs Article**: Add section appends Markdown, adds a matching outline link, and activating it reaches the new heading in the article pane. Compare the rendered article/outline layout with the pinned template manually. No Rust build or browser was started.
