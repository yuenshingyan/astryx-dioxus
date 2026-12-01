# Queue recovery

The completed run left 207 applied assignments, 50 failed assignments, and
four held assignments. An applied assignment is not a checklist closure.
Recover saved work before clearing a failed result or creating another task.

## Verified recoveries

- List Item: `e0454060` recovers the saved showcase patch `6175572b`. The
  prior failure was disk exhaustion. The WASM examples build, focused Rust
  tests, and Chrome passed. The Basic recipe is verified, but the three other
  recipes still lack interactive states.
- Input Status Icon and Interactive Role: `46dddd8a` recovers `9a149e16` and
  the series ending at `efb1e40b`. The missing showcase registrations are in
  place. The WASM examples build, eight focused Rust tests, and both Chrome
  suites passed. Manual accessibility and visual comparisons remain open.

## Next saved contributions to review

| Saved tip | First issue to resolve |
| --- | --- |
| `5f515bbc` (`useTranslator`) | Register and mount `UseTranslatorExamples` in `examples/showcase.rs`. |
| `30d7a3c6` (`useInputContainer`) | Register and mount `UseInputContainerExamples` in `examples/showcase.rs`. |
| `5db48c01` (`useClickableContainer`) | Register the saved showcase before evaluating browser behavior. |
| `629b42e3` (`useResizable`) | Register the saved showcase. Keep the resize and geometry assertions. |
| `131be302` (`useMergedRefs`) | Register the saved showcase and use the correct preview URL. |
| `36bb9961` (`useHotkeys`) | Register the saved showcase and rerun the browser suite. The repair worker was terminated. |
| `e4f10771` (`useTruncation`) | Wire the saved fixture into the Text showcase. Investigate the existing Text assertion and remaining hook issues. |
| `c105df66` (`useTablePagination`) | Review the public `TablePlugins` change before updating existing literals in the infinite-scroll example and tests. |

These are recovery candidates, not verified patches. Keep their results until
verification passes. For assertion failures that also affect an existing
suite, run that suite against the unchanged baseline before changing the test.

## Terminated workers

Eighteen records contain only `worker exited with code 143` and have no saved
patch from that run. Markdown and Table have stale worktree registrations that
point to base commits. Review other historical work before reassigning them.
Replace termination-only results with narrowly scoped follow-ups only after
checking the current implementation. If a worker was terminated during repair,
retain the preceding test failure and any saved worktree.
