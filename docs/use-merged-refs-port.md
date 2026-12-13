# useMergedRefs

Source: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`packages/core/src/hooks/useMergedRefs.{ts,doc.mjs,test.tsx}`,
`packages/core/src/utils/mergeRefs.ts`, and
`packages/cli/assets/templates/blocks/components/Hooks/useMergedRefsHookUsage.{tsx,doc.mjs}`.
There are no styles, tokens, or visual variants owned by the hook. Ref storage
and assignment remain under `src/utils/merge_refs.rs`; stable callback identity
and Dioxus lifetime handling remain under `src/hooks/use_merged_refs.rs`, matching
the separate upstream utility and hook owners. The Dioxus callback contract uses
`None` for cleanup, not a React callback's returned cleanup function. The general
variadic `mergeRefs` utility API is not claimed as ported by this contribution.

## Implemented

- `:01`: `use_merged_refs` takes six positional slots. Each can hold a `MountedRef`
  (object ref), a `MountedRefCallback`, or `None`. Each occupied slot receives
  the same `Rc<MountedData>`. On detach, object slots clear and callbacks receive
  `None`, where they can perform cleanup.
- `:02`: The returned callback is reused while each input has the same identity.
  On a change, the old inputs detach before the new inputs receive the already
  mounted element. Dioxus's `onmounted` does not fire again just because its
  listener changed, so the hook refreshes changed inputs after render.
- `:03`: **useMergedRefs — AutoGrowTextArea** in
  `examples/showcase/use_merged_refs.rs`: a caller focuses the textarea through
  a forwarded ref while the child measures and resizes it through an internal ref.
  Call the hook once per render and bind its result with
  `onmounted: move |event| merged(event)`. The upstream equivalent is to call
  `useMergedRefs` instead of `mergeRefs(...)` inline in JSX; a fresh merge on
  every render causes unnecessary detach/attach. Keep each input identity stable
  (for example, store it with `use_hook`). Put the hook in the component that owns
  the element's mount lifetime; conditionally render or key that component, not
  just the native element inside it. SSR does not populate refs.

## Verification

- `tests/use_merged_refs.rs` checks six mixed inputs against the same mounted
  element, then changes a callback, changes an object ref, and clears a slot in
  separate renders. It checks callback identity and notifications at each step,
  cleanup on drop, and the named example's SSR markup. The harness rerenders
  the hook's own Dioxus scope, not the framework's root wrapper.
- `tests/use_merged_refs.browser.mjs` uses `SHOWCASE_URL`, the root preview URL
  for `dx serve --example showcase --web`. The demo is mounted in
  `examples/showcase.rs` at `#use-merged-refs-examples`. The suite checks
  forwarded focus, internal measurement as the textarea grows and shrinks, no
  ref churn on a count-only rerender, ref swapping on the same node, and
  removal/remount.
- The saved queue result at `f8e2af30` reports both Rust tests passing and the
  browser suite failing before the demo was registered and the URL variable was
  aligned with the runner. The coordinator reruns both suites on the
  combined branch and records results in `shared-wiring-recovery.json`. The new
  stale-callback assertion also verifies that an obsolete mount handler cannot
  replace the current refs. The browser suite verifies behavior, not appearance of the
  demo's surrounding layout; the hook itself has no visual output.
