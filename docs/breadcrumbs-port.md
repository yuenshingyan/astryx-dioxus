# Breadcrumbs checkpoint

`src/breadcrumbs/component.rs` renders one named navigation landmark and a wrapping ordered list. Native ARIA naming attributes override the default label. Its layer-scoped context supplies the separator and variant to BreadcrumbItem; items outside the trail's layer receive defaults. The item still owns automatic current-page detection.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Breadcrumbs/Breadcrumbs.tsx` (Git blob `cfb69085a437c15b5b6b4bc7308a61a63265a71f`), `BreadcrumbItem.tsx` (`4d8893673f668c19bc4eff9919708809ab17bb4e`), `Breadcrumbs.spec.md` (`8b779c985ca3d303947f49c6b6a89085bc26dfcb`), the English catalog doc, and all six catalog descriptors and templates.

At the original non-menu checkpoint, all five standard Rust checks passed. Chrome verified the landmark name, ordered list, repeated custom separators, narrow wrapping, and reactive variant and separator changes without replacing the current link. BreadcrumbItem and showcase navigation suites passed. Published screenshot parity, other browsers, and manual assistive technology were not verified. The migration checklist remains open.

## Landmark and separator follow-up

Focused SSR tests cover the pinned spec's naming precedence (FR1/ORD1):
`label` replaces the English fallback, and either native ARIA naming attribute
replaces the component label. They also verify that a custom separator node
stays inside each item's `aria-hidden` wrapper, separate from the ancestor
link and current-page text. BreadcrumbItem still owns the wrapper, first-item
hiding, and default-slash RTL mirroring. SSR verifies markup, not computed
visibility or accessible names in a browser.

The omitted label still uses the literal `Breadcrumb`, not the provider's
`@astryx.breadcrumbs.label` message. Callers can supply localized text via
`label`. This follow-up does not change the public API, CSS, or ownership, and
adds no overflow behavior. Browser and assistive-technology checks were not
rerun; the checklist remains open.

## Checklist follow-up

**Implemented (Breadcrumbs:04, :07):** Adapted saved work from `625288a` to
use the existing public `DropdownMenuOption` data API directly. A crumb with
`menu` renders a link-styled button with a decorative chevron and can still
be marked `aria-current="page"`. The menu takes precedence over `href` and
`on_click`. Shared `DropdownMenu` owns anchoring, keyboard handling, focus,
and disclosure state; it wraps arrow navigation within the menu, unlike the
pinned crumb implementation. Row density follows the trail variant. A
separate compound API is not needed for this assignment. The Menu item example
shows Home / Teams / Overview with Design, Engineering, and Data destination
links and the pinned divider.

**Verification-only (Breadcrumbs:01–:03, :05–:06, :08–:10):** The trail
already provided both variants, arbitrary decorative separators, slash RTL
mirroring, landmark naming, and current-page semantics. The showcase already
had the linked trail, separator options, five-level path, variant comparison,
and icon trail (local illustrations). No trail behavior was replaced; headings
now use the catalog names, the variants have visible captions, and the trails
have distinct landmark labels.

**Verification pending:** SSR checks the trigger, current-page marker, menu
association, divider, and destination markup. The browser suite is extended
for distinct names, computed RTL mirroring and variant typography, five-level
wrapping, Enter/Space/ArrowDown opening, Escape and focus restoration, and
keyboard activation of a destination. Only Rust formatting, JavaScript syntax,
and Git whitespace checks were run for this follow-up. Rust builds/tests,
browser execution, and stylesheet regeneration are deferred to the coordinator.
Published screenshot parity, other browsers, and manual assistive-technology
verification remain open.

**Implementation blockers:** None. No shared file changes are needed beyond the
coordinator regenerating `assets/astryx.css` from the component CSS.

## Breadcrumbs-closure-01 verification-only review

