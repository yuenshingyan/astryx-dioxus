# ChatComposerTokenElement checkpoint

The inline wrapper delegates structured tokens to Badge and renders custom tokens through their supplied callback. It preserves the exact serialized value, keeps the wrapper noneditable, and adds no role or tab stop. Caller attributes reach the root without overriding the serialization markers or editability.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Chat/ChatComposerInput.tsx`, `packages/core/src/Chat/ChatComposerTokenElement.doc.mjs`, `docs/specs/components/Chat/ChatComposerTokenElement.spec.md`, and `packages/core/src/Badge/Badge.doc.mjs`. The token element doc has a playground default but no named inline examples or templates. The existing preview adapts the separate `BadgeToken` and `CustomToken` Storybook stories in a native editable host, not a production composer.

- **01–02 — Implemented.** `ChatComposerToken::badge` accepts optional variant and icon values without changing the existing enum variants. Omitting the variant uses Badge's neutral default. Explicit variants remain Badge-owned: `neutral`, `info`, `success`, `warning`, `error`, `blue`, `cyan`, `green`, `orange`, `pink`, `purple`, `red`, `teal`, `yellow`. There is no token-specific size or orientation API.
- **03 — Standalone implementation already present.** The noneditable span carries `data-astryx-token` and the exact `data-astryx-token-value`. Its alignment matches the pinned source, and the marker names match what the pinned composer serializer reads.

## Verification only

SSR assertions cover default and explicit variant rendering, optional icon passthrough, marker precedence, and standalone custom content. The existing browser test checks both token forms in the showcase's editable host. Rust and browser checks were not run for this change; rendered comparison with the pinned stories is also pending.

## Blocked

Production composer round-trip serialization and visual consistency with inserted tokens cannot be verified yet. `src/chat/chat_composer_input.rs` still renders a plain textarea and does not support inline tokens. Editor insertion and serialization belong to the ChatComposerInput assignment.
