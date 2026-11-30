# useOutlineFromMarkdown source audit

Compared the current Rust worktree and saved Markdown/Outline work against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Outline/useOutlineFromMarkdown.ts`, `Outline/useOutlineFromMarkdown.doc.mjs`, `Outline/parseOutlineFromMarkdown.ts` and its tests, `Markdown/headingProjection.ts`, `Markdown/plugins/headingLinks.ts`, and the CLI's `Outline/useOutlineFromMarkdownHookUsage.tsx` template.

## Verified by inspection

- **01–04:** The upstream hook memoizes by Markdown string, ordered plugin-list reference, and finality. Its pure counterpart, `parseOutlineFromMarkdown`, defaults to a final parse and consumes the renderer's shared heading projection. The projection returns only root headings, in source order, with plain-text labels and levels 1–6. Code fences don't enter the projection. Without the heading-links plugin only root headings consume generated IDs; with it, nested headings consume IDs in traversal order but still don't enter the outline.
- **05:** Use one `createMarkdownHeadingLinks` entry per document, with a distinct `headingIdPrefix`. Share each document's stable plugin list between Markdown and its outline. For example, two `Overview` headings in separate documents can use `guide--overview` and `reference--overview`.
- **06 — documented limitations, not parity blockers:** Pass `isFinal: false` while Markdown streams. Even with matching finality, reveal and unfinished syntax can temporarily leave an outline link without a target or with a different ID. The hook deliberately receives no citation sources: for `# Intro [ref]`, Markdown with a known `ref` source renders `intro`, while the hook returns `intro-ref`.

## Blocked implementation

| Required file outside this assignment | Missing shared behavior |
| --- | --- |
| `src/markdown/parser.rs` | The renderer's private parser has no ordered plugin or finality input. Outline needs to consume the same parsed/transformed headings and label text, not parse the source a second way. |
| `src/markdown/mod.rs` | Markdown must expose a crate-internal heading projection for Outline and a shared plugin/options API for callers. |
| `src/markdown/component.rs` | Even plugin-free headings currently render without generated IDs. Markdown must use the shared projection when rendering, including namespaced IDs and matching parse finality. |

The saved Markdown work at `59bbee74` has a partial first-party plugin and streaming implementation, but no shared heading identity or heading-links plugin. The integrated Outline work at `971df8a0` provides managed fragment navigation and a separate DOM-based example, not the source-derived hook. A second slugger, DOM fallback, or hand-assigned IDs would hide the renderer gap rather than port the hook. No hook, example, or test placeholder was added; the checklist remains open.

## Verification pending after the dependency lands

- Pure/SSR regression tests: root depth and order, formatted labels, fenced and nested heading exclusion, duplicate IDs (including IDs consumed by nested headings with heading links enabled), matching rendered IDs in plugin-free and distinct-prefix documents, and finality changes. A hook regression should confirm reuse with the same source, finality, and plugin-list reference and recomputation when those inputs change.
- Browser regression for **useOutlineFromMarkdown — Docs Article**: Add section appends Markdown, adds a matching outline link, and activating it reaches the new heading in the article pane. Compare the rendered article/outline layout with the pinned template manually. No Rust build or browser was started.
