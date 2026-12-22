# Resizable selection lifecycle: verified publication

#536 is committed, pushed and merged from fetched public main, without private
coordinator ancestry.

- Head: `df65e3f433e4ad9acf9ac25a030e47d5b7c817ee`
- Merge/fetched main: `ae452f227f69999d1e9df16209f899cca13e26b7`
- Push CI50975879128 and PR CI50975888701: both success, attempt1, exact head.
- Checked/proposed/actual tree: `6a98726a12608fca3047137b478acf9d2370d1a5`
- All12 changed paths and every implementation fingerprint in the unchanged
  public receipt revalidated from merge objects. Published worktree clean.

The fix separates pending/final default, chosen pixels and committed bounds.
Temporary1200px paint during hidden/zero/missing measurement cannot overwrite a
selection; new real bounds commit a clamp. Pending collapse/expand, caller choices
before measurement and snap-only reprojection retain the correct recorded value.
Private state/computation now live with the original factory owner; constants
with the model owner. Existing public types/options/root helpers/Eval wire remain.
No dependencies, JS/TS package installation, CSS or diagnostic suppression.

Executed:1951 Rust/rustdoc cases, zero failures/ignored;5 compiled browser suites
(selection, sizing, basis, ResizeHandle, LayoutPanel);48 runner/54 planning tests;
strict native/WASM Clippy, no-default/WASM checks and bundles/format/index/queue.
Independent STATIC review found no scoped blocker, not independent execution.
Two failed new-fixture evaluations (startup lookup and quoted selector syntax)
remain recorded. The corrected fixture passed without relaxing budgets/assertions.

Actual original observation/compute bodies were replayed verbatim after existing
Node built-in type stripping with actual original model/window-extent functions.
Seven manually supplied flows24 transitions match the tested Rust behavior. This
is a manual source compute-body replay, NOT original whole factory/React/DOM/
observer/gesture/storage/callback/pane/motion execution. Limits remain explicit.

Evidence: `.git/astryx-evidence/resize-selection-source-9b1aba50/`.
Private18 historical results/reports remain unchanged and separate. Public row
inventory remains221/261,40 outside,2221 open details and68 accepted bounded
ones; planning267 tasks,0 eligible,263 held. No ledger/hold/requirement closure.
Gesture-held basis, observation optimization, full config/ref/storage/controlled
collapse/callback/pane/motion and complete-parent/visual/device/speech/hydration
remain open, as do original warning/ARIA stand-in/inverted-range/snap-order parity.
TopNav's unrelated paint failure is untouched.

## Next consequential API decision

The original single configuration has persistence, initial/controlled collapse
and callbacks that the published ResizableOptions literal does not contain.
Adding fields to that literal would break callers. Ask approval for an additive
`UseResizableSingleConfig` and `use_resizable_single` entry point for those source
features, retaining the existing `use_resizable(ResizableOptions)` API and helpers.
Keep caller-ref, multi-region and motion interface decisions separate until their
actual requirements are known. No new config implementation has started.
