# ChatComposerTokenElement checkpoint

The inline wrapper delegates structured tokens to Badge and renders custom tokens through their supplied callback. It preserves the exact serialized value, keeps the wrapper noneditable, and adds no role or tab stop. Caller attributes reach the root without overriding the serialization markers or editability.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Chat/ChatComposerInput.tsx`, `packages/core/src/Chat/ChatComposerTokenElement.doc.mjs`, `docs/specs/components/Chat/ChatComposerTokenElement.spec.md`, and `packages/core/src/Badge/Badge.doc.mjs`. The token element doc has a playground default but no named inline examples or templates. The standalone showcase adapts the separate `BadgeToken` and `CustomToken` Storybook stories.

- **01–02 — Implemented.** `ChatComposerToken::badge` accepts optional variant and icon values without changing the existing enum variants. Omitting the variant uses Badge's neutral default. Explicit variants remain Badge-owned: `neutral`, `info`, `success`, `warning`, `error`, `blue`, `cyan`, `green`, `orange`, `pink`, `purple`, `red`, `teal`, `yellow`. Badge's own theme extension seam is unchanged. There is no token-specific size or orientation API.
- **03 — Standalone implementation already present.** The noneditable span carries `data-astryx-token` and the exact `data-astryx-token-value`. Its alignment matches the pinned source, and the marker names match what the pinned composer serializer reads.

## Verification only

- `tests/chat_composer_token_element.rs` checks omitted variant → neutral, every documented variant on the delegated Badge, optional icon passthrough, marker precedence, and custom content without a Badge variant.
- `tests/chat_composer_token_element.browser.mjs` checks both live chips are standalone noneditable spans with exact markers and distinct visible labels. In an editable test host the same markup stays noneditable and the pinned upstream serializer returns `Ask @ada about #design`, not the labels. This checks the serialization seam, not the production Dioxus editor.
- `tests/chat_composer_token_element_closure.browser.mjs` takes separate 1× Chrome screenshots of the rendered showcase chips and an independent source-derived HTML/CSS reference in an isolated shadow root. It verifies reference paint and compares every RGBA channel for both stories in core light and dark. The fixed Arial typography, 28px line height, surrounding text and backdrops are shared test parameters to isolate chip paint and inline alignment; this is not a full-page Storybook comparison.

Reproduce the captures with `SHOWCASE_URL=<showcase-preview> CDP_URL=<chrome-cdp> node tests/chat_composer_token_element_closure.browser.mjs`. The reference is `tests/fixtures/chat-composer-token-element-closure/reference.html`; it uses no port CSS. Source blobs at the pin:

| File | Blob | Reference use |
| --- | --- | --- |
| `apps/storybook/stories/ChatComposerTokenElement.stories.tsx` | `157c2a724598ae5c4e75011c0f9d55f97920e475` | Badge and custom story content |
| `packages/core/src/Chat/ChatComposerInput.tsx` | `3c26d5b0708ebd135a2f9b557bd2eebd6391b80f` | Wrapper markup and alignment, Badge delegation, `serialize()` |
| `packages/core/src/Chat/useChatComposerTokens.ts` | `01c1457a521fc72645a4742dc38aff5190d5ae79` | Inserted tokens use the same alignment and serialization markers |
| `packages/core/src/Badge/Badge.tsx` | `a2d971132bbe5b2f754ab1013546a94a186d7cd7` | Badge markup, geometry and blue palette mapping |
| `packages/core/src/theme/tokens.stylex.ts` | `ec6ecd40da08501602ad730274d028d79640a1c9` | Spacing, radius, type and core light/dark blue paint |

The saved base `f8e2af3` changes the Stack Toast verifier, not this component. The standalone token implementation is unchanged. Cargo and Chrome execution, including the raster comparisons, is deferred to the coordinator.

## Blocked

Production composer round-trip serialization and visual consistency with inserted tokens require integration of the ChatComposerInput rich-editor port (saved series ending at `40805442`, not in this baseline), or an equivalent accepted port supporting inline token insertion and serialization. `src/chat/chat_composer_input.rs` still renders a textarea. Editor integration is not part of this assignment; the standalone capture and marker checks do not clear that prerequisite.
