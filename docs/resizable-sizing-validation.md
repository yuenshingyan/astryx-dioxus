# Resizable sizing validation recovery

This is a source-backed production correction, not full useResizable/ResizeHandle
acceptance. No checklist entry, queue hold or inventory row is closed.

## Source and original execution

Pin: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Resizable/utils.ts` and `Resizable/resizableModel.ts`.
`tests/fixtures/resizable-sizing/source.json` records Git-blob/SHA256 provenance
and original execution results. The existing Node runtime's built-in type
stripping executed the **raw pinned model** directly: 25 parsing cases, 5 resolution
cases and4 invalid/infinite maximum cases. No TypeScript compiler, JS/TS package,
new dependency or installation was used. This is actual original pure-model
execution, not original React UI, physical-device or hydration evidence.

## Corrections

- Exact ASCII decimal `Npx` and `N%` parsing through `ResizeSize::from_str` returns
  a category-based error. No whitespace, exponent, sign, compound expression,
  leading/trailing decimal point or percentage above100 is accepted.
- Pixel values retain fractions. Percentages round against the basis **before**
  their single pixel floor/ceiling, as the original `toPixels` function does.
- Nonnegative finite numeric validation uses the original role fallbacks:250px
  default,50px minimum, unbounded maximum. In particular, positive infinity no
  longer collapses a maximum and the region to zero.
- Invalid numeric constructors and invalid percentage limits do not turn into
  valid zero sizes. Negative zero is formatted as ordinary zero.
- Resolved-state equality prevents an unchanged fallback from feeding a
  render/effect loop when an external options value is NaN.

## Compatibility and ownership

Existing `ResizableOptions` literal fields, enum identity/definition paths,
crate-root `pixel` and optional-bound `percent` signatures remain unchanged.
`From<f64>`, `From<i32>`, `From<u32>` and `FromStr` are additive.
The new public `resizable::utils` subpath follows the original owner and requires
one `ResizePercentLimit` argument; neither/both bounds cannot be represented.
Use `"40%".parse::<ResizeSize>()` for an atomic unbounded percentage; the legacy
root `percent(40.0, None)` remains available. There are no serialized-wire, CSS,
dependency, storage or callback-protocol changes. Parsing/resolution live with
`resizable_model`, not under ResizeHandle or a catch-all shared module.

## Executed checks

- 1943 Rust/rustdoc tests; 0 failures/ignored cases, including strict-subpath
 compile-fail examples, exact grammar, role fallback and fractional/rounded sizes.
- Four compiled browser suites: sizing, basis measurement, ResizeHandle and
 LayoutPanel. The new sizing fixture proves a real1400px unbounded pane/ARIA,
 trusted End/End/Home/ArrowRight behavior, NaN/invalid fallback without a render
 loop, viewport updates, native-basis rounding33→34 and fractional172.5px output.
 The selection button uses imperative caller resize, not trusted-pointer proof.
- 47 contribution-runner and 54 planning tests; strict native all-target and WASM
 example Clippy; no-default library/WASM example checks; format/bundle/index/queue
 checks. Full fresh exact-head push and PR CI remain required before merge.

The saved65973c sizing helper tests and matching-direction/default/floor/ceiling
SSR assertions were recovered/reconciled rather than treating their descriptions
as missing work. The union retains saved parser rejection cases. The saved
no-tabstop assertion for a mismatched disabled handle conflicts with the pinned
and current separator behavior; it was not restored or used to change the
existing disabled focusability contract. The full saved mixed showcase/config
suite is not claimed as executed.

## Remaining gates

This does not supply storage/persistence, temporary-basis versus committed
selection policy, all dynamic configuration/ref handling, controlled collapse,
callbacks, pane lending/motion or original development-warning parity. Full
component paint, device/speech/hydration and complete-parent acceptance remain
open. Existing TopNav paint failures, historical outcomes and queue holds are
untouched. No tolerance, comparator, capture budget or diagnostic suppression was
added. Public inventory remains221/261 with2221 open details.
