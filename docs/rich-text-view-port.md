# RichTextView port

`RichTextView` takes the JSON string from `JSON.stringify(editorState.toJSON())`,
not Markdown or HTML. Store that string in the application and pass an updated
`value` to replace the document. `error_fallback` is empty by default;
`on_parse_error` receives a content-free diagnostic after the render commits.
The caller owns persistence, fallback content, and error reporting. Recoverable
render errors from node renderers and mounted plugins replace the document with
the same fallback and report `InvalidDocument` without exposing the underlying
error or stored text. Correcting `value` retries the document. Plugins should
return Dioxus render errors rather than panic; this is not a Rust panic boundary.

## Extending the view

- Register custom `nodes` with matching serialized types and versions. The
  renderer can validate authoring fields through `RichTextNodeValue` and receives
  rendered children when the node has them. Built-in types cannot be overridden.
- Pass `markdown_extensions` for the plugins that authored the saved nodes. Each
  adapter matches a plugin name and API version. It should reparse the exact
  stored source and use the author's renderer only when the node identity and
  display match. The view never draws the stored `data` payload. Missing or
  incompatible extensions show literal source with their saved inline marks.
- Pass read-only Dioxus components as `plugins`; they mount after the document
  and its copy controls. `use_rich_text_view_namespace()` reads the namespace of
  the nearest view (default `astryx-view`) from a plugin or node component. This
  context does not expose editing commands.

## Source and scope

The Meta revision is `476a3153417dbf75c565f7df05b0784e94ddd59e`. The following
source blobs under `packages/richtext/src/` were checked against the pinned tree
by hashing the retrieved bytes as Git blobs:

| Source | Git blob |
| --- | --- |
| `RichTextView.tsx` | `c2299f10e41737b9b6d8d540f1336321fdf185bf` |
| `RichTextView.doc.mjs` | `6eaff13fa6acaee03706bf563b4ba01986747695` |
| `editorNodes.ts` | `218309f0f4e3dd303a0999c253c8f212e2a2c6e7` |
| `codeLanguages.ts` | `cb659d4228e3032cd342e919415eabb7850aa410` |
| `editorTheme.ts` | `1bbfc13668e7fb8cdc3669b1cff7783baa3be1c8` |
| `textSemantics.ts` | `691107bec0d3c0c90935b9f7fc7741597c2817d5` |
| `markdownExtensionNode.ts` | `6b3329dbdb8af54563c054a70ad26fb60dd2c5d3` |
| `linkUtils.ts` | `3c67f9585ce88c30750439110bec8657d959547a` |
| `RichTextEditor.test.tsx` | `2c96f7b699d72486d41ae41e627a2a46fefc4c58` |
| `__tests__/RichTextView.a11y.chromium.spec.ts` | `4c8288eacb0c91bf836860616cf5ae3e135e22d3` |
| `internal/CodeBlockHeaderPlugin.tsx` | `0c8a0820d81650f2471d4063df5a02e20f57a6b8` |
| `internal/CodeBlockHeaderPlugin.test.tsx` | `7e916e86ca3bedb95e05f459b7aaf02661f94731` |
| `internal/CodeSyntaxPlugin.tsx` | `742f69796a849f482592d5885f397814815af75c` |
| `internal/MarkdownExtensionsPlugin.tsx` | `9e795b801befff2644d644a9d7716b030403006b` |
| `internal/TableColumnFloorPlugin.tsx` | `9af5d61c93033d9aa5eb06e790e101a7ed47520e` |
| `markdownTaskList.ts` | `1beebd859cb05ce996ea4dafb4e0e8d27c9b855b` |
| Core `hooks/useClipboard.ts` | `de0b9d4c0cd8bde154ec28427fdbaad8deaf5eef` |
| Core `Icon/defaultIcons.tsx` | `8bd4b70b6a505e3ace376cce5db8adc17477364b` |
| Core `locales/en.json` | `ede562fbe4f7b1c84370724e108bd53a5c1e3cfa` |

