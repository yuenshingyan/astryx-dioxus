# Static Typeahead source prerequisite

Pinned source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`packages/core/src/Typeahead/createStaticSource.ts` and `types.ts`. These files
were downloaded at the pin and their Git blobs verified in the Group parent
source audit. The utility remains under its Typeahead owner.

`create_static_source` and `create_static_source_with_options` construct a pure,
cloneable `StaticTypeaheadSource` outside a Dioxus runtime. `bootstrap()` returns
all entries; `search()` uses lowercase substring matching with the source's
JavaScript trim set (including FEFF, excluding NEL). Optional keyword extraction
runs only after a label miss, never for bootstrap or blank search. Order,
duplicate IDs, disabled state, groups, descriptions and custom elements are
retained; consumer validation/deduplication remains consumer-owned.

## Compatible adapter

The existing `TypeaheadSearchSource` enum and component signatures are unchanged.
Its callback representation requires a Dioxus owner, while the upstream factory
is callable without a renderer. Rather than adding a breaking enum variant or
silently requiring a runtime at construction, the pure source exposes
`try_into_search_source()`. Call that method within a component, retain its result
with `use_hook`, and pass the adapted source to `TypeaheadWithOptions`. Missing
runtime or component scope returns `StaticSourceScopeError`, not a panic. The
callbacks have the lifetime of that component scope. This is an explicit Rust
adapter, not a claim of identical JavaScript object/array reference identity.
The Rust utility accepts the existing `TypeaheadOption`, not arbitrary generic
JavaScript objects. Cloned options retain their existing element allocation.

The showcase and isolated `static_source` example demonstrate keyword lookup,
disabled metadata, retained source identity across renders and a real owner
remount. The browser test distinguishes trusted input/keyboard/pointer delivery
from programmatic focus and fixture-control activation. This is a prerequisite,
not the missing source-backed CommandPalette parent, Group canonical closure,
or independent React paint/device/speech/hydration acceptance. Queue holds,
inventory and historical outcomes do not advance.

## Development evidence

The initial test compared independently constructed Dioxus elements and failed
allocation-sensitive option equality. It now compares bootstrap against the
actual original input clone, retaining the element-identity assertion. The
original failure is retained under `.git/astryx-evidence/static-source-635ad889/`.
No production comparator, retry, suppression, budget or dependency change was
used to resolve that fixture mistake.
