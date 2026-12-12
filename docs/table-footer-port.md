# TableFooter checkpoint

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/{TableFooter.tsx,TableFooter.doc.mjs,BaseTable.tsx,Table.doc.mjs}`, `docs/specs/components/Table/TableFooter.spec.md`, and the CLI template metadata.

## Assigned requirements

- **TableFooter:01.** The pinned footer has no independent variants or default styles. The Rust component renders one native `tfoot` with the `astryx-table-footer` target and no explicit role. Callers supply summary or totals rows. CSS classes and inline declarations are the Rust counterparts to `xstyle`; the footer now combines them with forwarded classes and declarations on the same element, so the HTML parser does not discard a duplicate `style` attribute.
- **TableFooter:02.** Children mode accepts an explicit footer. Data mode renders a header when supplied or generated from columns, and wraps data rows in a body; it ignores children, including a supplied footer. Put rows inside `TableHeader`, `TableBody`, or `TableFooter`, not directly under the table: an HTML parser would insert an implied `tbody` around bare rows and could mismatch the client tree on hydration.
- **TableFooter:03.** At the pin, `TableFooter.doc.mjs` declares Table ownership and no named inline examples. The non-truncated pinned Git tree has no TableFooter path under the CLI templates, and none of the 795 CLI template `.doc.mjs` files references `TableFooter`. The existing Project hours Table shows a totals row; the request-recovery products Table exercises data mode. Neither is a standalone TableFooter template.

## Checks

The saved `f8e2af30` change is for the Stack Toast verifier, not TableFooter. The earlier TableFooter composition checkpoint (`d98436d5`) is already in the current history.

The coordinator runs `cargo test --locked --test table_footer` and `node tests/table_footer.browser.mjs` against the showcase. SSR assertions cover native markup, composed root classes and styles, and header/body-only data output even with footer children. The browser assertions cover direct row parents, section layout and order, and the Total row header in the accessibility tree. These checks do not exercise live hydration, compare captured visuals, or verify spoken output. The migration checklist remains open.
