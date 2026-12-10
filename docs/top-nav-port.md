# TopNav checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/TopNav/{TopNav.tsx,TopNav.doc.mjs,TopNavContext.ts,TopNavMenu.tsx,TopNavMegaMenu.tsx}` and all seven `.doc.mjs` / `.tsx` pairs under `packages/cli/assets/templates/blocks/components/TopNav/`. The source files matched the pinned Git blob IDs.

## Implementation

- **01–03:** The existing default-mode navigation landmark accepts heading, start, optional center, and end content. Explicit start takes precedence over the children alias. The default name is `Top navigation`. Five or fewer primary destinations and a shallow optional More menu are guidance, not enforced limits. The ordinary end region now retains its fit-content width before the bar wraps, as in the pin; the balanced end region uses the pin's separate flex rules. The pinned layout centers the middle in the available width when the flanks can be equal; an intrinsic minimum can make the flanks unequal before they wrap.
- **04–10:** All seven compositions were already present in `examples/showcase/top_nav.rs`; the basic example now also displays its catalog title, **Top Nav**. The centered, enterprise, rich hover, mega, multiple dropdown, and linked logo examples retain their existing content and behavior. The examples use local fragments, outline glyphs, the bundled collaboration image, and Toast for utility feedback.
- Compact menus already preview on mouse hover without moving focus, move focus into the popup on activation, and close the previous compact popup on sibling switch. The mega panel has delayed hover from the separate Mega Menu checkpoint and anchors to its own bar, subject to viewport gutters.

## Remaining evidence and scope

### Verification only

- **01–03:** The previous checkpoint verified alias precedence and default naming in SSR, and landmark naming, RTL centering, and narrow wrapping in Chrome. Added an SSR assertion for the custom landmark and ordered slot contents, and browser assertions for the centered example at wide and narrow widths.
- **04–10:** Added browser assertions for all seven compositions, including hover transfer without stealing focus, switching from a keyboard-opened popup to a hovered sibling, full bar-width anchoring and promotion placement, and the linked logo/profile action. Published visual comparison is still open (including the composite TopNavShowcase; see the TopNav-closure-01 evidence boundary below).
- Cargo/SSR and browser checks were not run in this queue. The coordinator runs them and regenerates `assets/astryx.css`. The checklist remains open; its activation-only note predates the separate Mega Menu hover checkpoint.

### Blocked items

Automatic mobile bar/drawer placement and full upstream menu focus/hover parity are separate integration work.

## TopNav-closure-05 (:05–08)

Agent-01 reviewed `AGENTS.md`, all TopNav component port notes,
`docs/queue-recovery.md`, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast verifier routing).
Retrieved and read all four assigned `.doc.mjs` / `.tsx` pairs at the pin.
They are preserved in `tests/fixtures/top-nav-closure/`, with source paths,
SHA-256 and Git blob hashes in `recipes-provenance.json`.
The four compositions already exist; production code and CSS are unchanged.
Existing adaptations include local fragment destinations, replacement outline
artwork and application-specific landmark labels.

Focused coverage added:

- `top_nav_closure` imports the actual showcase module.
  `centered_recipe_places_selected_links_between_heading_and_end_controls`
  checks heading/center/end boundaries, ordered Home/Products/About anchors,
  current-page state, balanced end and Search/Profile controls.
  `enterprise_recipe_keeps_icon_links_and_primary_upgrade_in_separate_slots`
  checks three SVGs (brand and two destinations), Dashboard selection,
  Search/Notifications and the primary Upgrade CTA in the end slot.
- Existing executable browser suite `top_nav` now asserts all four exact catalog
  titles, centered link/utility order, Dashboard selection, primary CTA styling,
  and Enter-triggered fresh Search/Profile/Notifications toast feedback.
  It compares every hover product's ordered title/description/decorative SVG/href
  and every mega product's ordered title/description/decorative SVG, plus exact
  promotional copy, loaded image, CTA href and Sign in/Get started controls.
  Existing assertions verify wide centered flanks, narrow wrapping, hover handoff
  without stealing focus, full bar-width mega bounds and promotion placement.

Local checks: direct rustfmt with child traversal disabled, Node syntax check,
fixture hash/JSON checks and `git diff --check`. Cargo, Chrome and runtime tests
were not run, per assignment; the coordinator must execute the declared suites.
No manual device or spoken-output verification is claimed.

**BLOCKED for full pinned appearance on :05–08:** source copies and DOM/geometry
assertions are not visual evidence. The existing `top_nav_closure` browser suite
actually compares RGBA output against independent container CSS, but deliberately
holds leaf artwork/styles constant and covers only ordinary/centered wrappers;
it does not certify these complete recipes. Required prerequisite: reproducible
reference captures of all four pinned compositions (hover menu and mega panel
open), recording viewport/DPR, browser, Neutral theme, font readiness and original
icon/image assets, plus an executable reference-versus-Rust image comparison run
by the coordinator. An approved complete independent source replay could replace
the reference capture source. No full-recipe raster comparator is claimed here.
Parent closure remains coordinator-owned.

## TopNav-closure-09 (:09–10)

Agent-01 read the project instructions, TopNav family port notes, recovery notes,
and saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before editing.
That saved result only repairs Stack Toast verifier routing. Re-fetched and read
the Multiple Dropdowns and With Logo `.doc.mjs` / `.tsx` pairs at the pin;
exact copies, SHA-256 and Git blob hashes are preserved under
`tests/fixtures/top-nav-closure/` in `dropdowns-logo-provenance.json`.
Both recipes and sibling dismissal already exist. Production code, examples and
CSS are unchanged. Existing local fragments, outline glyphs and custom landmark
names are retained; Profile feedback is an application-owned demo Toast (the
pinned recipe supplies a Profile button, not a working account menu).

