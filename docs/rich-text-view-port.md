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
| `internal/CodeBlockHeaderPlugin.tsx` | `0c8a0820d81650f2471d4063df5a02e20f57a6b8` |
| `internal/CodeBlockHeaderPlugin.test.tsx` | `7e916e86ca3bedb95e05f459b7aaf02661f94731` |
| `internal/CodeSyntaxPlugin.tsx` | `742f69796a849f482592d5885f397814815af75c` |
| Core `hooks/useClipboard.ts` | `de0b9d4c0cd8bde154ec28427fdbaad8deaf5eef` |
| Core `Icon/defaultIcons.tsx` | `8bd4b70b6a505e3ace376cce5db8adc17477364b` |
| Core `locales/en.json` | `ede562fbe4f7b1c84370724e108bd53a5c1e3cfa` |

The default registry and view remain separate under `src/rich_text/`, with no
changes to editor, toolbar, auto-link, Markdown, or CodeBlock ownership. The
renderer uses Dioxus text and attribute nodes, a bounded private JSON decoder,
and native document markup. It does not interpret stored styles as CSS or
plugin payloads as markup. Links follow the Lexical protocol allowlist and
relative-reference policy; blocked destinations become `about:blank`. Tables
use the existing scroll-region component.

## Stored code

Top-level stored code blocks use the rich-text header pattern: a named language
and copy icon, or just an end-corner copy icon for an omitted, empty, or exactly
`plaintext` language. The wrapped code reserves space for the overlay. Controls
follow the document in DOM order and are outside the noneditable content. Copy
uses the decoded code leaves (including tabs and actual line breaks), not DOM
text, display-only final breaks, or the label. Successful writes transiently
switch to the check glyph and announce `Copied`; failed writes leave feedback
unchanged. The private browser bridge does not expose a shared clipboard API.
The standalone `rich_text_view` example includes both header arrangements and
invalid-state recovery. No upstream named pattern is listed for this view.

## Remaining gates

This is a default-node slice, not a Lexical runtime port. Shared code-language
registry/labels and syntax paint, exact table/task behavior parity with the
editor, custom node registration, composer plugins and namespace, and matching
Markdown extension execution remain open. Stored Markdown extension nodes
still show literal source. The view already validates and reports malformed
and foreign stored trees and recovers on value change; the upstream composer
and extension render-error path is not available in this slice.

Focused native coverage includes document semantics, header output/order and
language cases, text and URL handling, atomic fallback, after-commit error
reporting, and recovery. Browser verification remains open for copy activation
and permission fallback, exact clipboard bytes, resize/RTL geometry, visual
parity, keyboard focus, and screen-reader announcements. The integrator owns
web builds; the full CI matrix and checklist parent remain open.
