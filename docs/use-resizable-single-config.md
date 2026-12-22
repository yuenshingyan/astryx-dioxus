# Additive single-region configuration

The user approved this additive API after the concrete #536 follow-up request.
`use_resizable(ResizableOptions)` and its public option literals/root helpers and
Copy region contract remain available. No dependency or JS/TS package was added.

`UseResizableSingleConfig::new(options)` builds a single configuration through
`with_auto_save_id`, `with_collapse_control`, `with_on_size_change` and
`with_on_collapse_change`. Pass it to `use_resizable_single`. Fields are private
so later config recovery need not break existing literals. Rendering and
application operations remain caller-owned; this hook performs only the explicit
source storage contract and emits caller callbacks.

## Pinned behavior

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Resizable/{useResizable,createResizable,resizableModel}.ts`.
Provenance and a hash of the17-case original storage corpus are in
`tests/fixtures/resizable-single/source.json`.

- `ResizeCollapseControl::Uncontrolled { default_is_collapsed }` supplies an
  initial state. A saved collapse value wins. Initial values do not reapply on
  later renders.
- `ResizeCollapseControl::controlled(is_collapsed)` uses the source's initially
  expanded uncontrolled fallback. The `Controlled` variant also accepts a
  `default_is_collapsed` seed, retained if control is later released. Persistence
  wins over that seed, but never overrides the caller's current controlled value.
- Controlled collapse/expand/reopen requests report and do not change the
  caller's collapse value. The caller passes a new value to accept a request.
- Collapse reports collapse=true before size=0. Expand reports collapse=false
  when previously collapsed, then the expanded size—even if the owner keeps it
  collapsed. A valid resize reports the clamped/snapped selection, including an
  unchanged selection; a reopening request reports collapse=false first.
- Initialization, restoration, measurements and configuration corrections do not
  emit interaction callbacks. Handlers are read from the latest committed config
  and run after state/storage borrows are released, so they can inspect the region.

## Storage and cleanup

The key prefix is `astryx-resizable:`. Empty/absent IDs disable storage. The
existing wasm-bindgen dependency provides synchronous browser reads; native SSR
reads nothing. There is no async bootstrap race with an early caller selection.
No existing Eval message format or persisted JSON format is replaced.

The source formats are retained: a finite nonzero legacy number is an expanded
size with unknown collapse; legacy zero is collapsed with no selected size; a
current object supplies a positive finite size and/or collapse=true. The saved
expanded size survives collapse. Invalid JSON and unavailable/blocked/full
storage remain best-effort, without logging keys or stored content.

Temporary-basis paint and active drags do not write storage. A gesture guard
flushes the final selection on release/cancel/handle removal, and owner teardown
finishes an active gesture before disposal when its state remains available.
Disposed-signal checks avoid writes through dead scopes. Writes are deduplicated
by key/expanded-size/collapse, with no retry loop. A key change reads the new
record for source observation needs but does not replace an existing selection;
it writes the current state under the new key, as the pinned factory does.

## Executed verification

- 1961 Rust/rustdoc cases, no failures/ignored cases, including controlled ownership,
 persisted/default precedence, releasing control, real-basis/gesture save gates,
 legacy zero, key changes, deterministic SSR/no callbacks and legacy Copy API.
- Six compiled browser suites: single config, selection lifecycle, sizing, basis,
 ResizeHandle and LayoutPanel. The new fixture checks real localStorage migration,
 callback order/latest handler/read safety, controlled refusal and prop authority,
 trusted pointer write deferral/release/handle+owner teardown, a trusted key,
 key changes, pending-basis save gating and blocked storage.
- Production-JS storage functions match all17 cases from actual original model
 execution with only the external storage boundary mocked. The existing Node
 runtime stripped types directly; no compiler or package was installed. A quota
 failure and unavailable read are separately tested at that boundary.
- 49 runner/54 planning tests; strict native all-target/WASM Clippy, no-default and
 WASM examples; styles/runtime bundles, format/index/queue checks. Full fresh
 exact-head push and PR CI remain required before publication.

Retained failed evidence: the first source-oracle mock omitted the browser's
unqualified localStorage alias and produced invalid null expectations; the
production contract exposed it. The corrected mock supplies both browser aliases.
A pointer fixture initially assumed the separator root had width; source CSS
intentionally gives it zero width, so the corrected fixture uses and asserts the
actual grab-band bounds. No production CSS or comparator changed. A combined
600-second local command also interrupted native tests; that incomplete run was
not passed, and independent standalone checks completed within their own limits.

## Unchanged limits

This is not a full useResizable/ResizeHandle/factory closure. Caller refs,
multi-region forms, gesture-held basis/complete gesture semantics, pane lending,
motion, observation optimization, original warnings/ARIA stand-in/inverted-range/
snap-order, full visual/physical-device/speech/hydration and parent gates remain
open. No requirement box, queue hold or inventory row changes. Main remains
221/261 with2221 open details and68 bounded accepted details. Historical outcomes,
TopNav's paint failure and all existing capture/CI budgets are untouched.
