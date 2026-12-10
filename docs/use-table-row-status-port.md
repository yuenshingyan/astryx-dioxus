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

## Closure assignment `useTableRowStatus-closure-01`

Reviewed the pinned hook and public docs at `476a3153417dbf75c565f7df05b0784e94ddd59e`, the current implementation, `docs/queue-recovery.md`, and saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That saved result changes only the Stack Toast verification target, not row status; no recovery patch was replayed.

Production code is unchanged. Added `tests/use_table_row_status_closure.rs`:

- `required_getter_receives_the_undecorated_item_and_none_leaves_an_empty_cell` records the callback item ID/cell count, checks the empty leading cell, and preserves both caller cells.
- `every_named_paint_is_a_dot_without_icon_and_keeps_released_icon_mapping` covers all ten named paints in both branches, checks no SVG for dots, compares explicit clock SVG output with shared `Icon`, and asserts each released icon paint mapping (including orange/yellow to warning).
- `arbitrary_css_paint_is_not_restricted_to_named_choices` checks named CSS, hex, RGB, and CSS-variable values as dot backgrounds and inherited icon paint.

Existing `use_table_row_status` Rust/browser suites remain executable declarations for coordinator verification, including semantic names/tones, distinct glyphs, the empty cell, and measured 8×8 dot bounds. Cargo and browser execution are deliberately deferred. These are contract/geometry checks, not pinned visual comparisons; no screenshot, manual-device, or spoken-output parity is claimed. Active-theme artwork remains blocked as below. Shipped palette parity additionally needs the shared tokens and reproducible pinned reference captures plus an executable output comparison; none is supplied by this assignment.

## Closure assignment `useTableRowStatus-closure-05`

Reviewed `AGENTS.md`, these port notes, `docs/queue-recovery.md`, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification only), and
the pinned hook/public docs at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
No recovery patch was replayed and production code is unchanged.

- **05:** Extended `uses_all_shared_icon_names_and_resolves_custom_colors_as_paint_only`
  to compare the rendered SVG of each of the 29 explicit names with the shared `Icon`
  rendered for that same name, and assert its caller label and tooltip. This checks
  delegation to the intended glyph rather than merely checking for any SVG.
- **06:** Existing `names_the_header_and_image_and_preserves_the_empty_column_cells`
  asserts the localized header key's French translation, English fallback, clipped
  header markup, semantic role-img names, and tooltip content. The existing
  `use_table_row_status` browser suite checks header clipping/width, AX header and image
  names, absence of a redundant image description, and actual pointer tooltip
  opening/content/dismissal. Custom dot/icon label assertions now supplement these.
- **07:** Added `use_hook_memoized_getter_preserves_plugin_identity_across_renders`
  to exercise the documented Rust equivalent of `useCallback`. Existing
  `callback_allocation_is_the_plugins_stable_identity` also asserts replacement
  of the callback changes identity. Added
  `identical_paint_keeps_caller_labels_and_blank_labels_do_not_render_markers`
  to verify different caller names survive identical blue paint in both custom
  branches, while empty/whitespace labels render neither image, glyph/dot, nor tooltip.

Validation: focused `rustfmt --edition 2024 --check`, `node --check` on the existing
browser suite, and `git diff --check` passed. Cargo and browser execution are deferred
by assignment to the coordinator. These assertions compare contracts and shared SVG
output, not pinned screenshot appearance; no manual device or spoken-output checks
are claimed. The shared appearance limitations below remain outside this assignment.

## Blocked shared dependencies

- **02 and 05, theme-supplied artwork:** The existing `Icon` resolves built-ins and global overrides, but the active-theme glyph registry has not landed. The saved Icon work (`222bc1c`) needs integration in `src/icon/global_icon_registry.rs`, `src/icon/icon.rs`, `src/theme/component.rs`, and `src/theme/mod.rs`. Row status uses the shared path rather than creating its own registry.
- **04, exact released palette:** `assets/styles/theme/tokens.css` lacks the named icon palette variables. Until they land, dots use shared theme text/accent fallbacks and named custom icons use the existing `Icon` color mapping and its fallbacks. Tests can supply the intended variables to check the mapping, not claim shipped palette parity.
