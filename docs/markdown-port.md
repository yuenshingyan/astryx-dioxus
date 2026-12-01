# Markdown port

This is a partial port of Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e). Source files were verified by hashing their Git blob bytes against `/tmp/astryx-next/tree.json` (tree not truncated):

| Source | Git blob |
| --- | --- |
| `packages/core/src/Markdown/Markdown.tsx` | `e8edcfb696c2c489b60aeeddb21209c609125730` |
| `packages/core/src/Markdown/Markdown.doc.mjs` | `4276da428b6478748c9480a962e2ad4b82e1ad86` |
| `packages/core/src/Markdown/index.ts` | `b8256a6d0c2dee3a2470a441c45537e41daf033d` |
| `packages/core/src/Markdown/parser.ts` | `3d11657279d40a7f9a2c30b1d0efd7d07c49671d` |
| `packages/core/src/Markdown/characterReferences.ts` | `a1cab412d186d779f865d15818bde6a27ba51dcf` |
| `packages/core/src/Markdown/url.ts` | `80e0630dd91a37236c332db775b6c26947169316` |
| `packages/core/src/Markdown/blockDirection.ts` | `28102071e1678064183a0d93e8de253692397495` |
| `docs/specs/components/Markdown/Markdown.spec.md` | `6df88b913fc775fa695163a683baac900a591039` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownShowcase.tsx` | `fb45b6846e1ff1d858c15d94d0421f3827b9548d` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownCompactAIResponse.tsx` | `f3d28af063fb7ccf38ee5ff4666cdf9939df7c7c` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownCitedContent.tsx` | `4fe4c230cf335a4037fa91853529520f4fa633f2` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownDataTable.tsx` | `166dcd9afb68125ff269a7d543ff25f4b000d0df` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownRichContent.tsx` | `ca8770323b997ac0457457f158268472bab65f81` |
| `packages/cli/assets/templates/blocks/components/Markdown/MarkdownRichContent.doc.mjs` | `8e69539c030b6f9a632410cfe436b7cae19c9bb6` |

## Implemented subset

`src/markdown/` owns parsing, character references, Markdown's additional URL check, and rendering. The required `source: String` prop carries upstream's string children; Dioxus reserves `children` for rendered elements. The default block root has `role="document"`; inline display uses a `span` and parses phrasing only. The component exposes default/compact spacing, heading offset (clamped at h6), and a width-limited prose column. It renders ATX headings, paragraphs, marked blockquotes, thematic breaks, fenced code, ordinary ordered/unordered lists with indented nesting, and read-only task items. Inline syntax includes emphasis/strong (including triple delimiters), strikethrough, backtick spans, explicit inline links and images, escapes, character references, and hard breaks. Code stays literal and goes through the existing Code or CodeBlock primitive. `examples/markdown_patterns.rs` uses the five pinned template inputs above plus the inline display, autolink, and math documentation examples, without changing the existing showcase.

Markdown source never becomes raw HTML. Destinations are decoded, inspected/normalized by the existing navigation policy, and additionally rejected for every `data:` scheme. Refused markup is rendered as literal text. The LinkProvider is used only for accepted internal links; lowercase HTTP(S) links use native new-tab anchors with `noopener noreferrer`, as in the pin. An optional Rust callback returns `false` to cancel. Task rows reuse CheckboxList and CheckboxListItem for simple all-task lists and preserve read-only controls in mixed lists. Flow list rows use native `li` rather than putting nested blocks into ListItem's phrasing-only label slot.

## Data tables and examples

Block mode recognizes pipe tables with matching header and delimiter columns, optional outer pipes, and start/center/end markers. Rows use the header's column count: short rows get empty cells, and excess cells are ignored. Following GFM, a plain line can contribute a one-cell row until a blank line or recognized block start. An escaped pipe stays in its cell, including inside inline code; outside tables, code retains the authored backslash. Cells use the same inline renderer and destination checks as prose.

Markdown composes the existing Table in children mode with native column headers. Its grid styling preserves intrinsic token widths, uses content-derived `ch` floors inside the cell padding, and wraps headers instead of truncating. The Markdown block does not own overflow, a name, or a focus stop; it delegates those to Table's existing named viewport and overflow-dependent focus handling.

Data Table uses the pinned four-column framework comparison at a maximum width of 450px. Rich Content retains the pinned heading, prose, list, TypeScript fence, and task items. The Rich Content catalog description mentions a table and quote, but neither is in the template source.

## Citations, opt-in syntax, and renderers

`Markdown.sources` maps citation IDs to `CitationSource`. Both marker forms resolve to the same source and first-appearance number, including in tables and nested blocks. A bracket marker followed by a link destination is not a citation; code, math, link labels, and image alternatives don't resolve citations. The default `CitationVariant::Label` uses the existing Citation chip. `CitationVariant::Number` uses its superscript variant. Citation metadata URLs pass through the Markdown URL policy before being handed to either renderer.

`MarkdownAutolink::Gfm` is opt-in. The pinned parser recognizes HTTP(S), `www.`, bare email, and angle forms, stripping sentence punctuation and surplus closing parentheses from bare URLs. The Rust port parses explicit angle forms and scans parsed prose for bare links without traversing code, links, image alternatives, math, citations, or refused explicit destinations. Link renderer callbacks see only accepted destinations and replace the default link-click path.

`MarkdownComponents` exposes render callbacks for the pinned parts. Return a Dioxus child component from a callback when hooks are needed. The math callback alone enables dollar syntax and receives inert expression text with an inline/block display enum. The example uses accessible native MathML for the two pinned expressions instead of adding a typesetting dependency. Renderer authors own output semantics and must not inject untrusted HTML. `decode_markdown_character_references` is a standalone text helper; protect escaped references and code before calling it.

## Verification

The earlier focused Markdown SSR covers native table structure, one scroll owner in markup, alignments, ragged rows, escaped pipes, and safe inline rendering. This follow-up compared the behavior and example inputs against the pinned `Markdown.tsx`, `parser.ts`, `Markdown.doc.mjs`, `characterReferences.ts`, and `MarkdownCitedContent.tsx`. It ran rustfmt and checked whitespace, but no Cargo builds, runtime tests, or browsers. The new examples and rendering paths are not yet verified on web or SSR. Existing rendering modes, heading offset/width, and the Compact AI Response, Data Table, Rich Content, and Showcase templates were left intact rather than reimplemented.

## Remaining Markdown checklist work

- **03:** Incremental parsing and reduced-motion-aware chunk fade-in.
- **07:** CommonMark emphasis/strong delimiter-run edge cases (the current parser only matches runs up to three) and complete literal preservation past the 100-level limit. Other grammar limitations include reference definitions and lazy container continuations.
- **08:** Override source-line metadata and heading IDs still depend on the unported source-line/heading identity infrastructure.
- **09–10, 13:** Ordered bounded syntax plugins, immutable typed AST transforms, typed extension renderers, protected regex prose replacement, and declined/failed/suspended claimed-fence fallback. No regex dependency is declared; adding one would require approval. Custom math output already receives inert input.
- **11:** Imported/custom language descriptor precedence, including diff-underlying descriptors, and read/edit language consistency. Built-in diff fence selection was already present.
- **14–15:** First-party soft breaks; inclusive block source stamps and settled UTF-16 source decorations; native typed frontmatter with unfinished-stream withholding; synchronous Remark adapter with unsupported-work reporting and last-valid-tree recovery.
- **16:** Client-free public parser/plugin entry points and the function-valued plugin boundary. The standalone character-reference helper is implemented; Rust does not have React Server Component serialization.
- **17–18:** Shared heading IDs and Outline namespace, heading-link copy/reveal/confirmation behavior, public typed math parse options and AST unions, and typed math incremental state.
- **21–29:** Linkable headings, soft breaks, source lines, protected text transforms, semantic fences, source decorations, frontmatter, Remark adapter, and prose-only entity-link examples depend on the missing features above.
- **01–02, 04–06, 08, 12, 19–20, 30–35:** Runtime verification remains, including callback cancellation/replacement, URL refusal, narrow widths, keyboard behavior, accessibility, and visual comparisons. No checklist boxes are closed by this follow-up.
