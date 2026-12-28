# useIcon bounded port

Published in [#510](https://github.com/yuenshingyan/astryx-dioxus/pull/510), merge
`ec156d6d0644f3ebbc44fdabc89d9cdacb0c8e10`. Both first-attempt exact-head CI
events, unchanged head, checked/proposed/actual tree equality and fetched-main
ancestry passed. [Integration proof](use-icon-integration.json) records
**217 → 218**. Five details are checked; full parent remains open. All 18 isolated
checks passed: 55 related SSR, 80 library tests (87 locally), 22 docs, seven
browsers and strict tooling. No full-parent,
Theme/Icon, hydration, physical-device, speech or independent React-paint gate
is closed by these bounded contracts.

Source: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Icon/useIcon.{ts,doc.mjs}`, `Icon/Icon.doc.mjs`,
`theme/{useTheme.ts,themeRegistry.ts}`, and the CLI-owned
`Icon/useIconHookUsage.{tsx,doc.mjs}`. Seven files were fetched and byte/Git-blob
verified. The saved older Icon bridge `222bc1cc5` was inspected during row-status
recovery, not restored over current Theme ownership. Earlier assignment histories
and failed/applied outcomes remain unchanged.

## Lookup and ownership

`use_icon(name)` returns raw artwork with no size/color DOM wrapper. The 29
built-ins remain decorative 1em/currentColor SVGs. Open namespaced keys such as
`richtext:bold` share the same lookup; unknown keys render nothing. A renderer
receives medium size and variant None, and intentional empty artwork is final.
Use `Icon` for another size, color or accessible name; the existing public
`IconSource` enum is now re-exported alongside it.

Resolution is the nearest provider's actual definition, otherwise the explicitly
registered theme named by `html[data-astryx-theme]`, then global overrides, then
built-in defaults. A provider with no matching entry falls through to globals,
not an unrelated outer or document-root definition. Same-name provider identity
is independent of registry replacement.

The new server-safe registry stays under `theme/theme_registry.rs`:
`register_theme(ThemeName)` replaces a name; `get_registered_theme` returns a clone;
`get_registered_themes` returns a detached snapshot. ThemeName still contains
Send/Sync-safe pure factory pointers. Registration is explicit at initialization
and does not mutate mounted providers, select the document root, notify renderers
or automatically register builders/providers. Ordinary caller rerenders see new
registrations. Theme's bounded root attribute lifecycle is described in
[Theme port notes](theme-port.md#bounded-root-lifecycle). Node/closure Theme entries,
inherited definitions, application variants and component slots remain open.

## Call-site and resource compatibility

Provider/unscoped artwork still resolves at the call site. Retaining a returned
node does not retain a disposed provider Signal, nor change its meaning when it
is later placed under a different provider. Calls outside a runtime/current scope
retain global/default behavior. Callback construction inserts no hooks into the
caller's event scope.

Only a context-free, scoped call returns a private transparent component that
owns root observation. It adds no DOM wrapper. The caller's render generation is
forwarded so normal caller rerenders re-evaluate a same-name global/root lookup,
without key changes or remounting. Provider snapshots remain direct artwork.
`Icon` allocates its lookup hook slots consistently and disables observation for
direct artwork/providers; named/direct changes do not reorder hook state.

Observation reuses the theme owner's existing shared/refcounted root-name
MutationObserver. It starts only for root consumers; direct/provider-only trees
create none. Disabling or removing a consumer sends shutdown and cancels its
receiver. The last subscriber disconnects the observer. SSR has no document
root, so it uses provider/global/default artwork rather than guessing a root name.

## Source recipe and executed evidence

The actual **useIcon — Status Row** recipe has Current theme and Theme with its
own status icons groups, each with Passed, Flaky and Failed. Layout uses shared
HStack/VStack/Text, gaps 4/2/1 and matching effective mode. Override artwork is
actual Heroicons React **2.2.0** CheckBadge, ExclamationCircle and NoSymbol, not
registry aliases or stand-ins. The published npm tarball's SHA-512 integrity and
all three source hashes were verified; fixture source is preserved under
`tests/fixtures/use-icon/`. No runtime dependency was added.

Focused SSR/native checks preserve the earlier assertion union and add:

- Exact pinned structures for all 29 defaults and all three actual package
  glyphs, raw DOM anatomy, inherited sizes/paint, medium factory requests and
  intentional empty/unregistered extension output.
- Provider/root/global/default precedence; missing/empty/unknown root names;
  live root changes; replacement registration and caller refresh; unchanged SVG
  identity and observer creation counts across ordinary renders.
- Callback lookup at its provider/root call site even when the node is placed
  elsewhere, retained provider output after scope disposal, and exact fallback
  output after runtime disposal.
- One shared observer for multiple consumers, no observers for direct/provider
  paths, named/direct transitions, queued mutations with disable/unmount, final
  disconnect, no surviving subscriptions and fresh remount results.
- Source recipe DOM text, scoped AX text without duplicate image names, exact
  published glyph trees, inherited 20px/RGB paint and recipe owner removal.

The first compile found a missing explicit Dioxus `generation` import; a fixture
also needed the existing IconSource enum exported. The first inheritance probe
set color above a Theme's own foreground; moving the diagnostic to the actual
inner text container preserves the exact RGB assertion and source hierarchy.
Original failures and read-only review findings remain recorded. Reviews prompted
additional identity, callback, disposal and rapid-transition assertions.

All pixel comparators, tolerances, suite budgets and existing source assertions
remain intact. Structural/package evidence is not independently executed React
paint; CDP input and scoped AX are not physical devices or speech. Full parent,
root synchronization/cross-copy, broader Theme/Icon and hydration gates remain
open. TopNavMenu Basic and unrelated ButtonGroup/ProgressBar failures remain
unresolved; their waivers are not reused. No suppression, dependency, automatic
retry, queue dispatch or hold release is included.
