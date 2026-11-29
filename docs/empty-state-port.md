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
