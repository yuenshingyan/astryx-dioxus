# TableBody checkpoint

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `packages/core/src/Table/{TableBody.tsx,TableBody.doc.mjs,BaseTable.tsx,Table.doc.mjs}` and `docs/specs/components/Table/TableBody.spec.md`.

## Verification only

- **TableBody:01–02.** `src/table/table_body.rs` already renders a native `tbody` with the `astryx-table-body` target and no independent variants, styles, or roles. The caller supplies it in children mode; `src/table/data.rs` builds it around the generated rows in data mode. Either route renders the section explicitly instead of depending on the HTML parser to insert it around bare rows. Table owns appearance: the port uses ancestor-scoped Table selectors to style rows and cells through the body, rather than defining body variants.
- **TableBody:03.** The pinned API and template tree have no named TableBody examples. The existing Table family examples cover composition; the focused browser check reuses the compact grid (children mode) and request-recovery products table (data mode), alongside the native Project hours showcase. No new showcase is needed for this assignment.

## Blocked

- **TableBody:01, caller style composition.** CSS classes and inline declarations are the port's counterparts to `xstyle`. Basic `class` and `style` props already target the `tbody`, but combining the `style` prop with a forwarded Dioxus CSS property (e.g. `background_color`) emits two `style` attributes in SSR. The HTML parser drops the second instead of applying the forwarded declaration. Preserving both requires changing `src/table/table_body.rs`, which is outside the assigned paths.

## Checks

The added SSR assertion compares explicit body nesting and row order in both Table modes; existing assertions cover sibling sections, caller attributes, and absence of default styles and roles. The browser test checks native section order, direct row parenting, Table-owned cell padding, and accessible row headers. The coordinator still needs to run `cargo test --locked --test table_body` and `node tests/table_body.browser.mjs` against the showcase. The browser test exercises client rendering, not SSR hydration. Hydration, published visual comparison, and manual assistive-technology checks remain open, as does the checklist.
