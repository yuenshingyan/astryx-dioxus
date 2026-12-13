# EmptyState checkpoint

`src/empty_state/` renders a native heading (default `h3`), optional description, decorative artwork, and caller-owned actions. The heading level does not change the title's visual size. Compact presentation reduces padding and stacks the action slot vertically. Absent slots and direct empty text add no wrappers. Following the pinned spec's FR3, icon and action fragments retain their wrappers when the fragment has entries, even if those entries render nothing.

The shared rendered-text announcer reads only the title and description. It suppresses initial-load and hydration announcements and uses the persistent polite live region for later appearances and changes. The visible message is not a live region.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `EmptyState.tsx` (Git blob `5a3b6552dd7e2aee2cc72d3ca8d97fa1df9607d0`), `EmptyState.spec.md` (`cbd47d37037e58331306589b8355a2a313e30d48`), the English component docs, and all four catalog templates. Source comparison found that the core heading, slot, and layout behavior was already in place.

Use a specific title and a next step for an empty list, zero search results, first-time setup, or a cleared inbox. Use a Banner rather than EmptyState for errors requiring immediate action.

The showcase keeps all four pinned arrangements: the no-results CTA, the Go back and Clear filters actions, the compact cleared inbox, and first-time project setup in a Card. The compact example now sits in a width-constrained Card and retains the upstream caller-supplied `HStack`: compact stacks direct action children, not the buttons inside a caller-owned row. The added empty project list links to the setup example. Local illustrations and inline action feedback substitute for source Heroicons and Toast.

The focused SSR tests cover direct empty slots and shallow fragment retention, including decorative icon markup, slot order, all six native headings in both densities, the default `h3` with no compact marker, and the absence of a component live role. Dioxus represents a direct false RSX conditional and a fragment containing exactly one canonical placeholder identically; both are treated as absent.

At the original checkpoint, all five standard Rust checks passed. Chrome verified heading markup, compact layout, decorative artwork, and live-region writes for title and description changes and remount. Shared announcement, Layout, and showcase navigation regressions passed.

## Checklist follow-up (agent-08)

**Implementation:** EmptyState:01–03 and the EmptyState:04–08 examples were already present in the saved work and match the pinned component and template contracts above. No component or stylesheet changes were needed. The existing dynamic showcase now lets reviewers cycle through native heading levels and toggle compact layout with two direct actions, without changing the four named examples.

**Verification only (checklist remains open):** The expanded browser script checks rendered action positions and spacing in both densities, fixed title size across all six native headings within each density, decorative artwork and content order, the empty-list setup link, and the four named examples' controls and feedback. The SSR tests check the markup independently. Focused rustfmt, JavaScript syntax, and diff whitespace checks passed. Cargo checks and browser execution were not run; they are reserved for the coordinator. Visual comparisons with the pinned catalog, other browsers, and manual screen-reader speech remain unverified.

**Blocked implementation items:** None.

```sh
SHOWCASE_URL=http://127.0.0.1:8133 node tests/empty_state.browser.mjs
```

## EmptyState-closure-01

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(including its EmptyState tests/showcase) and `docs/queue-recovery.md` before
editing. Re-read the pinned implementation, authoritative spec, English docs,
and all four TSX templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Requirements 01–04 already have implementation and examples; production Rust,
showcase, and CSS are unchanged.

Added `empty_state_closure` SSR coverage of the actual showcase, not a second
copy of the recipes. `actual_showcase_patterns_have_specific_messages_and_next_steps_not_alerts`
asserts specific titles, guidance before controls, each named next-step label,
the empty-list setup destination, no alerts, and no live markup before the action
slot for search results,
cleared inbox, empty list, and first-time setup. The title-only test asserts the
default h3 and omission of every optional slot with no compact marker.

Extended `empty_state.browser` to assert omitted-prop defaults, font size,
line-height, weight and family stability across h1–h6 within both densities,
and description-before-next-step order/no alerts in all five recipes. Live-region
checks apply to the EmptyState root and message text, not caller-owned actions. Its existing rendered-coordinate comparisons assert horizontal default
actions versus vertical compact actions and reduced padding/gap. Existing
`empty_state` SSR tests assert decorative artwork, optional slots and heading
semantics. These are contract/layout assertions, **not pixel comparisons**.

Checks run for this assignment: `node --check tests/empty_state.browser.mjs`,
`rustfmt --edition 2024 --check tests/empty_state_closure.rs`, and
`git diff --check` passed. Cargo, Chrome, and all executable Rust/browser suites
were deliberately not run, per coordinator instructions. The coordinator should
run `empty_state`, `empty_state_closure`, and `empty_state.browser` with the
shared checks. No manual device or spoken-output verification is claimed.

