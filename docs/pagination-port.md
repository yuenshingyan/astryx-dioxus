# Pagination

`Pagination` retains the existing controlled Pages and Compact API, including its
public props struct, exhaustive enum, text arrows, and clamped 1-based page.
`PaginationWithOptions` is additive so existing Rust props literals and matches
continue to work. Use `PaginationDisplay` and `PaginationSize` with the new API.

```rust
PaginationWithOptions {
    page: page(),
    total_items: 350,
    page_size: f64::from(page_size()),
    page_size_options: vec![10, 25, 50, 100],
    variant: PaginationDisplay::Count,
    on_page_size_change: move |size| page_size.set(size),
    on_change: move |next| page.set(next),
}
```

Place the landmark below the controlled content. Use `total_items` to derive the
page count; it wins over `total_pages` as documented, even though the pinned
implementation checks `totalPages` first. For cursor pagination, omit both totals
and use `has_more`. Count needs an item total; Pages, Compact and Dots need a page
total for their indicators; Input retains a disabled box without one. The
numbered page window retains the seven/eight-page threshold at the default
sibling count and scales with `sibling_count`. Numeric page size floors finite
values, with a minimum of one and a default of ten for absent/non-finite values.
Counts, selected sizes and normalized sizes use `u32` in the Rust API.

## Navigation and page-size changes

Set `get_page_href` to resolve `(page, normalized_page_size)` into a URL. The size
argument is `None` when neither size nor options is configured. Numbered and
arrow controls use shared Button links and select the explicit `render_link`
(upstream `as`), nearest LinkProvider, or native anchor. Dots, input and the size
selector are not links. Use `on_change` to update state or analytics, not to
navigate when the clicked link already navigates. If your dot or input change
handler navigates, leave `get_page_href` unset for those variants to keep the
arrows from navigating twice. In cursor mode map the prior and next page numbers
to the corresponding cursors.

A change in size calls `on_page_size_change` and then `on_change(1)`, including
when already on page one. Navigate for the new size **only** in
`on_page_size_change`, not in that following `on_change(1)`. If the page count
comes from an item total, the reset announcement uses the newly selected size.

## Page-change announcements (FR6)

Accepted control activations request a shared polite announcement after
`on_change`, e.g. “Page 8 of 12” or “Page 8” with no known total. Initial render,
caller-only updates, and unavailable activations do not announce. A current-page
button is a no-op; a current-page link still runs its local activation callback.
`change_action`, when supplied, runs after the change; outstanding actions show
an indeterminate spinner and set `aria-busy` without disabling navigation. The
caller publishes page and size changes synchronously, including while work is
pending.

## Pinned comparison and examples

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/core/src/Pagination/Pagination.tsx` (`920b321974ad9ac6c96afc57461a5ff9279ed7fe`)
  and `Pagination.doc.mjs` (`11ea9e40c7d3915c73122cd5b6e2be0e05bb5051`).
- `PaginationDotsCarousel.tsx` (`bf09b749e0f43b5fea34e64bc90c4351ef8be624`),
  `PaginationPageSize.tsx` (`d15a5e9c00c3f7d5f58997ce0fa703faa1b366c2`),
  `PaginationVariants.tsx` (`29909da985f380d1cdbeeb72cf3ac2ea6a1b2501`), and
  `PaginationWithTable.tsx` (`54c1df73936c3ee6fc5cf0df663e1735dcbcebcc`)
  in `packages/cli/assets/templates/blocks/components/Pagination/`.

All four patterns are in `examples/showcase/pagination.rs`: review-card carousel,
transactions with a native size selector, independent variants (also Input and
None), and a sliced people table using Count/Small. The transactions template has
a four-row fixture and a simulated total of 350; the separate people example
actually slices its rows. The examples use offline assets and children-mode Table.

## Verification only

- Pagination:01–08: `tests/pagination.rs` adds rendering checks for displays,
  totals, sizing, labels, step targets, provider selection, and rejected URLs.
  Actual link activation (including modified clicks), callback order, and lack
  of double navigation still need browser verification.
- Pagination:09–13: `tests/pagination.browser.mjs` exercises the showcase
  landmark, dot keyboard navigation, the size reset and its updated announcement,
  page entry, cursor bounds, and client-side table slicing. Run it against the
  coordinator’s showcase via `SHOWCASE_URL`. Pending-action timing,
  assistive-technology output (FR6), RTL and focus behavior, and published visual
  comparison of the four templates (including responsive, disabled and
  forced-color states) remain open. The Cargo and browser suites were not run
  in this assignment.

## Blocked

- Pagination:07: Pagination rejects unsafe URLs through the shared filter, but
  `src/button/button.rs` independently rejects allowed custom schemes such as
  `app:results`. Full acceptance under the shared Link destination rule needs a
  change to that out-of-scope Button file; ordinary relative and HTTP(S)
  destinations still use Button links.

## Known port differences

- Modified clicks leave local state alone. Custom renderers that independently
  open other browsing contexts must manage callback forwarding. Replacing an
  anchor with a disabled Button does not preserve focus across the swap.
- The page box uses a native text entry with an integer keyboard hint. It commits
  on Enter or blur, clamps valid integers, and discards malformed drafts instead
  of preserving them with upstream NumberInput’s inline error tooltip.
- React’s `useOptimistic` transition is not reproduced: the caller updates `page`
  immediately for successive activations to advance from the new page. The
  scoped async loading indicator tracks all supplied actions; it does not own or
  fetch the paginated content.
