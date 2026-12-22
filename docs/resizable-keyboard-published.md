# Resizable keyboard lifecycle: verified publication

#539 is committed, pushed and merged from fetched public main, without private
coordinator ancestry.

- Head: `a83e8c6493bead23c582f9ace054bffd9b90e91b`
- Merge/fetched main: `8b9523e805ab39585c0b6456ae1b865322f4ab05`
- Push CI51010396091 and PR CI51010410250: success, attempt1, exact head.
- Checked/proposed/actual tree: `c76f67cc798bc543f015c4fc607f366eb42611c0`
- All10 paths and every fingerprint in the unchanged public receipt revalidated
  from merge objects. Published worktree clean, no ledger path changed.

Handled keyboard steps now start/move/end, including delta0 snap endpoints.
Bounded move callbacks precede ending collapse and source final save; expansion
restores pre-step size. Home/configured End use steps, unbounded End and collapsed
shrink remain no step. Collapsed Home below threshold is a step with no report and
one final save. Enter stays direct, saving before callbacks. Legacy/configured
APIs, axis-only key and modifier/tab-stop adaptation remain unchanged.

Executed1969 Rust/rustdoc cases, zero failures/ignored;8 browsers (keyboard,
gesture, configured single, selection, sizing, basis, ResizeHandle, LayoutPanel);
51 runner/54 planning tests; strict native/WASM Clippy, no-default/WASM checks,
bundles/format/index/queue. New fixture checks15 trusted keys and exact real
storage/callback timelines. Synthetic caller-callback markers are not trusted
input evidence. Independent STATIC review found no scoped blocker, not separate
execution. No new validation failures, suppressions, retries or budget changes.

Eleven pinned keyDown/helper cases replayed with a spy model boundary using
existing Node builtin stripping. This is dispatcher-operation evidence only,
not whole factory/DOM/React/velocity/motion/callback/storage execution.
Evidence: `.git/astryx-evidence/resize-gesture-semantics-10056e11/`.

Public221/261,40 outside,2221 open details,68 bounded accepted remain. Public267
tasks,0 eligible,263 held; private18 historical results/reports byte-preserved.
No requirement/hold/component acceptance credit. TopNav failure remains untouched.
Physical pointer coordinate selection matches inspected pinned resizeGesture;
do not invent a writing-mode correction from prose. Full cross-axis/keyboard,
pointer/velocity/snap carry/rubber-band/body cursor, refs/multi-region/pane/motion/
observation/warnings/ARIA/snap-order/parent/device/speech/hydration remain open.

## Next dependency-sized work

Remaining ResizeHandle/useResizable closures depend on authentic motion/pane
infrastructure, not more isolated input fixes. Reuse the already-applied
`docs/prerequisite-reviews/createAnimator.json` and its saved-work findings:
de15c045/ce569aa2/81a55128 are audits, no hidden runtime engine. That review names
motion-owned analytic/role/reduction/presentation/clock/cleanup prerequisites and
warns the earlier short file list is not a complete transitive inventory.

Next: recover the original shared motion foundation with its original owners and
existing dependencies, after reading the complete required source closure. This
is implementation preparation, not a rerun/replacement prerequisite review or
queue release. Do not make recipe-local fake motion engines or substitute a
requestAnimationFrame approximation for compositor/presentation semantics.
Preserve existing theme timing/ProgressBar consumers. Rust/DOM public factory
bridge, new dependencies or ownership changes remain concrete approval boundaries
when actually required. No motion implementation has started or been accepted.