**BLOCKED — pinned appearance evidence:** no EmptyState reference captures were
present in `tests/fixtures/`. Exact prerequisite: reproducible captures of the
pinned upstream default/compact states and four named patterns (recording theme,
font, viewport, browser version and source provenance), plus coordinator browser
execution of a real raster comparison against matching Rust renders. Chrome
capture/execution is forbidden in this assignment. No fabricated baseline or
DOM-only visual-parity claim is supplied; parent closure remains open.

### Integration repair

The coordinator's SSR run exposed an overbroad `aria-live` assertion: reusable
Buttons legitimately render a polite status region inside the caller-owned action
slot. Narrowed `actual_showcase_patterns_have_specific_messages_and_next_steps_not_alerts`
to reject live markup before the action slot, retaining its whole-pattern alert
check. Applied the same ownership boundary to `empty_state.browser`: reject alerts
throughout, but check live attributes only on the EmptyState root and message text.
No production behavior changed. Re-read the pinned EmptyState source; it likewise
separates announced message text from caller-owned actions.

Repair checks: focused rustfmt, Node syntax, JSON parsing and diff whitespace checks
passed. Cargo and Chrome remain unrun by instruction; coordinator rerun required.

## EmptyState-closure-05 (requirements 05–08)

Reviewed saved showcase/tests at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
recovery notes, current implementation, and the pinned upstream implementation,
spec and four TSX recipes via raw GitHub at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. All four recipes already exist;
production Rust, showcase and styles remain unchanged. Upstream Actions uses
Go back/Clear filters (not an additional retry control); Compact uses a caller
HStack with small Settings/Refresh buttons; Container wraps onboarding in Card;
Showcase uses one secondary Clear filters CTA. Existing local artwork and output
feedback remain adaptations, not a claim of pixel fidelity to Heroicons/Toast.

Extended `empty_state_closure` with
`named_recipes_preserve_action_variants_sizes_and_order`, asserting exact button
counts, enabled state, labels/order, variants and sizes in the actual four
showcase recipes. Tightened the compact guidance assertion to the full source
copy. Extended `empty_state.browser` to focus each recipe action and dispatch
native Enter key events, assert exact feedback and retained focus. Added compact
HStack ownership, small-button sizes, same-row nonoverlapping rectangles and full
guidance comparisons alongside the existing 18rem Card/no-overflow assertions.
Existing browser assertions cover decorative icons, Container Card ancestry,
message order and each CTA. These are behavioral/layout checks, not raster checks.

Executable suites for coordinator: `empty_state`, `empty_state_closure` (Rust),
and `empty_state.browser` (browser; `SHOWCASE_URL` command above). Node syntax,
focused rustfmt, evidence JSON parsing and `git diff --check` passed. Cargo and
Chrome were not run, and no manual device or spoken-output checks are claimed.

**BLOCKED — pinned appearance for 05–08:** no EmptyState reference captures are
available. Exact prerequisite: reproducible upstream captures for all four
recipes at the pin, with browser version, viewport/DPR, loaded font, theme and
source provenance recorded, and coordinator execution of an actual raster
comparison against equivalently captured Rust output. Artwork/feedback adapters
must be accounted for explicitly rather than silently masked. No placeholder
baselines or DOM-only visual-parity assertions were added. Parent closure remains
with the coordinator.

### EmptyState-closure-05 integration repair

The coordinator's `actual_showcase_patterns_have_specific_messages_and_next_steps_not_alerts`
failure came from searching serialized SSR HTML for the compact recipe's raw
`You're` text. Dioxus SSR uses HTML escaping for dynamic text (including the
apostrophe). The test now serializes the full expected guidance with
`render_element` before searching, preserving the exact-copy and
heading-before-guidance-before-actions assertions. Failure diagnostics identify
the recipe and expected serialized copy. Production code and recipes are unchanged;
the pinned Compact source still contains the same full guidance.

Repair checks: focused rustfmt, evidence JSON parsing, and `git diff --check`
passed. Cargo and Chrome were not run by instruction; coordinator rerun of the
declared suites remains required. The reference-capture/raster-comparison blocker
above is unchanged.

### EmptyState-closure-05 browser input repair

Reviewed the integration check log for `0dfea8b1`: both focused Rust suites
passed, but `empty_state.browser` timed out waiting for Showcase Clear filters
feedback after dispatching Enter. The CDP keyDown omitted Enter's character
payload. Updated `verifyAction` to send `text: '\r'`, matching the existing
browser suites' native Enter activation protocol, and foregrounded the target
with `Page.bringToFront`. Exact feedback, keyboard-focus and retained-focus
assertions remain intact; no synthetic click fallback or retry was added.
Production code, styles and recipes are unchanged. Re-read the saved result,
recovery notes, pinned EmptyState implementation and all four upstream recipes.

Repair checks: `node --check tests/empty_state.browser.mjs`, evidence JSON parsing,
and `git diff --check` passed. Cargo and Chrome were not run by instruction;
coordinator execution of `empty_state.browser` is still required to verify this
repair. Pinned appearance remains blocked on reproducible upstream captures and
an executed matching-output raster comparison as specified above.
