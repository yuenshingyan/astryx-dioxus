# CollapsibleGroup checkpoint

The nearest group controls named Collapsible items; unnamed disclosures retain standalone state. `CollapsibleGroupValue` pairs the mode with its value: single allows zero or one open item, multiple toggles items independently. A controlled group emits requests without mutating its own selection. Undivided groups add no DOM; divided groups add a passive wrapper, row dividers, and balanced density by default. Panel content resets group presentation without resetting selection scope.

Sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `CollapsibleGroup.tsx` (`37006e4111869cb4fc5139ee547621f01fd1ce00`), `CollapsibleGroupContext.tsx` (`7c9c8c6aae706e15b15fc6c43b6453462eaac78c`), and the spec (`bfe23468910da026056d79aa309c7f0b14f89c4f`). The showcase adapts Single and Multiple Accordion; the single sample uses divided rows to show the wrapper treatment.

At that checkpoint all five Rust checks and three Chrome suites passed. SSR verified nearest-group ownership and wrapper omission. Chrome verified keyboard selection, retained trigger focus, independent toggling, row dividers, and wrapperless layout.

## Catalog arrangements

The [group showcase](../examples/showcase/collapsible_group.rs) adds both pinned group templates without changing the existing disclosure examples:

- `CollapsibleGroupShowcase.tsx` (`e596223ff5c831fcf6efe3fe8504283ff193bad0`): a wrapperless, uncontrolled single group coordinates Shipping, Returns, and Payment across three Cards. Shipping starts open.
- `CollapsibleGroupAccordion.tsx` (`453d1405edfc3b2988554cb1d20449a67389ac16`): three independent divided groups compare compact (sidebars and inspectors), balanced (page content), and spacious (primary content) with the same rows and initial selection. The Rust balanced example now omits `density` to demonstrate that `has_dividers` supplies that default.

The template, API, and spec blobs were verified against the pinned tree. Focused SSR checks cover the Card composition, wrapper omission, all three divided densities, and the initial disclosure states. Browser interaction, visual comparison, and the full suite were not run for these arrangements; the checklist parent remains open.

## Follow-up against the pinned source

The group implementation, presentation context, disclosure, spec, and both named templates (TSX and `.doc.mjs`) were re-read and checked against the pinned tree. The checklist remains open.

### Verification only

- **01–02:** `CollapsibleGroupValue` already encodes mode and value. It defaults to `Single(None)`, representing the empty selection that upstream reports as an empty string. The new SSR case checks that omitted selection closes named items without taking ownership of unnamed items. The browser suite uses a controlled fixture that applies a reported request separately, so it can check that a request alone does not change the visible state.
- **03–04:** The existing divided wrapper receives `class`, `style`, and forwarded attributes such as `data-testid`; `onmounted` is its native ref adapter. The new SSR/VirtualDom case checks wrapper-only forwarding and mount listener registration. The browser suite compares unpadded plain rows, explicitly padded plain rows, and divided rows. Live ref delivery is not covered by the registration assertion.
- **06–07:** Both templates already existed. The density demo now exercises the divider-driven default; the browser suite checks padding order and independent selection across the three groups. It also checks that the Card-per-item showcase is wrapperless and switches or clears its internally owned selection. Live interaction and visual comparison remain open.

### Blocked

- **05:** `CollapsibleProps.chevron_position` is publicly typed as `CollapsibleChevronPosition`; the builder resolves both omission and explicit `End` to the same value. To inherit a group's `Start` while still honoring explicit `End`, approval is needed to distinguish omission in the public API (for example, `Option<CollapsibleChevronPosition>`). The existing logical RTL placement and standalone default are unchanged.

This follow-up ran targeted rustfmt, `node --check` on the group browser test, and `git diff --check`. Rust compilation/tests/Clippy, browser and visual verification, and the shared CSS bundle check were not run in this queue.

## Closure evidence for 01–04

[The evidence manifest](closure-evidence/CollapsibleGroup-closure-01.json) declares the existing Rust and browser suites for coordinator execution. No component or stylesheet changes were needed. The upstream `type` plus scalar/array selection is expressed as `CollapsibleGroupValue::Single(Option<String>)` (defaulting to `Single(None)`) or `Multiple(Vec<String>)`; `Single(None)` represents the empty selection reported as `""` upstream. The suite now observes mode-specific callback payloads, the linked panels' visibility, and live mount delivery only for the divided wrapper. It also compares computed logical paddings to the pinned spacing scale and checks the 1px solid block-start border against the border-color token, including first-row suppression.

These are behavior and computed-style assertions, not a raster comparison. **BLOCKED for pinned appearance:** provide reproducible original captures (or a runnable React/StyleX build at `476a3153417dbf75c565f7df05b0784e94ddd59e`) of matching plain and divided row states with the theme, fonts, viewport, and device scale recorded. The port must then be captured under the same conditions and compared to those references. Neither Cargo nor Chrome was run for this assignment.

## Closure evidence for 05–07

[The evidence manifest](closure-evidence/CollapsibleGroup-closure-05.json) declares the focused SSR and browser suites for coordinator execution. No component or stylesheet changes were made. The suites now assert logical chevron placement for the existing default end and explicit item start, check that changing the selection in any density sample leaves the other two unchanged, and verify one direct disclosure per Card as the wrapperless showcase switches and clears its selection.

- **05 is blocked on API approval.** Approve changing `CollapsibleProps.chevron_position` to distinguish omission from explicit `End` (for example, to `Option<CollapsibleChevronPosition>`). Upstream precedence is explicit item → group → end; the current public prop cannot represent the first two cases when the group chooses `Start` and a child requests `End`.
- **Pinned appearance is blocked on references.** Provide reproducible captures from the pinned React/StyleX build (or the runnable pinned build) for the two catalog templates and for shared start/end with an item override in LTR/RTL. Record theme, fonts, viewport, device scale, and open rows. Capture the port under those same conditions and compare the images in a test. The current padding and chevron measurements do not establish raster parity.

Neither Cargo nor Chrome was run for this assignment.
