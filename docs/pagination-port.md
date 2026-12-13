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

## Pagination-closure-01 behavioral evidence

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, and the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before extending coverage. That commit's
own diff concerns the Stack Toast verifier, not Pagination; its saved Pagination
implementation already contains the assigned behaviors. Re-downloaded the pinned
`Pagination.tsx` and English documentation and verified their Git blob hashes
against the references above. No production Pagination or CSS changes were needed.

Declared executable suites (execution deferred to the coordinator):

- Existing `pagination` Rust integration suite: default numbered/ellipsis window,
  default medium size, items-first count, nonfinite/negative/zero/fractional sizes,
  cursor `has_more` bounds, editable box attributes, arbitrary selector options,
  and disabled controls.
- New `pagination_closure` Rust integration suite:
  `six_displays_preserve_their_contract_at_both_sizes_and_disabled_states` checks
  all six displays across Small/Medium and enabled/disabled, exact readouts,
  radio counts/selection, editable values, selector options and attributes;
  `controlled_page_clamps_to_one_and_items_override_even_a_zero_page_total`
  checks lower-bound normalization, items precedence and omitted selector;
  `nonfinite_and_subunit_page_sizes_keep_a_positive_page_count` checks negative
  infinity, NaN, positive infinity, subunit and fractional normalization.
- Existing `pagination` browser suite: editable input commits/clamps, dot
  selection, count/compact transitions, size reset and unknown-total navigation.
- New `pagination_closure` browser suite: a caller initially declines page
  requests (the count stays unchanged while callbacks repeat), then accepts
  updates; exact callback traces prove size-before-page ordering, resetting to
  one from another page and while already on one. Its fixture uses arbitrary
  options 3/17/41. All six disabled displays are activated programmatically and
  must emit neither page nor size callbacks.

The additional fixture lives in `examples/showcase/pagination.rs`. These are
behavioral assertions, not a screenshot comparison or a visual-parity claim.
`node --check tests/pagination_closure.browser.mjs`, standalone rustfmt and
`git diff --check` passed locally. Cargo and browser execution were intentionally
not run, per the assignment; the coordinator must run the declared suites.

Pinned appearance remains BLOCKED: this worktree has no reproducible pinned
React reference capture fixture/artifacts for the six displays in both sizes and
enabled/disabled states. Those references and an executable output-image
comparison against the same viewport/theme/font configuration are prerequisites
to claiming visual parity. DOM/state assertions here do not close that gap.
No manual device or spoken-output checks are claimed. Parent closure remains
with the coordinator.

## Pagination-closure-01 integration repair

The coordinator's check at `c4f651c10115de8b0af2b8c8c91b3187caa98237`
passed all 11 `pagination` and three `pagination_closure` Rust tests and the
existing `pagination` browser suite. The new browser suite failed during its
first readiness poll: the fixture root had not mounted, so calling
`querySelector` on it threw before polling could continue. The scoped repair
makes the root lookup optional as well as the navigation lookup; it does not
change production behavior or weaken the ready-content condition.

Local verification: `node --check tests/pagination_closure.browser.mjs`,
`git diff --check`, and a Node VM check evaluating the actual suite's readiness
expression against absent-root, absent-nav, pending-content and ready-content
fixtures passed. The first three cases keep polling; only `31–40 of 95` is ready.
No Cargo or Chrome was run locally. The repaired browser suite still requires
coordinator execution. The pinned-appearance prerequisite above remains open.

## Pagination-closure-01 selector assertion repair

The coordinator's check at `8837bb23ac9431c8b0b9fd5e0273ea536271f133`
passed both focused Rust suites and the existing browser suite. The closure
browser then failed because its options assertion omitted the native Selector's
intentional disabled placeholder. The fixture starts at size 10, outside the
configured 3/17/41 choices; the placeholder has empty value and displays 10.
The repaired assertion compares all four options' value, text, disabled and
selected properties: only the placeholder is disabled/selected, and the three
configured sizes remain enabled. No production code changed.

Local `node --check tests/pagination_closure.browser.mjs` and `git diff --check`
passed. A Node VM check of the actual option assertion accepted the expected
placeholder plus choices and rejected a missing placeholder, an enabled
placeholder, and an extra choice. Cargo and Chrome were not run; coordinator
execution of the repaired suite remains required. Pinned visual comparison
remains blocked on the reference prerequisites described above.

## Pagination-closure-09 evidence (agent-06)

Reviewed the recovery notes and saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (its own diff is unrelated Stack
Toast verifier work). Downloaded the five pinned Pagination component/doc/template
sources from `meta/astryx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`;
`git hash-object` matched all five blob IDs listed above. The requested behavior
already exists in `src/pagination/with_options.rs`; no production or CSS change
was necessary.

Extended executable suites (execution deferred to the coordinator):

- `pagination_closure` Rust: added
  `default_landmark_is_pagination_and_idle_has_no_transition_indicator`, asserting
  the default nav label and absence of idle busy/spinner attributes.