Focused assertions added:

- Rust `top_nav_closure::multiple_dropdown_recipe_keeps_two_independent_named_popups_and_pricing`
  verifies two initially closed triggers with distinct panel IDs and matching
  labels, five menu rows, ordered rich Products/plain Resources content and Pricing.
- Rust `top_nav_closure::logo_recipe_keeps_brand_in_one_link_and_profile_in_end_slot`
  verifies the single brand link encloses decorative artwork and My App, ordered
  Overview/Analytics/Reports with one selection, and an end-slot ghost Profile button.
- Existing browser suite `top_nav` asserts both catalog titles and exact menu
  row content/hrefs. It retains keyboard-to-hover replacement and now exercises
  hover switches in both directions without stealing Pricing focus, and
  Enter-triggered peer replacement with first-row focus. Each switch requires
  both peer expanded/popover states and exactly one visible peer popup.
- The same browser suite asserts logo recipe link order/selection and no nested
  brand controls. Trusted native clicks on logo artwork and title, plus Enter,
  must reach the uncancelled brand anchor with its actual destination (a test
  listener then cancels navigation to preserve the fixture). Profile is activated
  by Enter and a trusted pointer click; each must produce a fresh scoped-message
  Toast, excluding all earlier toasts rather than accepting stale feedback.

Local validation: standalone rustfmt, JavaScript syntax check, source provenance
hash/JSON validation and `git diff --check`. Cargo, Chrome, runtime tests and
shared checks were not run, per assignment; the coordinator executes declared
suites. No manual device or spoken-output verification is claimed. Parent
closure remains coordinator-owned.

**BLOCKED for full pinned appearance (:09–10):** no reproducible reference
captures for these complete recipes exist here. Supply captures of the pinned
Multiple Dropdowns (closed and each menu open) and With Logo (rest/hover/focus),
recording viewport/DPR, browser, Neutral theme, loaded fonts and original artwork,
and an executable image comparison against corresponding Rust captures run by
the coordinator. An approved complete independent source replay could supply
references instead. The existing `top_nav_closure` container-only RGBA comparator
does not cover these recipes or their leaf artwork; DOM, state and geometry
checks cannot close this visual boundary. No new visual parity claim is made.

### TopNav-closure-09 integration repair

At checkpoint `fbcce087de36e148c814285508ed0ae33a11ae74`, the coordinator
reported both focused Rust suites passing (2 + 6 tests), then the browser brand
assertion saw only one of three expected native activations. The test left the
keyboard-opened Products popup and later the hovered mega panel open before
scrolling to the logo recipe. A top-layer panel intercepting pointer input is an
inferred cause, not a locally reproduced diagnosis.

The browser suite now explicitly closes both peer menus after the switching
cases, finishes the mega panel's hover lifecycle and waits for its closed state
before testing the logo. The click helper uses instant scrolling, waits two
animation frames, asserts that the intended control owns the center-point hit,
and uses the same coordinates for pointer press/release. Artwork and title clicks
each assert their own new native activation before the aggregate three-activation
comparison; no interaction assertion was removed or relaxed. Production code is
unchanged. Local repair checks: Node syntax, evidence JSON parsing, pinned fixture
hash validation and `git diff --check`. Cargo, Chrome and runtime tests were not
run; the coordinator must rerun `top_nav`. The pinned-appearance blocker above
remains unchanged.

## TopNav-closure-01 evidence boundary

- Reviewed saved tree `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and `docs/queue-recovery.md` before editing. That commit changes only Stack Toast verification; the existing TopNav tests/layout and seven compositions were retained without production edits.
- Retrieved and read pinned `TopNav.tsx`, `TopNav.doc.mjs`, `TopNavShowcase.tsx`, and `TopNavShowcase.doc.mjs`. Exact source copies and Git blob hashes are in `tests/fixtures/top-nav-closure/`. The docs have no finite visual variants and name the block `TopNav` / `Top Nav`. Five destinations and shallow menus are recommendations, not component restrictions.
- Existing `top_nav` SSR tests verify explicit-start precedence, children fallback, default/custom labels and heading/start/center/end order. New `top_nav_closure` SSR tests verify the empty balancing end region when only center is supplied, plus caller-owned breadcrumbs, a primary link, a one-level More menu, search input and CTA in ordinary mode.
- Existing `top_nav` browser suite asserts the catalog title, primary destinations, navigation accessibility-tree name, wide centering, RTL flank order and narrow wrapping. It also covers the other six compositions; those are not claimed closed here.
- New `top_nav_closure` browser suite captures reference and actual PNGs in-process, checks exact region bounds and every RGBA channel at 600/300px ordinary and 720/220px centered widths, in LTR/RTL and light/dark. Its independent container CSS is transcribed from the pin with resolved spacing tokens. Leaf component DOM/styles are deliberately held constant: this proves only TopNav-owned container layout/paint, not logo/icon/Button fidelity or the complete published showcase. It is a comparison test, not a DOM-only visual claim. It requires the existing showcase server and coordinator-owned Chrome.
- Local validation: JavaScript syntax, direct rustfmt, source hash/JSON validation and diff checks only. Cargo, browser captures and interaction suites were not run, as instructed; coordinator execution is required.
- **BLOCKED for full pinned composite appearance:** supply a reproducible capture of the pinned TopNavShowcase with its original theme/font/icon assets (or an approved complete independent source replay), and run the reference-versus-Rust raster comparison. The current showcase uses replacement outline paths. Container-only replay and title/DOM assertions do not close this visual boundary. No manual device or spoken-output checks are claimed. Parent checklist closure remains coordinator-owned.
