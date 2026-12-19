# CommandPaletteItem bounded detail acceptance

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`CommandPaletteItem.tsx`, its API/tests/a11y audit, `CommandPaletteContext.ts`, the
parent renderer, and both original Item templates. Shared press/overlay, Kbd,
Text, Dialog-context and Neutral-token owners retain their original boundaries.
This targets the six canonical detail rows, not a full parent migration claim.

## Approved optional-state API change

`CommandPaletteItemProps.is_highlighted` and `.is_selected` are now `Option<bool>`
with explicit user approval. `None` derives from the nearest palette or defaults
to false standalone; `Some(false)` is an explicit override, independent of the
other state. Ordinary RSX boolean setters remain accepted by Dioxus's optional
prop adapter. Direct props-struct users must supply an Option instead of a bool.
`is_disabled` remains a default-false bool. No dependency or suppression is added.

## Source behavior

- The existing CommandPalette-owned context now carries enabled-row identity,
  active ID, controlled picker value and its selection/close callback. Both the
  local compatibility parent and source-backed parent render items without
  explicit state flags or duplicate selection callbacks. Omitted state is thus
  exercised through the actual compiled parent, not a new standalone demo-only
  provider. Unknown/disabled values do not become active selectable IDs.
- The item owns its option semantics and context ID; callers keep standalone
  IDs/native props. Pointer activation calls own click first; default cancellation
  stops both item and palette activation. Disabled items call neither. Item
  `on_select` precedes the contextual parent callback; keyboard selection stays
  with the query field and parent, never adds a standalone keyboard model.
- Caller mount callbacks and the shared press binding are composed into one
  mounted attribute. Multiple attributes caused duplicate mounted delivery in
  Dioxus; each forwarded callback now runs once in its original scope.
- The existing shared press feedback marks and styles are reused, with native
  disabled guards. Hover uses the original background-color behavior rather than
  painting a second image on selected/highlighted rows. Touch uses the shared
  believed/fading image and cancellation path.
- Standalone highlight changes use native `scrollIntoView({block:'nearest'})` via
  a small original Item-owned JS bridge. Initial standalone highlights inside an
  inline Dialog do not scroll. In-palette items never add their own scroll owner;
  the existing parent owns keyboard scroll and does not scroll on hover.

## Actual named examples

`CommandPaletteItem — Basic` retains all four exact source rows and states.
The existing standalone shortcut diagnostics remain distinct. `CommandPaletteItem`
now contains the actual inline source-backed five-entry recipe, Body Text labels,
source shortcut values and Kbd glyphs. Its renderer still replaces content, not
owned option interaction. The source's no-op `on_open_change` is retained; this
Item acceptance does not upgrade the source-backed parent's controlled-refusal,
loading/ICU or global Layer behavior into full parent equivalence.

## Verification and scope

Focused Rust checks cover omitted/false/true combinations and owned attributes,
source-picker state/disabled identities, and local-parent compatibility. A private
36-combination state-resolution test distinguishes explicit false from omission;
that private matrix is not a separate compiled custom-provider proof. An owner-local
callback test separately checks click → item → parent → close and cancellation;
it exercises the shared activation function with metadata-only events, not a
separate compiled custom-provider or DOM conversion.

The compiled acceptance suite covers actual source-context state, independent
selection/highlight, unique IDs/active-descendant/query focus, current controlled
value callbacks, parent close requests exactly once, disabled/cancelled activation,
standalone no-keyboard behavior, scoped AX option selection and passive slots,
forwarded mount count, actual overflowing-list keyboard reveal with unchanged
outer-page offsets and hover scroll position, single-owner scrolling, and trusted mouse/touch cancellation
and release. Touch input is CDP emulation, not a physical device or screen reader.

The replay suite compares Basic, the actual inline Text/Kbd list and all eight
state-paint combinations in both schemes: six exact unchanged-RGBA comparisons
with unchanged 320x360 clip/geometry and 75-second process budget. This is an
independent offline source-derived HTML/CSS replay, not executed upstream React
paint. Neutral's pinned radius-inner is .375rem; the initial fixture incorrectly
used Core's 4px value and failed before being corrected against verified upstream
Neutral source. No tolerance, mask, comparator or trace relaxation is used.
All prior Group and Item assertions remain in the regression set.

Executed checks/fingerprints and the six-row acceptance receipt are recorded
before canonical closure. Full parent, manual speech/device/hydration, independent
React/full-page paint, complete theme/context/StyleX/ref equivalence and the
unrelated parent blockers remain open. Inventory credit is allowed only after
exact-head first-attempt push/PR CI, unchanged head/equal trees, confirmed merge,
fetched-main source revalidation and a separately verified integration ledger.

## Verified contribution publication

[#527](https://github.com/yuenshingyan/astryx-dioxus/pull/527) merged as
`7b41bb4797b2c302a7619c564d0c6728d7729937` after first-attempt exact-head push
and pull_request CI. Checked, proposed and actual trees are identical;
fetched-main ancestry, all24 changed contribution paths and the runtime/fixture
source fingerprint were revalidated before these ledger-only reporting updates.
[Publication proof](command-palette-item-integration.json) retains the exact runs
and hashes. Executed18 checks include1896 Rust/doc and53 bounded browser suites.
Six exact detail IDs are now checked, with unchanged wording;2229 remain open.
This separate ledger proposes219 →220 integrated,42 →41 outside, subject to its
own CI/merge gates. The full Item/parent checkbox and all listed limits stay open.
