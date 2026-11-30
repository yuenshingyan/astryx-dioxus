# `useTableRowStatus` port

Baseline: [upstream hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/rowStatus/useTableRowStatus.tsx), [public docs](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/useTableRowStatus.doc.mjs), and [TableRowStatusTable](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Table/TableRowStatusTable.tsx).

## Implemented

- **01–05:** The required Rust callback receives the `TableDataRow` before Table decorates its cells and returns a semantic outcome, a custom marker, or `None`. The enum makes mixed branches unrepresentable. Status uses the shared `Icon` path; paint-only custom markers keep the 8px dot or the explicit shared glyph. The color type documents the ten named choices and accepts raw CSS through `Css`.
- **06:** A required label names the image; a pointer tooltip supplements that name on a separate neutral anchor. Whitespace-only labels leave an empty cell. The 28px gutter prepends its clipped, localized header (`@astryx.table.rowStatus.columnHeader`, English fallback `Row status`) to the supplied data-mode `TableRow` header.
- **07:** A stable `Rc` callback (for example, from `use_hook`) keeps the plugin identity stable without caching row results. `Table.row_status` follows the existing `Table.row_index` integration instead of changing the shape of `TablePlugins` or introducing a Table transform API.
- The Table showcase includes **useTableRowStatus - Semantic and Custom Markers** with the six upstream jobs, plus a short example covering a raw CSS glyph, a semantic-named dot, and an empty cell.

## Verification only (not run)

- `tests/use_table_row_status.rs`: SSR names and markup, localized header lookup and English fallback, three semantic outcomes, all named glyphs, released warning paint for yellow/orange custom icons, raw CSS markers, empty cells, group-header spanning, row-index composition, and stable callback identity.
- `tests/use_table_row_status.browser.mjs`: rendered gutter and dot dimensions, distinct glyphs, CSS token resolution and raw paint inheritance, AX header and image names, and real pointer hover/dismissal of the supplemental tooltip.
- Manual comparison against the original in light/dark themes and forced colors, cross-engine tooltip behavior, and VoiceOver table navigation remain open. The coordinator runs the tests and regenerates `assets/astryx.css`.

## Blocked shared dependencies

- **02 and 05, theme-supplied artwork:** The existing `Icon` resolves built-ins and global overrides, but the active-theme glyph registry has not landed. The saved Icon work (`222bc1c`) needs integration in `src/icon/global_icon_registry.rs`, `src/icon/icon.rs`, `src/theme/component.rs`, and `src/theme/mod.rs`. Row status uses the shared path rather than creating its own registry.
- **04, exact released palette:** `assets/styles/theme/tokens.css` lacks the named icon palette variables. Until they land, dots use shared theme text/accent fallbacks and named custom icons use the existing `Icon` color mapping and its fallbacks. Tests can supply the intended variables to check the mapping, not claim shipped palette parity.
