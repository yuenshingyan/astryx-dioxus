# RichTextView port

`RichTextView` takes the JSON string from `JSON.stringify(editorState.toJSON())`,
not Markdown or HTML. Store that string in the application and pass an updated
`value` to replace the document. `error_fallback` is empty by default;
`on_parse_error` receives a content-free diagnostic after the render commits.
The caller owns persistence, fallback content, and error reporting.

## Source and scope

The Meta revision is `476a3153417dbf75c565f7df05b0784e94ddd59e`. The following
source blobs under `packages/richtext/src/` were checked against the pinned tree
by hashing the retrieved bytes as Git blobs:

| Source | Git blob |
| --- | --- |
| `RichTextView.tsx` | `c2299f10e41737b9b6d8d540f1336321fdf185bf` |
| `RichTextView.doc.mjs` | `6eaff13fa6acaee03706bf563b4ba01986747695` |
| `editorNodes.ts` | `218309f0f4e3dd303a0999c253c8f212e2a2c6e7` |
| `editorTheme.ts` | `1bbfc13668e7fb8cdc3669b1cff7783baa3be1c8` |
| `textSemantics.ts` | `691107bec0d3c0c90935b9f7fc7741597c2817d5` |
| `markdownExtensionNode.ts` | `6b3329dbdb8af54563c054a70ad26fb60dd2c5d3` |
| `linkUtils.ts` | `3c67f9585ce88c30750439110bec8657d959547a` |
| `RichTextEditor.test.tsx` | `2c96f7b699d72486d41ae41e627a2a46fefc4c58` |
| `__tests__/RichTextView.a11y.chromium.spec.ts` | `4c8288eacb0c91bf836860616cf5ae3e135e22d3` |

The default registry and view remain separate under `src/rich_text/`, with no
changes to editor, toolbar, auto-link, Markdown, or CodeBlock ownership. The
renderer uses Dioxus text and attribute nodes, a bounded private JSON decoder,
and native document markup. It does not interpret stored styles as CSS or
plugin payloads as markup. Links follow the Lexical protocol allowlist and
relative-reference policy; blocked destinations become `about:blank`. Tables
use the existing scroll-region component.

This is the default-node, read-only slice, not a Lexical runtime port. Custom
node registration, composer plugins/namespace, matching Markdown extension
execution, code-language highlighting, and upstream code-copy controls are
outside this slice. A stored Markdown extension node shows its literal source.
The standalone `rich_text_view` example exercises stored content and error
recovery. No upstream named pattern is listed for this view. Focused native
verification (`cargo test --locked --offline --test rich_text_view --example
rich_text_view`) passed all four tests and compiled the example. The tests cover
semantic node output, text and URL handling, atomic fallback, after-commit error
reporting, and recovery. Browser visual, keyboard, and assistive-technology
comparisons and the full CI matrix remain unrun; the checklist parent stays open.