Reviewed the saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`; that commit changes Stack Toast verification,
not Breadcrumbs. The existing Breadcrumbs behavior and browser assertions
already cover the four assigned requirements; production code is unchanged.
Read the pinned Breadcrumbs/BreadcrumbItem source and Breadcrumbs contract
from the recovered upstream tree at `/tmp/token-09-upstream`. Their Git blob
hashes match the three pinned hashes recorded above.

Added `tests/breadcrumbs_closure.rs`: the variant test checks the omitted
variant default and propagation to both items, slash markup, and exactly one
explicit current page. The arbitrary-node test checks decorative `em`
separators and rich `strong`/`code` item children, rather than treating the
catalog's three separator examples as a closed set. The existing
`tests/breadcrumbs.browser.mjs` already checks all three menu opening keys,
Escape dismissal and focus restoration, RTL transforms, labels, and computed
variant sizing; it was not duplicated.

Local checks: direct rustfmt on the new test, Node syntax check of the existing
browser suite, JSON parsing of the evidence manifest, and Git whitespace check.
Cargo and browser execution are deliberately deferred to the coordinator.
No manual device or spoken-output checks were performed.

**BLOCKED — pinned appearance:** no reproducible pinned Breadcrumbs reference
captures or pixel-comparison baseline are available in the repository. Closing
visual fidelity requires reference captures from the pinned upstream with
recorded theme, font, viewport and browser settings, plus an executable image
comparison against matching Rust output. Existing DOM/computed-style assertions
are behavioral evidence only, not visual parity. Parent closure remains with
the coordinator.

## Breadcrumbs-closure-05 verification-only review

Assigned catalog requirements: Separators (:05), five-level Deep Path (:06),
Menu item (:07), and linked ancestors/current page showcase (:08). Reviewed
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only),
the recovery notes, and the four pinned descriptor/template pairs in the
recovered `/tmp/token-09-upstream` source. Breadcrumbs, BreadcrumbItem, and
Breadcrumbs.spec.md match the pinned Git blob hashes listed above. Existing
production behavior and showcase recipes already implement these requirements;
no production, CSS, or showcase changes were needed.

Extended `tests/breadcrumbs_closure.rs` with
`five_level_path_preserves_order_destinations_and_one_static_current_page`
(five ordered items, four exact ancestor destinations, one static current page)
and `showcase_ancestors_are_links_and_current_page_is_static` (two ancestor
links and one current span). Existing arbitrary separator and sibling-menu SSR
tests remain applicable. Extended `tests/breadcrumbs.browser.mjs` to compare
both catalog trails' ordered labels, exact href arrays, and single current span;
all three custom separators' decorative wrappers and first-only hiding; and
LTR/RTL arrow transforms. Existing menu assertions open with Enter/Space/
ArrowDown, dismiss with Escape and restore focus, compare all three sibling
hrefs, and observe actual Design link activation without leaving the fixture.
These are behavioral comparisons, not screenshot comparisons.

Local checks passed: direct `rustfmt --edition 2024 --check` on the closure
suite, `node --check tests/breadcrumbs.browser.mjs`, evidence JSON parsing,
and `git diff --check`. Cargo and browser execution were not run, per assignment;
the executable `breadcrumbs` and `breadcrumbs_closure` Rust suites and
`breadcrumbs` browser suite are declared for coordinator execution. No device
or spoken-output claims are made. Parent closure remains coordinator-owned.

**BLOCKED — pinned appearance:** reproducible upstream reference captures are
still absent. Required prerequisite: captures from revision
`476a3153417dbf75c565f7df05b0784e94ddd59e` for these four recipes (including
an open sibling menu), with recorded theme/font/viewport/browser settings,
and matching Rust captures consumed by an executable pixel-comparison test.
The local home illustration is not the pinned Heroicon. DOM and computed-style
assertions do not close appearance fidelity; no placeholder visual baseline
or comparison was added.

```sh
cargo test --locked --test breadcrumbs_closure
cargo test --locked --test breadcrumbs
SHOWCASE_URL=http://127.0.0.1:8138 node tests/breadcrumbs.browser.mjs
```
