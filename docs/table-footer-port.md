# TableFooter checkpoint

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/{TableFooter.tsx,TableFooter.doc.mjs,BaseTable.tsx,Table.doc.mjs}`, `docs/specs/components/Table/TableFooter.spec.md`, and the CLI template metadata.

## Verification only

- **TableFooter:01.** `src/table/table_footer.rs` already renders one native `tfoot` with the `astryx-table-footer` target, without independent variants, default styles, or extra ARIA roles. Callers supply summary or totals rows. CSS classes and inline declarations are the Rust counterparts to `xstyle`; the existing `class` and `style` props reach the footer.
- **TableFooter:02.** `src/table/component.rs` already accepts an explicit footer in children mode. `src/table/data.rs` renders the supplied header (when present) and generates a body around the data rows, with no generated footer. Put rows inside `TableHeader`, `TableBody`, or `TableFooter`, not directly under the table: an HTML parser would insert an implied `tbody` around bare rows and could mismatch the client tree on hydration.
- **TableFooter:03.** The pinned API has no named inline examples; the CLI tree has no TableFooter template, and Table template metadata does not reference it. No new showcase is needed. The existing native Project hours table shows a totals row, and the request-recovery products table exercises data mode.

## Blocked

- **TableFooter:01, caller style composition.** Combining the `style` prop with a forwarded Dioxus CSS declaration (such as `background_color`) can emit duplicate `style` attributes in SSR, so the HTML parser discards one. Preserving both, as `TableHeader` does, requires changing `src/table/table_footer.rs`, which is outside the assigned paths.

## Checks

The original standalone checkpoint passed five Rust checks and Chrome checks for native row order and the accessible summary row header. Those results predate this follow-up. The updated SSR tests check the footer inside a children-mode `Table`, root attribute forwarding, and header/body markup without a generated footer in data mode. The browser script checks direct row section parenting, native footer layout and row order, the accessible summary row header, and absence of a footer in the data-mode DOM.

The coordinator still needs to run `cargo test --locked --test table_footer` and `node tests/table_footer.browser.mjs` against the showcase. The browser test exercises client rendering, not SSR hydration. Hydration, published visual comparison, and manual screen-reader verification remain open. The migration checklist remains open.