The default registry and view remain separate under `src/rich_text/`, with no
changes to editor, toolbar, auto-link, Markdown, or CodeBlock ownership. The
renderer uses Dioxus text and attribute nodes, a bounded private JSON decoder,
and native document markup. It does not interpret stored styles as CSS or
plugin payloads as markup. Links follow the Lexical protocol allowlist and
relative-reference policy; blocked destinations become `about:blank`. Tables
use the existing scroll-region component. Compared with the pinned editor's
`TableColumnFloorPlugin`, the view applies the same bounded column floor to
first-row cells in top-level tables, estimating text lengths from the stored
nodes. Compared with `markdownTaskList.ts`, it reads both Lexical check-list
items and `astryxTask`/`astryxTaskChecked` node state in ordinary lists.

## Stored code

Top-level stored code blocks use the rich-text header pattern: a named language
and copy icon, or just an end-corner copy icon for an omitted, empty, or exactly
`plaintext` language. The wrapped code reserves space for the overlay. Controls
follow the document in DOM order and are outside the noneditable content. Copy
uses the decoded code leaves (including tabs and actual line breaks), not DOM
text, display-only final breaks, or the label. Successful writes transiently
switch to the check glyph and announce `Copied`; failed writes leave feedback
unchanged. The private browser bridge does not expose a shared clipboard API.
`code_languages` takes CodeBlock's `CodeLanguage` values. A stored fence word
matches an identifier exactly, the last matching value supplies the label, and
an unlisted word remains its own label. This does not change the stored word or
copy text. The standalone `rich_text_view` example includes both header
arrangements, an opted-in alias, a namespaced plugin, and invalid-state recovery.
The pinned docs list no named examples or templates.

## Verification only

- **RichTextView:02:** SSR assertions cover default document semantics, table
  floors, custom schema fields and marked children, matching Markdown adapters
  and literal source with omitted or incompatible adapters. A separate assertion
  covers language label precedence without changing the stored identifier.
  These checks do not compare pixels or verify read/edit syntax paint.
- **RichTextView:03:** SSR assertions check the default namespace and a
  caller-supplied namespace, and mount a decorator and a namespaced `HoverCard`
  after the document and copy controls. They do not exercise hover, keyboard,
  or assistive-technology behavior.
- **RichTextView:04:** SSR assertions cover atomic fallback and after-commit
  reporting for malformed JSON, unknown nodes, mismatched schemas, node renderer
  errors, and plugin render errors. They check recovery on value changes and an
  empty default fallback with the surrounding host intact.

`RichTextView-closure-02` only extends the preserved SSR suite. The coordinator
runs `rich_text_view`; no Cargo or browser run was performed for this assignment.

## Blocked parity

- **RichTextView:02 (syntax):** Shared syntax paint requires a reusable tokenizer
  entry point in `src/code_block/mod.rs`, backed by the private implementation
  in `src/code_block/tokenizer.rs` and `src/code_block/grammar.rs`. Those changes
  are outside `RichTextView-closure-02` and need coordinator approval. The public
  CodeBlock components render their own wrapper, layout and controls; replacing
  the stored-code DOM with one would change the established view behavior.
  `src/markdown/component.rs` would also need to accept the shared language list
  for Markdown fence parity. There is no Dioxus RichTextEditor in this checkout
  to verify the read/edit round trip against.
- **RichTextView:02 (Markdown):** The adapter accepts a caller's authoring parser
  and renderer. Direct reuse of the core Markdown extension registry and parser
  requires that API in `src/markdown/mod.rs` and `src/markdown/parser.rs`; neither
  currently exposes it.
- **RichTextView:02 (native versus Lexical):** Custom-node text measurement in
  table floors and Lexical's task checkbox overlay/association are not reproduced
  by the native adapter. RichTextView does not provide a Lexical composer runtime.
- **RichTextView:02 (visual reference):** A reproducible capture of the pinned
  React editor and view rendering the same saved state (including tables, rules,
  and an opted-in code language) is needed for a raster comparison against the
  Dioxus view. No RichTextView reference capture or raster test was preserved.
