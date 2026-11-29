# CollapsibleGroup checkpoint

The nearest group controls named Collapsible items; unnamed disclosures retain standalone state. `CollapsibleGroupValue` pairs the mode with its value: single allows zero or one open item, multiple toggles items independently. A controlled group emits requests without mutating its own selection. Undivided groups add no DOM; divided groups add a passive wrapper, row dividers, and balanced density by default. Panel content resets group presentation without resetting selection scope.

Sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `CollapsibleGroup.tsx` (`37006e4111869cb4fc5139ee547621f01fd1ce00`), `CollapsibleGroupContext.tsx` (`7c9c8c6aae706e15b15fc6c43b6453462eaac78c`), and the spec (`bfe23468910da026056d79aa309c7f0b14f89c4f`). The showcase adapts Single and Multiple Accordion; the single sample uses divided rows to show the wrapper treatment.

At that checkpoint all five Rust checks and three Chrome suites passed. SSR verified nearest-group ownership and wrapper omission. Chrome verified keyboard selection, retained trigger focus, independent toggling, row dividers, and wrapperless layout.

## Catalog arrangements

The [group showcase](../examples/showcase/collapsible_group.rs) adds both pinned group templates without changing the existing disclosure examples:

- `CollapsibleGroupShowcase.tsx` (`e596223ff5c831fcf6efe3fe8504283ff193bad0`): a wrapperless, uncontrolled single group coordinates Shipping, Returns, and Payment across three Cards. Shipping starts open.
- `CollapsibleGroupAccordion.tsx` (`453d1405edfc3b2988554cb1d20449a67389ac16`): three independent divided groups compare compact, balanced, and spacious density with the same rows and initial selection.

The template, API, and spec blobs were verified against the pinned tree. Focused SSR checks cover the Card composition, wrapper omission, all three divided densities, and the initial disclosure states. Browser interaction, visual comparison, and the full suite were not run for these arrangements; the checklist parent remains open.

## Follow-up against the pinned source

- **01–02:** The existing `CollapsibleGroupValue` encodes both mode and value. It defaults to `Single(None)`, which also represents the empty selection that upstream reports as an empty string. The controlled initial state and uncontrolled toggles have prior coverage; live verification that a controlled toggle emits `on_change` without changing selection until the caller updates `value` remains open.
- **03–04:** `onmounted` is the Dioxus wrapper ref adapter and applies only with `has_dividers`, like `class`, `style`, and forwarded `data-testid`. The existing block-padding rules match upstream's spacing-1/2/3 scale. Live verification remains for wrapper-only forwarding, the default padding with and without dividers, and explicit density without dividers.
- **05:** Shared chevron position is blocked by the existing `CollapsibleProps.chevron_position` API: both omission and an explicit `End` produce the same enum value. Preserving an explicit `End` override in a group with `Start` requires an API change that distinguishes omission from a concrete position. Existing logical RTL styles are unchanged.
- **06–07:** Both existing examples match the pinned template structures. Live interaction and visual comparison remain open for the divided density comparison and the uncontrolled Card-per-item example.
