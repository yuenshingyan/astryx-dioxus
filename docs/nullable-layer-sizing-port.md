# Nullable layer sizing: approved local recovery

Base: `27b9cd1c8ea6d5cf5c26dc31faee229e91b7dc1b`.
The user approved the public sizing representation proposal with **“ok”**.
Only that proposal is implemented; the [context owner audit](layer-context-owner-audit.md)
remains historical source evidence, not approval for its other API/ownership work.

## API and behavior

```text
SizeContext(pub Signal<Option<ElementSize>>)
IconDefaultSizeContext(pub Signal<Option<IconSize>>)
```

The public `ButtonSizeContext` alias changes with SizeContext. Direct constructors
and writes now use `Some(size)` for a concrete value or `None` for no inherited
default. Direct readers handle `Option`, rather than treating Medium as absence.

For example, replace `SizeContext(Signal::new(ElementSize::Small))` with
`SizeContext(Signal::new(Some(ElementSize::Small)))`; replace direct inherited
reads using `.map(|context| (context.0)())` with `.and_then(...)` when flattening
both an absent provider and a present `None` into no inherited size. Do the same
for IconDefaultSizeContext. A caller with its own fallback can use
`inherited.unwrap_or(its_default)`.

`SizeProvider(size: ElementSize)` and
`IconDefaultSizeProvider(size: IconSize)` keep their prop types and publish
`Some(size)`. `use_size` and `use_icon_size` keep their existing return types:
explicit size wins, then nearest concrete inherited value, then Medium. A nearest
`None` does not fall through to an ancestor; explicit `Some(Medium)` remains a
real inherited value. No new custom-default overload is claimed for use_size.

LayerContentBoundary provides `None` for these two owners, matching the pinned
factory defaults in `SizeContext/SizeContext.ts` and
`Icon/IconDefaultSizeContext.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Other resets and hook order are unchanged.
Contexts remain with their original owners; no private mask, wrapper protocol,
new registry, renderer/fallback, merged environment or dependency was added.
Legacy compatibility adapters still establish concrete provider values when used.

## Verification and retained failure

Five focused regression tests cover raw absence versus Medium, actual showcase,
helper-only signal subscriptions, independent Some/None writes, the public alias,
explicit precedence, concrete-parent masking, nested/inner/sibling isolation,
unchanged mounts/headless providers and legacy adapter/group transitions.
Existing tests retain all assertions; direct readers only change their flattening.

The new showcase/browser fixture checks raw values and caller-specific fallbacks,
actual Button/Icon sizing at every change, parent/inner updates, nested boundaries,
and retained input value/focus and DOM identity. Parent controls are activated
programmatically to separate retention from a real button's focus transfer;
text entry uses CDP input. This is desktop Chrome evidence, not physical hardware.

Passed: **95 focused Rust tests across 18 targets, 77 library units, 22 doctests,
21 browser suites, strict focused Clippy, no-default library, showcase WASM,
format/CSS, plan/index validation and 27 planning regressions**.
Read-only static review found no concrete in-scope defect; its four meaningful
test gaps were addressed before final checks. Static review is not runtime proof.

**One additional unchanged browser suite failed:** ButtonGroup's neighbour
half-gap touch assertion at `tests/button_group.browser.mjs:266`. The same
assertion failed on untouched base `27b9cd1c`, using an isolated target directory,
fresh preview/Chrome and a runtime marker confirming no new sizing fixture.
The baseline worktree remained clean. This establishes a pre-existing failure,
not its cause. It is unresolved and was not retried into a pass. No assertion,
comparator, 75-second browser budget or retry policy changed. The initial icon
suite was not reached after that failure; it passed in the subsequent independent
21-suite verification batch. Details and hashes are in the
[receipt](prerequisite-implementation/nullable-layer-sizing.json).

## Remaining gates

Subsequent local work addresses [private divider/metadata absence](layer-divider-metadata-defaults-port.md)
without changing public props. The remaining-gate list below records this sizing
checkpoint; the newer receipt supersedes only that narrow default-representation gap.

The historical audit's two sizing default mismatches are addressed, not its full
registry/default matrix. LayoutDivider/MetadataList nullability, 23 missing
counterparts, shared-owner over-resets, InputGroup membership, absent owner/consumer
contracts, late import/cross-copy identity, hydration, Popover geometry/boundary,
full renderer/fallback ownership and other public-API decisions remain open.
No parent requirement or checklist is closed; fourteen research results and
253 held tasks are preserved. Independent upstream paint, cross-engine/hardware,
actual speech and full CI remain separate. Full local Rust/all-target Clippy and
remote CI were not run. Historical ProgressBar budget failure is unchanged.

Work is local only: no push, merge, queue dispatch or hold release.
