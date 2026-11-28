# LayoutHeader port

`LayoutHeader` renders a non-shrinking outer `div` and a centered inner content box. Height, caller styling, native attributes, and mounted callbacks target the outer band. Numeric and ordinary CSS heights use the existing height declaration, and CSS-wide keywords apply to `height` itself rather than to a custom property. Caller styles still win through the existing cascade. `dioxus::events::onmounted` in `attributes` is the Dioxus root-ref adapter. No landmark is added by default, and a forwarded `aria-label` takes precedence over `label` with only one attribute emitted.

The logical block-end divider uses `--color-border`. An explicit choice overrides the Layout default, which stops at `LayerContentBoundary`. Reflected `data-divider` stays component-owned; the neighboring spacing collapse is already implemented by Layout/LayoutContent, not by the header. The inner wrapper consumes Layout's width and inset variables, publishes its applied padding, and only grants block bleed to eligible direct edge children. A per-edge block-end override wins over uniform padding, including when set to zero. For an intrinsic-height header, zero docks the last in-flow child's edge against the divider's inner edge; it does not distribute extra space in a separately fixed-height header.

## Pinned source and showcase

Git blob checks against the exact tree at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:

| Source | Git blob |
| --- | --- |
| `Layout/LayoutHeader.tsx` | `c1f8e356e5bf1b5c0eed85cb20c499a18e484a35` |
| `Layout/LayoutHeader.doc.mjs` | `9b3b574f57c989966056d55ac0d13dda316c928c` |
| `LayoutHeader.spec.md` | `5716d7a8609b4f4b9fe1e1efed48f974470f029c` |
| `LayoutHeaderShowcase.tsx` / `.doc.mjs` | `e3fd0738ce1317ab9086e7d2bc687d49b780ff2e` / `32a286f47dd9bbb46fe73e2ac210a839bf4e23b7` |
| `LayoutHeaderWithActions.tsx` / `.doc.mjs` | `8ff79f3fa5b14a95985525f977b2e50058c92f7e` / `8d6e219cc1abe9173e23a5124e781753ee09eccf` |

Both patterns now use real `Layout` fill and `LayoutContent` scroll slots in 400px-wide, max-100%, 16:9 preview frames. Showcase includes Export and New Item in an action group, the 140px divided start panel, and the divided footer; With Actions has a single direct New Item action and no side or footer slot. Both retain the source's muted Cards and exact action messages. The preview uses a caller-managed standalone `Toast` outside the frame, not a port of `useToast`/ToastHost, stacking, animation, or timeout policy.

## Integrator verification and closure

The previous Chrome checkpoint verified the earlier mock arrangements and one action, plus computed inset, cap, bleed, and logical-border values. It did not verify current slot composition, AX, or raster parity. Focused Rust coverage exercises default markup, native label and reflected-divider precedence, actual Layout divider defaults and layer isolation, padding inputs, height serialization, and virtual DOM listener targets. All seven focused Rust tests passed and the native showcase test target compiled through `cargo-slot test --locked --test layout_header --example showcase`. Formatting, the CSS bundle check, and the browser script's syntax check passed. These checks do not prove live mounting, paint, or speech.

Run the existing focused scenario on the integrated showcase under the shared browser lock:

```sh
SHOWCASE_URL=http://127.0.0.1:8124 node tests/layout_header.browser.mjs
```

- Verify the exact two slot arrangements and all three keyboard-activated messages. The probe adds temporary overflow to the source's empty cards and checks that only the content scrolls while the header stays put. Observe focus and announcements with assistive technology separately.
- Confirm native mounted-root identity, bubbled activation, the explicitly named region, and absence of an inferred landmark in Chrome AX. Compare themed divider paint, no-divider spacing collapse and its nested Layout reset, centered capped width, published versus applied insets in a Section, full bleed, real docking at zero, CSS `inherit`, and the vertical logical border. Compare both exact-pin templates at matched viewport, font, theme/mode and direction, including a narrow frame; the automated geometry checks are not the visual comparison. Check another supported engine and record manual landmark/keyboard/screen-reader results.
- A context-only `LayerContentBoundary` proves divider-default isolation, not CSS surface isolation. Full automatic inset evidence in Dialog, Drawer and BottomSheet requires those shared owners' DOM-root reset and padding publication. The shared Toast host is needed for exact template notification parity unless the standalone adaptation is accepted. Neither gate should be worked around in LayoutHeader; no public API, dependency, diagnostic, or cascade-order change is required for the local work.

No new browser, preview, or WASM run was performed here. The detailed items and parent remain open pending integrated evidence and the shared gates above.
