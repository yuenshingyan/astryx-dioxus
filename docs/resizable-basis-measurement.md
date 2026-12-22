# Resizable basis measurement correction

This fixes an existing sizing bug under the Resizable owner, not the complete
ResizeHandle/useResizable recovery. Public APIs, option literals and the boolean
Eval configuration wire remain unchanged. No dependency or CSS change is added.

## Pinned source contract

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Resizable/resizableModel.ts::measureContentBox`,
`Resizable/createResizable.ts::readViewportBasis` and
`utils/sharedResizeObserver.ts::observeResize`.
Git-blob and SHA256 provenance is retained in
`tests/fixtures/resizable-basis/source.json`.

- A native ResizeObserver entry supplies logical `inlineSize`/`blockSize` from
  its first content-box fragment, including fractional measurements.
- Registration's synthetic entry follows the original physical client-size
  minus padding fallback. It is not silently changed into a writing-mode-aware
  fallback; native entries provide logical axes afterwards.
- Without a supplied container, both directions retain the released viewport
  **width** basis. Vertical direction does not select window height.
- Positive finite basis values are delivered once per change. Missing/zero or
  invalid measurements deliver no real basis. Existing RegionState behavior
  after a lost measurement is not changed in this slice.

Previously the port always read physical clientWidth/clientHeight, included
padding, and used window height for a vertical viewport percentage. A padded
160px content box could therefore select100px rather than80px for a50% default.

## Implementation and ownership

`src/resizable/resizable_model.js` owns the source measurement primitive.
`measure_resize_basis.js` retains the existing ID/viewport adapter and composes
with the existing, independently owned shared resize observer. Subscription
replacement/unmount removes only the hook's registration, not peer subscribers.
An unchanged ID target does not overwrite a native logical result with another
synthetic physical fallback. Stale-target and stopped-controller callbacks cannot
publish later measurements. Existing Rust generation checks remain intact.

## Verification scope

`resize_basis_measurement` has a dedicated compiled example, SSR tests and browser
suite. Production-JS boundary tests separately exercise native-entry precedence,
registration fallback, pooled subscriptions, stale delivery, ID replacement,
missing native observer support, finite validation and cleanup.

The browser compares the pinned reference function and production primitive
against the same real DOM and native ResizeObserver entries. It checks padded
content/border boxes, vertical writing mode and fractions; mounted percentage
values20/125, actual pane125→135 after a trusted key; width-based viewport values
on both axes; one-time defaults and a user-selected93px after basis changes; late
ID attachment/replacement; native observer and viewport-listener cleanup; peer
subscription isolation and owner remount. Existing ResizeHandle and LayoutPanel
browser regressions remain in the selected check union.

The initial boundary-harness attempt awaited an arbitrary microtask and raced
registration. It was corrected to await the controller's second receive call;
that failed outcome is preserved, not claimed as a product failure or pass.

## Unchanged remaining gates

No requirement box, implementation hold, component-row inventory or full parent
is closed. Sizing-string/Infinity validation, rounding, caller refs, temporary
1200px paint versus committed selection, persistence, controlled collapse,
callbacks, pane lending and motion remain separate Resizable-owned recovery work.
The pinned registration fallback's physical-axis behavior is explicitly retained.
This is functional measurement verification, not full UI paint, physical-device,
speech, cross-browser or hydration acceptance. TopNav's unrelated20-pixel failure
is untouched. Full existing exact-head CI remains required before publication.