- `pagination_closure` browser: the new manually settled transition fixture checks
  exact `change:2;action:2;change:3;action:3;` ordering, synchronous content updates,
  shared polite region text, nav below controlled content, default name, and
  enabled navigation while pending. Releasing the oldest of two actions must
  retain busy/spinner; releasing both must remove them without reverting content.
  The fixture releases pending eval boundaries on removal.
- Existing `pagination` browser: checks every review's author/date/rating/quote,
  card-before-nav order, transaction table headings/values and footer order,
  exact size options, initial state of the four pinned variants and independence
  after a compact change. Existing keyboard dots, size reset/new-total announcement,
  input and cursor assertions remain. Input/None are additional API examples,
  not counted as the four upstream variants.

Local checks: both browser files passed `node --check`; standalone rustfmt ran on
changed Rust files; `git diff --check` passed. No Cargo, Chrome, background server,
manual device or spoken-output checks were run. These assertions are behavioral,
not visual comparisons, and require coordinator execution.

BLOCKED for pinned appearance of Pagination:10–12: there are no reproducible
pinned React reference captures/artifacts for these three recipes and no matching
output-image comparison in this worktree. Prerequisite: supply captures generated
from the pinned templates with fixed viewport, theme, fonts and assets, plus an
executable image comparison against Dioxus output under the same configuration.
DOM assertions do not close appearance parity; no parent closure is claimed.

## Pagination-closure-09 integration repair

The coordinator's check at `23806f4b47b055b07a3e376e90ab974dcdd0239f`
failed to compile the showcase because `Eval` is not exported by the Dioxus
prelude. Added the explicit `dioxus::document::Eval` import to
`examples/showcase/pagination.rs`, matching the existing showcase convention.
The transition fixture and production behavior are unchanged. Confirmed the
export in the installed Dioxus sources. Standalone rustfmt, both browser syntax
checks, evidence JSON parsing and `git diff --check` passed locally. Cargo and
Chrome were not run; coordinator execution of the declared suites remains
required. The pinned-appearance blocker above remains unchanged.

## Pagination-closure-09 transaction selector assertion repair

The coordinator's check at `5aaae1c03fbf43f8d0af91472cd28461a0953791`
passed both focused Rust suites, then failed the new transaction options assertion
in the existing `pagination` browser suite. The shared native Selector always
renders a disabled empty-value placeholder; this is intentional, not a Pagination
regression. The repaired assertion compares every option's value, text, disabled
and selected properties: the placeholder displays 10 and is unselected, and the
four enabled choices are 10/25/50/100 with only 10 selected. Production code is
unchanged. Re-read the pinned page-size template and confirmed its blob hash.

Local `node --check tests/pagination.browser.mjs`, evidence JSON parsing and
`git diff --check` passed. A Node VM check of the actual repaired assertion
accepted the placeholder plus choices and rejected a missing or enabled
placeholder, incorrect selection and an extra choice. No Cargo or Chrome was
run; browser execution remains with the coordinator. The pinned-appearance
prerequisites above remain blocked.

## Pagination-closure-13 evidence (agent-06)

Reviewed `AGENTS.md`, recovery notes, and the saved Pagination showcase at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before changing files. The saved result
already slices twelve people into four-row pages and renders Count/Small; the
current production Pagination implementation is unchanged from that saved tree.
Downloaded `PaginationWithTable.tsx` from pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`; `git hash-object` verified blob
`54c1df73936c3ee6fc5cf0df663e1735dcbcebcc`. Corrected only the showcase's David
Kim role from Engineer to Marketing to match that source.

Extended executable suites (runtime execution deferred to the coordinator):

- `pagination` browser: `assertPeoplePage` compares every cell of all three
  four-row slices against the pinned fixture, including roles/statuses, forward
  and backward. It asserts exact `1–4 of 12`, `5–8 of 12`, `9–12 of 12` Count
  readouts, Small nav and arrow sizes, exactly two arrows, absence of other
  display controls, first/last disabled boundaries and unchanged slices after
  unavailable activations. It also checks the recipe heading, column headings
  and table-before-pagination DOM order.
- `pagination_closure` Rust:
  `table_recipe_count_small_has_three_four_item_ranges_and_bounded_arrows`
  asserts the three exact Count ranges, Small nav/buttons, exactly two labeled
  arrows, disabled boundaries and absence of selector/input/dots/page buttons.

Local checks: browser syntax (`node --check`), standalone rustfmt and
`git diff --check`. No Cargo, Chrome, background service, manual device or
spoken-output checks were run. Runtime suites remain unrun locally by request.

BLOCKED for Pagination:13 pinned appearance: this worktree lacks reproducible
pinned React reference captures for `PaginationWithTable` and an executable
output-image comparison. Prerequisite: supply those captures with fixed viewport,
theme, fonts and assets, and compare Dioxus output under the same configuration.
The new cell/state assertions are behavioral evidence, not visual parity. Parent
closure remains with the coordinator.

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
