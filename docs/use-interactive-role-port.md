# useInteractiveRole port

Reference: [Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), specifically `packages/core/src/hooks/useInteractiveRole.{ts,doc.mjs}`, `packages/core/src/InteractiveRoleContext/InteractiveRoleContext.{ts,test.tsx}`, and the `useInteractiveRoleHookUsage.{tsx,doc.mjs}` template under `packages/cli/assets/templates/blocks/components/Hooks/`.

## Existing behavior — verification only

- **01–03:** The Rust hook already resolves `Link`, `Button`, or `Inert`, in the order enabled `href` → click handler → nearest interactive-role context → inert. The existing API takes presence flags and an explicit `is_disabled`; callers pass `false` for the upstream default. When `true`, only the local `href` is ignored. This does not disable the returned button or nullify an explicitly inherited role; rendering and suppression of disabled interaction belong to the consumer. No resolver behavior changed.
- **04:** Automatic Popover triggers already provide `Button` context to their children. Token (and the local Link) already calls the hook. The upstream hook documentation also lists Thumbnail, Item, and ClickableCard as consumers, but their implementations at the pinned revision do not call the hook directly; neither do the current Rust ports. The role chooser has no independent size or color variants.

## Added coverage

- `examples/showcase/use_interactive_role.rs`: **useInteractiveRole — One Tile, Four Roles**, with an offline fragment link, an action with a visible count, an automatic Popover trigger without an explicit handler, and plain content. The Card wraps the native control so it does not put a block element inside the button.
- `tests/use_interactive_role.rs`: SSR assertions for all return alternatives, precedence, disabled href fallbacks, nearest/cleared contexts, and the example's native tags and attributes. Coordinator command: `cargo test --locked --test use_interactive_role`.
- `tests/use_interactive_role.browser.mjs`: after showcase registration, covers focus and keyboard activation, the inert tile not taking focus, Popover ARIA/open/close, Enter following the native link, and middle-click opening a separate tab without navigating the opener. Coordinator command against its CDP and showcase: `SHOWCASE_URL=<local-showcase-url> node tests/use_interactive_role.browser.mjs`.

Recovery mounted the example in `examples/showcase.rs`. Rust formatting, the WASM examples build, both focused Rust tests, and the Chrome suite passed. The middle-click test also checks that the pointer hits the anchor and that the destination differs from the starting URL. Manual review remains open for the tile layout and light/dark focus cues against upstream, and for browser/platform and screen reader behavior beyond the Chrome assertions.

## Blocked / out of scope

- The pinned hook docs mention DropdownMenu context, but the pinned `packages/core/src/DropdownMenu/DropdownMenu.tsx` uses an explicit `renderTrigger` API and does not provide `InteractiveRoleContext`. The Rust `src/dropdown_menu/component.rs` similarly uses explicit `render_trigger` bindings. If the checklist requires automatic role context for DropdownMenu, reconcile this discrepancy before changing that out-of-scope component. Do not infer changes to `src/thumbnail/component.rs`, `src/item/component.rs`, or `src/clickable_card/clickable_card.rs` merely from the upstream related-component list.
