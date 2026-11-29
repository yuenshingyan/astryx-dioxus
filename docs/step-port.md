# Step queue follow-up (agent-01)

Compared `packages/core/src/Stepper/Step.tsx` (blob `109b6550b9c20480d863029a3ca8bd488414a510`) and the four Step template implementations and metadata at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed the existing Step/Stepper code, tests, and integrated Stepper follow-up before editing. The checklist remains open.

## Implemented

- **Step:02–03:** Auto shows an upcoming number, a current ring/dot, or a completed check-circle. Themed status icons can replace non-current auto marks. Number, none, and caller-supplied decorative nodes retain the existing Rust props. All visible indicator variants share a 16px default box. Explicit semantic status tints the indicator without affecting progress or the connector. Unlike the pin, an explicit status can also tint a current ring or an upcoming number; disabled paint still wins.
- **Step:04:** Step accepts an optional `StepperDensity` override. Otherwise it inherits its parent. Mixed densities keep the on-track rail aligned; compact summaries respect the active Step's override.
- **Step:07–10:** The existing single repository step now lives in the dedicated Step showcase. Added the billing workflow, indicator comparison with a running inherit-shade Spinner, and state comparison including completed warning. The example uses Rust's small Spinner to fit the 16px box; the pinned React example requests medium. The billing workflow gates its fields/buttons on the active index and keeps its drafts caller-owned. A separate responsive example demonstrates a child-owned draft surviving collapse.

## Verification only

- **Step:01, Step:04 defaults, Step:05–06:** Controlled progress, disabled/optional defaults, the full content-derived accessible label, description and trailing slots, and the mounted-but-hidden compact content were already implemented. Vertical expansion stays caller-controlled as in the template; Step does not automatically discard inactive children.
- `tests/step.rs` covers indicator/phase combinations, connector independence, semantic text, density overrides and existing optional-cue behavior. `tests/step.browser.mjs` covers the named examples, 16px geometry and glyph changes, Spinner tint and animation, ellipsis with full accessible name, slot alignment and gating, mixed-density geometry, and DOM/input-state retention through responsive collapse. The slot alignment check compares the rendered label and description text edges, not the description's padded outer box. The existing Stepper browser assertions now accept the ring/check artwork and relocated Step showcase.

## Blocked pending coordinator verification

The Rust and browser tests were not run. The coordinator must regenerate `assets/astryx.css` before running the browser suites. Manual comparisons to the pinned examples remain open in light/dark and forced colors, including mixed-density rails and narrow/RTL layouts. Screen-reader announcement checks remain open; the browser test checks the accessibility tree, not spoken output.
