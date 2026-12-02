# TableBody checkpoint

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/{TableBody.tsx,TableBody.doc.mjs,BaseTable.tsx,Table.doc.mjs}` and `docs/specs/components/Table/TableBody.spec.md`.

## TableBody-closure-01

- **TableBody:01.** `src/table/table_body.rs` renders a native `tbody` with the `astryx-table-body` target and no independent variants, default styles, or roles. The caller supplies it in children mode; `src/table/data.rs` builds it around generated rows in data mode. CSS classes and inline declarations are the port's counterparts to `xstyle`. The saved implementation could emit duplicate `style` attributes when the caller combined the `style` prop with a forwarded CSS property. The body now composes those declarations in order on one attribute so the HTML parser retains both.
- **TableBody:02.** Both modes emit the section explicitly rather than relying on the HTML parser to insert it around bare rows. Table owns appearance: the port uses ancestor-scoped Table selectors to style rows and cells through the body without new body styles.
- **TableBody:03.** The pinned API and CLI template tree have no named TableBody examples. The browser check reuses the local compact grid (children mode) and request-recovery products table (data mode). The existing native Project hours example now supplies both an inline declaration and a CSS property on the body; no standalone example was added.

## Checks

The `table_body` Rust suite checks ordered rows in an explicit body in both modes, sibling sections, caller attributes, and the unstyled default. `caller_styles_compose_on_one_native_body` asserts one class attribute and one style attribute containing the caller's declarations in cascade order. The `table_body` browser suite checks both caller declarations, native section order, direct row parents, Table-owned cell padding, and accessible row headers. Execution of both suites is deferred to the coordinator. These checks cover SSR markup and client rendering, not an SSR hydration run, pinned visual parity, or manual assistive-technology verification. Parent Table closure remains separate.
