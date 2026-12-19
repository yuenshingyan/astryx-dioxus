# Layer anchor-name list prerequisite

This ports the independent `Layer/anchorName.ts` helper from upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e` and uses it in the existing Layer-owned
truncation presentation. It is not the full context-layer controller, anchored
hint renderer, Popover/HoverCard migration, or `useKeyboardHint`. No canonical
checkbox, integration count, queue assignment/result, archive or hold changes.

## Source owner and supported behavior

`src/layer/anchor_name.js` retains the source's four list operations:
`readAnchorNames`, `writeAnchorNames`, `addAnchorName`, and `removeAnchorName`.
Adding an existing name or removing an absent name performs no style write.
Removing a present name removes only that name, retaining siblings, list order
and names added later by the application. Empty writes remove the inline value.
It is a list utility, not an owner registry or reference-counting API: different
layers require unique names. It does not restore a historical whole-property
snapshot, an authored `none` declaration, or a declaration removed by its caller.

Two native-CSS details are explicit rather than hidden in source-fidelity claims:

- Inline `none` is the CSS empty alternative, not a valid member to combine with
  a dashed-ident list. The helper normalizes it to an empty list, as the existing
  Layer truncation implementation already did. The pinned helper's plain split
  could produce invalid `none, --name` in a real browser.
- Nonempty writes preserve the declaration's current `!important` priority.
  This prevents adding/removing a layer name from weakening application styling.
  Priority naturally disappears when the final inline declaration is removed.

Parsing follows the source's ordinary comma-separated names; this does not claim
complete CSS tokenization for escaped commas or new cross-engine compatibility.
No computed-style snapshot, global registry, symbol protocol or fallback is added.

## Actual integration and lifetime

`src/layer/truncation_presentation.js` calls the shared helpers instead of keeping
its own list-manipulation copy. Its show/hide, discrete-exit generation guard,
reduced-motion handling and disposal lifecycle are unchanged. A name stays through
an actual display exit, and stale exit callbacks cannot remove a reopened binding.

A checked generated `src/layer/truncation_presentation_module.js` combines the two
independently editable **Layer-owned** sources into the existing demand-loaded
asset. Tooltip and Layer remain separate modules. No presentation implementation
is concatenated into the eval bridge. The two Rust asset declarations and existing
source-module test loaders now use the generated module. Text's existing two-module
request assertion retains its exact count and additionally checks one Tooltip asset
and one independently named Layer asset; the new Layer filename is not treated as
an old duplicate basename. Other assertions remain unchanged.
Run `python3 scripts/bundle_runtime_modules.py` after changing either source.
The existing CI check rejects missing or edited outputs, and committed output
keeps Cargo builds independent of Python.

Popover/HoverCard bindings were inspected but are deliberately unchanged. Their
whole-property restore behavior and more general concurrent ownership semantics
must be addressed in their own lifecycle work, not silently replaced by a new
registry or an invented restore policy in a simple list helper.

## Evidence and limits

`tests/layer_anchor_names.browser.mjs` tests the actual helper bytes in a real
browser: empty/single/multiple lists, whitespace, idempotency, exact style-write
counts, removal/cycles, inline `none`, priority, later application edits and a
second document. The generated Layer module is exercised with two real manual
popovers on one anchor and independent cleanup.

The same suite also uses the compiled Dioxus Text example and its actual
Tooltip → demand-loaded Layer asset. Trusted CDP pointer input shows and hides
the tooltip while application anchor names/priority remain intact, including an
application edit made while shown. Source-module probes are distinct from this
compiled path. They are not independently executed React paint, physical device,
screen-reader speech, hydration or a complete portal/context-inheritance proof.

The [verification record](prerequisite-implementation/Layer-anchor-name-verification.json)
records executed checks and pinned source fingerprints. Existing comparisons,
assertions and 75-second browser process budgets remain unchanged. No suppression,
automatic retry, comparator/tolerance relaxation or private-history publication
is authorized. Verified inventory remains 219/261 with 2,235 open details.
